use hardware_core::{
    analyze_hardware, HardwareProfile, RawCpu, RawGpu, RawHardwareScan, RawMotherboard,
    RawRamStick, RawStorageDrive,
};
use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};
use std::process::Command;
use sysinfo::System;
use tauri::{AppHandle, Emitter};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Serialize)]
pub struct ScanProgressEvent {
    pub stage: String,
    pub label: String,
    pub percent: u8,
    pub detail: String,
}

fn deserialize_one_or_many<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany<T> {
        Many(Vec<T>),
        One(T),
        Null,
    }

    match OneOrMany::<T>::deserialize(deserializer) {
        Ok(OneOrMany::Many(v)) => Ok(v),
        Ok(OneOrMany::One(v)) => Ok(vec![v]),
        Ok(OneOrMany::Null) => Ok(Vec::new()),
        Err(e) => Err(de::Error::custom(e)),
    }
}

#[derive(Debug, Default, Deserialize)]
struct PsScanPayload {
    #[serde(default)]
    motherboard: PsMotherboard,
    #[serde(default)]
    bios_version: String,
    #[serde(default)]
    cpu: PsCpu,
    #[serde(default)]
    ram_slots: u32,
    #[serde(default)]
    max_ram_kb: u64,
    #[serde(default, deserialize_with = "deserialize_one_or_many")]
    ram_sticks: Vec<PsRamStick>,
    #[serde(default, deserialize_with = "deserialize_one_or_many")]
    gpus: Vec<PsGpu>,
    #[serde(default, deserialize_with = "deserialize_one_or_many")]
    disks: Vec<PsDisk>,
    #[serde(default, deserialize_with = "deserialize_one_or_many")]
    chassis_types: Vec<u32>,
    #[serde(default)]
    has_battery: bool,
    #[serde(default)]
    battery_name: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct PsMotherboard {
    #[serde(default)]
    manufacturer: String,
    #[serde(default)]
    product: String,
    #[serde(default)]
    version: String,
}

#[derive(Debug, Default, Deserialize)]
struct PsCpu {
    #[serde(default)]
    name: String,
    #[serde(default)]
    manufacturer: String,
    #[serde(default)]
    cores: u32,
    #[serde(default)]
    logical_processors: u32,
    #[serde(default)]
    max_clock_mhz: u32,
    #[serde(default)]
    socket: String,
}

#[derive(Debug, Default, Deserialize)]
struct PsRamStick {
    #[serde(default)]
    bank_label: String,
    #[serde(default)]
    device_locator: String,
    #[serde(default)]
    manufacturer: String,
    #[serde(default)]
    part_number: String,
    #[serde(default)]
    capacity: u64,
    #[serde(default)]
    speed: u32,
    #[serde(default)]
    smbios_type: u32,
    #[serde(default)]
    form_factor: u32,
}

#[derive(Debug, Default, Deserialize)]
struct PsGpu {
    #[serde(default)]
    name: String,
    #[serde(default)]
    adapter_compatibility: String,
    #[serde(default)]
    vram_bytes: u64,
    #[serde(default)]
    driver_version: String,
}

#[derive(Debug, Default, Deserialize)]
struct PsDisk {
    #[serde(default)]
    model: String,
    #[serde(default)]
    interface_type: String,
    #[serde(default)]
    media_type: String,
    #[serde(default)]
    bus_type: String,
    #[serde(default)]
    size_bytes: u64,
}

fn emit_progress(app: &AppHandle, stage: &str, label: &str, percent: u8, detail: &str) {
    let _ = app.emit(
        "scan-progress",
        ScanProgressEvent {
            stage: stage.to_string(),
            label: label.to_string(),
            percent,
            detail: detail.to_string(),
        },
    );
}

#[cfg(target_os = "windows")]
fn run_windows_cim_probe() -> Result<PsScanPayload, String> {
    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$mb = Get-CimInstance Win32_BaseBoard | Select-Object -First 1
$bios = Get-CimInstance Win32_BIOS | Select-Object -First 1
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$memArr = Get-CimInstance Win32_PhysicalMemoryArray | Select-Object -First 1
$ram = @(Get-CimInstance Win32_PhysicalMemory | ForEach-Object {
  [PSCustomObject]@{
    bank_label = [string]$_.BankLabel
    device_locator = [string]$_.DeviceLocator
    manufacturer = [string]$_.Manufacturer
    part_number = [string]$_.PartNumber
    capacity = [uint64]($_.Capacity)
    speed = [uint32]($(if ($_.ConfiguredClockSpeed) { $_.ConfiguredClockSpeed } else { $_.Speed }))
    smbios_type = [uint32]$_.SMBIOSMemoryType
    form_factor = [uint32]$_.FormFactor
  }
})
$regGpus = @(Get-ItemProperty -Path 'HKLM:\SYSTEM\ControlSet001\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*' -ErrorAction SilentlyContinue)
$gpus = @(Get-CimInstance Win32_VideoController | ForEach-Object {
  $gpuName = [string]$_.Name
  $vram = [uint64]$_.AdapterRAM
  $match = $regGpus | Where-Object { $_.DriverDesc -eq $gpuName } | Select-Object -First 1
  if ($match -and $match.'HardwareInformation.qwMemorySize') {
    $q = [uint64]$match.'HardwareInformation.qwMemorySize'
    if ($q -gt $vram) { $vram = $q }
  }
  [PSCustomObject]@{
    name = $gpuName
    adapter_compatibility = [string]$_.AdapterCompatibility
    vram_bytes = $vram
    driver_version = [string]$_.DriverVersion
  }
})
$physDisks = @(Get-CimInstance -Namespace root\Microsoft\Windows\Storage -ClassName MSFT_PhysicalDisk -ErrorAction SilentlyContinue)
$disks = if ($physDisks.Count -gt 0) {
  @($physDisks | ForEach-Object {
    $busName = switch ([int]$_.BusType) {
      17 { 'NVMe' }
      11 { 'SATA' }
      7  { 'USB' }
      default { [string]$_.BusType }
    }
    $mediaName = switch ([int]$_.MediaType) {
      4 { 'SSD' }
      3 { 'HDD' }
      default { [string]$_.MediaType }
    }
    [PSCustomObject]@{
      model = [string]$_.FriendlyName
      interface_type = $busName
      media_type = $mediaName
      bus_type = $busName
      size_bytes = [uint64]$_.Size
    }
  })
} else {
  @(Get-CimInstance Win32_DiskDrive | ForEach-Object {
    [PSCustomObject]@{
      model = [string]$_.Model
      interface_type = [string]$_.InterfaceType
      media_type = [string]$_.MediaType
      bus_type = [string]$_.InterfaceType
      size_bytes = [uint64]$_.Size
    }
  })
}
$enclosure = Get-CimInstance Win32_SystemEnclosure | Select-Object -First 1
$chassis = @()
if ($enclosure -and $enclosure.ChassisTypes) {
  $chassis = @($enclosure.ChassisTypes | ForEach-Object { [uint32]$_ })
}
$bat = Get-CimInstance Win32_Battery | Select-Object -First 1
$payload = [PSCustomObject]@{
  motherboard = [PSCustomObject]@{
    manufacturer = [string]$mb.Manufacturer
    product = [string]$mb.Product
    version = [string]$mb.Version
  }
  bios_version = [string]$bios.SMBIOSBIOSVersion
  cpu = [PSCustomObject]@{
    name = [string]$cpu.Name
    manufacturer = [string]$cpu.Manufacturer
    cores = [uint32]$cpu.NumberOfCores
    logical_processors = [uint32]$cpu.NumberOfLogicalProcessors
    max_clock_mhz = [uint32]$cpu.MaxClockSpeed
    socket = [string]$cpu.SocketDesignation
  }
  ram_slots = [uint32]$memArr.MemoryDevices
  max_ram_kb = [uint64]$memArr.MaxCapacity
  ram_sticks = $ram
  gpus = $gpus
  disks = $disks
  chassis_types = $chassis
  has_battery = ($null -ne $bat)
  battery_name = $(if ($bat) { [string]$bat.Name } else { $null })
}
$payload | ConvertTo-Json -Depth 5 -Compress
"#;

    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Falha ao consultar CIM/WMI: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("PowerShell retornou erro: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    serde_json::from_str::<PsScanPayload>(&stdout)
        .map_err(|e| format!("Falha ao interpretar JSON de hardware: {}", e))
}

#[cfg(not(target_os = "windows"))]
fn run_windows_cim_probe() -> Result<PsScanPayload, String> {
    Ok(PsScanPayload::default())
}

pub async fn scan_machine(app: AppHandle) -> Result<HardwareProfile, String> {
    emit_progress(&app, "motherboard", "Mapeando Placa-Mãe & BIOS", 15, "Consultando chipset, socket e slots disponíveis...");
    tokio::time::sleep(std::time::Duration::from_millis(280)).await;

    let app_clone = app.clone();
    let cim_handle = tokio::task::spawn_blocking(run_windows_cim_probe);

    emit_progress(&app_clone, "cpu", "Identificando Processador", 35, "Lendo arquitetura, núcleos, threads e clock...");
    tokio::time::sleep(std::time::Duration::from_millis(320)).await;

    emit_progress(&app_clone, "ram", "Escaneando Slots de Memória RAM", 55, "Detectando geração DDR, frequência, pentes e slots livres...");
    tokio::time::sleep(std::time::Duration::from_millis(320)).await;

    emit_progress(&app_clone, "gpu", "Inspecionando Placa de Vídeo (GPU)", 72, "Lendo modelo gráfico, VRAM e drivers...");
    tokio::time::sleep(std::time::Duration::from_millis(280)).await;

    emit_progress(&app_clone, "storage", "Analisando SSDs e HDs", 88, "Verificando NVMe, SATA e capacidade instalada...");

    let cim_result = cim_handle
        .await
        .map_err(|e| format!("Erro na thread de leitura: {}", e))?
        .unwrap_or_default();

    let mut sys = System::new_all();
    sys.refresh_all();

    let hostname = System::host_name().unwrap_or_else(|| "Meu PC".to_string());
    let os_name = System::long_os_version().unwrap_or_else(|| "Windows".to_string());

    let fallback_cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_default();
    let fallback_cores = System::physical_core_count().unwrap_or(4) as u32;
    let fallback_threads = sys.cpus().len().max(1) as u32;

    let mut ram_sticks: Vec<RawRamStick> = cim_result
        .ram_sticks
        .into_iter()
        .map(|s| RawRamStick {
            bank_label: s.bank_label,
            device_locator: s.device_locator,
            manufacturer: s.manufacturer,
            part_number: s.part_number,
            capacity_bytes: s.capacity,
            speed_mhz: s.speed,
            smbios_memory_type: s.smbios_type,
            form_factor_code: s.form_factor,
        })
        .collect();

    if ram_sticks.is_empty() && sys.total_memory() > 0 {
        ram_sticks.push(RawRamStick {
            bank_label: "BANK 0".to_string(),
            device_locator: "DIMM 1".to_string(),
            manufacturer: "Desconhecido".to_string(),
            part_number: String::new(),
            capacity_bytes: sys.total_memory(),
            speed_mhz: 3200,
            smbios_memory_type: 26,
            form_factor_code: 8,
        });
    }

    let raw = RawHardwareScan {
        hostname,
        os_name,
        chassis_types: cim_result.chassis_types,
        has_battery: cim_result.has_battery,
        battery_name: cim_result.battery_name,
        total_ram_slots: cim_result.ram_slots,
        max_ram_capacity_kb: cim_result.max_ram_kb,
        motherboard: RawMotherboard {
            manufacturer: cim_result.motherboard.manufacturer,
            product: cim_result.motherboard.product,
            version: cim_result.motherboard.version,
            bios_version: cim_result.bios_version,
        },
        cpu: RawCpu {
            name: if cim_result.cpu.name.trim().is_empty() {
                fallback_cpu_name
            } else {
                cim_result.cpu.name
            },
            manufacturer: cim_result.cpu.manufacturer,
            cores: if cim_result.cpu.cores > 0 {
                cim_result.cpu.cores
            } else {
                fallback_cores
            },
            logical_processors: if cim_result.cpu.logical_processors > 0 {
                cim_result.cpu.logical_processors
            } else {
                fallback_threads
            },
            max_clock_mhz: cim_result.cpu.max_clock_mhz,
            socket_designation: cim_result.cpu.socket,
        },
        ram_sticks,
        gpus: cim_result
            .gpus
            .into_iter()
            .map(|g| RawGpu {
                name: g.name,
                adapter_compatibility: g.adapter_compatibility,
                vram_bytes: g.vram_bytes,
                driver_version: g.driver_version,
            })
            .collect(),
        storage_drives: cim_result
            .disks
            .into_iter()
            .map(|d| RawStorageDrive {
                model: d.model,
                interface_type: d.interface_type,
                media_type: d.media_type,
                size_bytes: d.size_bytes,
                bus_type: d.bus_type,
            })
            .collect(),
    };

    emit_progress(&app, "analysis", "Calculando Compatibilidade & Upgrades", 98, "Cruzando peças físicas, gargalos e guias de troca...");
    tokio::time::sleep(std::time::Duration::from_millis(240)).await;

    let profile = analyze_hardware(raw);
    emit_progress(&app, "done", "Varredura Concluída", 100, "Hardware mapeado com sucesso.");
    Ok(profile)
}
