use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormFactor {
    Desktop,
    Notebook,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentCategory {
    Ram,
    Gpu,
    Cpu,
    Storage,
    Motherboard,
    Power,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpgradeActionKind {
    AddModule,
    ReplaceUpgrade,
    AddDrive,
    InfoOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpgradePriority {
    Alta,
    Media,
    Baixa,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpgradeabilityStatus {
    Expansivel,
    Trocavel,
    Soldado,
    Otimo,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RawMotherboard {
    pub manufacturer: String,
    pub product: String,
    pub version: String,
    pub bios_version: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RawCpu {
    pub name: String,
    pub manufacturer: String,
    pub cores: u32,
    pub logical_processors: u32,
    pub max_clock_mhz: u32,
    pub socket_designation: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RawRamStick {
    pub bank_label: String,
    pub device_locator: String,
    pub manufacturer: String,
    pub part_number: String,
    pub capacity_bytes: u64,
    pub speed_mhz: u32,
    pub smbios_memory_type: u32,
    pub form_factor_code: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RawGpu {
    pub name: String,
    pub adapter_compatibility: String,
    pub vram_bytes: u64,
    pub driver_version: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RawStorageDrive {
    pub model: String,
    pub interface_type: String,
    pub media_type: String,
    pub size_bytes: u64,
    pub bus_type: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RawHardwareScan {
    pub hostname: String,
    pub os_name: String,
    pub chassis_types: Vec<u32>,
    pub has_battery: bool,
    pub battery_name: Option<String>,
    pub total_ram_slots: u32,
    pub max_ram_capacity_kb: u64,
    pub motherboard: RawMotherboard,
    pub cpu: RawCpu,
    pub ram_sticks: Vec<RawRamStick>,
    pub gpus: Vec<RawGpu>,
    pub storage_drives: Vec<RawStorageDrive>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotherboardInfo {
    pub manufacturer: String,
    pub model: String,
    pub bios_version: String,
    pub socket: String,
    pub memory_generation: String,
    pub memory_form_factor: String,
    pub total_ram_slots: u32,
    pub used_ram_slots: u32,
    pub free_ram_slots: u32,
    pub max_ram_gb: u32,
    pub supports_nvme_likely: bool,
    pub status: UpgradeabilityStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub name: String,
    pub manufacturer: String,
    pub cores: u32,
    pub threads: u32,
    pub max_clock_mhz: u32,
    pub socket: String,
    pub tier_score: u8,
    pub status: UpgradeabilityStatus,
    pub status_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RamStickInfo {
    pub slot: String,
    pub bank_label: String,
    pub device_locator: String,
    pub manufacturer: String,
    pub commercial_name: String,
    pub part_number: String,
    pub capacity_gb: u32,
    pub speed_mhz: u32,
    pub rated_speed_mhz: Option<u32>,
    pub cas_latency: Option<u32>,
    pub generation: String,
    pub form_factor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RamSummary {
    pub total_gb: u32,
    pub generation: String,
    pub form_factor: String,
    pub active_speed_mhz: u32,
    pub channel_mode: String,
    pub total_slots: u32,
    pub used_slots: u32,
    pub free_slots: u32,
    pub recommended_next_slot: Option<String>,
    pub sticks: Vec<RamStickInfo>,
    pub status: UpgradeabilityStatus,
    pub status_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub name: String,
    pub manufacturer: String,
    pub vram_gb: f32,
    pub driver_version: String,
    pub is_integrated: bool,
    pub tier_score: u8,
    pub status: UpgradeabilityStatus,
    pub status_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageDriveInfo {
    pub model: String,
    pub kind: String,
    pub capacity_gb: u32,
    pub is_hdd: bool,
    pub is_nvme: bool,
    pub read_mb_s: u32,
    pub write_mb_s: u32,
    pub pcie_gen: String,
    pub tier_label: String,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
    pub reference_read_mb_s: u32,
    pub reference_write_mb_s: u32,
    pub reference_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageSummary {
    pub total_gb: u32,
    pub has_nvme: bool,
    pub has_ssd: bool,
    pub has_hdd: bool,
    pub drives: Vec<StorageDriveInfo>,
    pub status: UpgradeabilityStatus,
    pub status_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreLink {
    pub store_name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallStep {
    pub number: u8,
    pub title: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallGuide {
    pub title: String,
    pub difficulty: String,
    pub estimated_time: String,
    pub tools_needed: Vec<String>,
    pub safety_warnings: Vec<String>,
    pub steps: Vec<InstallStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeRecommendation {
    pub id: String,
    pub category: ComponentCategory,
    pub action_kind: UpgradeActionKind,
    pub priority: UpgradePriority,
    pub title: String,
    pub subtitle: String,
    pub current_summary: String,
    pub target_model: String,
    pub search_query: String,
    pub exact_part_number: Option<String>,
    pub compatibility_notes: Vec<String>,
    pub estimated_gain: String,
    pub estimated_price_brl: String,
    pub store_links: Vec<StoreLink>,
    pub install_guide: InstallGuide,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompatibleTier {
    Padrao,
    Ideal,
    TopoDeLinha,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibleItem {
    pub id: String,
    pub category: ComponentCategory,
    pub tier: CompatibleTier,
    pub name: String,
    pub specs: String,
    pub why_compatible: String,
    pub search_query: String,
    pub estimated_price_brl: String,
    pub store_links: Vec<StoreLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualSpecSummary {
    pub chipset_detected: String,
    pub socket: String,
    pub supported_cpu_generations: String,
    pub ram_generation: String,
    pub ram_form_factor: String,
    pub ram_max_gb: u32,
    pub ram_slots: u32,
    pub ram_supported_speeds_mhz: Vec<String>,
    pub ram_sweet_spot: String,
    pub pcie_gpu_spec: String,
    pub m2_storage_spec: String,
    pub manual_search_url: String,
    pub qvl_search_url: String,
    pub bios_search_url: String,
    pub notes: Vec<String>,
    pub compatible_items: Vec<CompatibleItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedManualExcerpt {
    pub file_name: String,
    pub detected_frequencies: Vec<String>,
    pub detected_max_ram: Option<String>,
    pub ram_lines: Vec<String>,
    pub cpu_lines: Vec<String>,
    pub storage_lines: Vec<String>,
    pub total_chars: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub hostname: String,
    pub os_name: String,
    pub form_factor: FormFactor,
    pub overall_score: u8,
    pub motherboard: MotherboardInfo,
    pub cpu: CpuInfo,
    pub ram: RamSummary,
    pub gpus: Vec<GpuInfo>,
    pub storage: StorageSummary,
    pub bottlenecks: Vec<String>,
    pub strengths: Vec<String>,
    pub recommendations: Vec<UpgradeRecommendation>,
    pub manual_spec: ManualSpecSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketListing {
    pub title: String,
    pub price_brl: f64,
    pub permalink: String,
    pub thumbnail: String,
    pub store: String,
    pub condition: String,
    pub free_shipping: bool,
}
