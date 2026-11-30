pub mod analyzer;
pub mod domain;
pub mod guides;
pub mod motherboard_db;
pub mod ram_decoder;
pub mod storage_perf;

pub use analyzer::{analyze_hardware, build_store_links};
pub use domain::*;
pub use motherboard_db::{build_motherboard_manual_spec, parse_manual_text};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_desktop_single_ram_hdd() -> RawHardwareScan {
        RawHardwareScan {
            hostname: "DESKTOP-GAMER".to_string(),
            os_name: "Windows 11 Pro".to_string(),
            chassis_types: vec![3],
            has_battery: false,
            battery_name: None,
            total_ram_slots: 4,
            max_ram_capacity_kb: 134_217_728,
            motherboard: RawMotherboard {
                manufacturer: "ASUS".to_string(),
                product: "PRIME B450M-GAMING/BR".to_string(),
                version: "Rev X.0x".to_string(),
                bios_version: "3802".to_string(),
            },
            cpu: RawCpu {
                name: "AMD Ryzen 5 3600 6-Core Processor".to_string(),
                manufacturer: "AuthenticAMD".to_string(),
                cores: 6,
                logical_processors: 12,
                max_clock_mhz: 4200,
                socket_designation: "AM4".to_string(),
            },
            ram_sticks: vec![RawRamStick {
                bank_label: "BANK 1".to_string(),
                device_locator: "DIMM_A2".to_string(),
                manufacturer: "Kingston".to_string(),
                part_number: "KF432C16BB/8".to_string(),
                capacity_bytes: 8 * 1_073_741_824,
                speed_mhz: 3200,
                smbios_memory_type: 26,
                form_factor_code: 8,
            }],
            gpus: vec![RawGpu {
                name: "NVIDIA GeForce GTX 1650".to_string(),
                adapter_compatibility: "NVIDIA".to_string(),
                vram_bytes: 4 * 1_073_741_824,
                driver_version: "32.0.15.6094".to_string(),
            }],
            storage_drives: vec![RawStorageDrive {
                model: "ST1000DM010-2EP102".to_string(),
                interface_type: "SATA".to_string(),
                media_type: "HDD".to_string(),
                size_bytes: 1_000_000_000_000,
                bus_type: "SATA".to_string(),
            }],
        }
    }

    #[test]
    fn desktop_detects_single_channel_ram_and_recommends_matching_stick() {
        let profile = analyze_hardware(sample_desktop_single_ram_hdd());
        assert_eq!(profile.form_factor, FormFactor::Desktop);
        assert_eq!(profile.motherboard.socket, "AM4");
        assert_eq!(profile.ram.free_slots, 3);
        assert_eq!(profile.ram.channel_mode, "Single Channel");

        let ram_add = profile
            .recommendations
            .iter()
            .find(|r| r.id == "ram-add-matching")
            .expect("should recommend adding a matching RAM stick");
        assert_eq!(ram_add.action_kind, UpgradeActionKind::AddModule);
        assert!(ram_add.target_model.contains("Kingston Fury Beast 8GB DDR4 3200MHz"));
        assert!(ram_add.compatibility_notes.iter().any(|n| n.contains("KF432C16BB/8")));
        assert!(ram_add.compatibility_notes.iter().any(|n| n.contains("DIMM_A2")));
        assert_eq!(ram_add.store_links.len(), 5);
    }

    #[test]
    fn decodes_xpg_ddr5_part_number_and_suggests_dual_channel_slot() {
        let decoded = ram_decoder::decode_ram_stick(
            "A-DATA Technology",
            "AX5U5200C3816G-BLABK",
            16,
            "DDR5",
            4800,
            "DIMM",
        );
        assert!(decoded.commercial_name.contains("XPG Lancer Blade 16GB DDR5 5200MHz CL38"));
        assert_eq!(decoded.rated_mhz, Some(5200));
        assert_eq!(decoded.cas_latency, Some(38));
    }

    #[test]
    fn desktop_recommends_ssd_gpu_and_am4_cpu() {
        let profile = analyze_hardware(sample_desktop_single_ram_hdd());
        assert!(profile.recommendations.iter().any(|r| r.id == "storage-first-ssd"));
        assert!(profile.recommendations.iter().any(|r| r.id == "gpu-upgrade-mid"));
        let cpu_rec = profile
            .recommendations
            .iter()
            .find(|r| r.id == "cpu-upgrade")
            .expect("should recommend AM4 CPU upgrade");
        assert!(cpu_rec.target_model.contains("5700X3D"));
    }

    #[test]
    fn notebook_marks_cpu_and_gpu_as_soldado_and_recommends_sodimm() {
        let scan = RawHardwareScan {
            hostname: "NOTEBOOK-DEV".to_string(),
            os_name: "Windows 11 Home".to_string(),
            chassis_types: vec![10],
            has_battery: true,
            battery_name: Some("Li-Ion".to_string()),
            total_ram_slots: 2,
            max_ram_capacity_kb: 33_554_432,
            motherboard: RawMotherboard {
                manufacturer: "Dell Inc.".to_string(),
                product: "0X8Y9Z".to_string(),
                version: "A00".to_string(),
                bios_version: "1.18.0".to_string(),
            },
            cpu: RawCpu {
                name: "12th Gen Intel(R) Core(TM) i5-1235U".to_string(),
                manufacturer: "GenuineIntel".to_string(),
                cores: 10,
                logical_processors: 12,
                max_clock_mhz: 4400,
                socket_designation: "BGA1744".to_string(),
            },
            ram_sticks: vec![RawRamStick {
                bank_label: "BANK 0".to_string(),
                device_locator: "DIMM A".to_string(),
                manufacturer: "Micron".to_string(),
                part_number: "8ATF1G64HZ-3G2E2".to_string(),
                capacity_bytes: 8 * 1_073_741_824,
                speed_mhz: 3200,
                smbios_memory_type: 26,
                form_factor_code: 12,
            }],
            gpus: vec![RawGpu {
                name: "Intel(R) Iris(R) Xe Graphics".to_string(),
                adapter_compatibility: "Intel Corporation".to_string(),
                vram_bytes: 1_073_741_824,
                driver_version: "31.0.101.5186".to_string(),
            }],
            storage_drives: vec![RawStorageDrive {
                model: "NVMe BC711 NVMe SK hynix 256GB".to_string(),
                interface_type: "NVMe".to_string(),
                media_type: "SSD".to_string(),
                size_bytes: 256_000_000_000,
                bus_type: "NVMe".to_string(),
            }],
        };

        let profile = analyze_hardware(scan);
        assert_eq!(profile.form_factor, FormFactor::Notebook);
        assert_eq!(profile.cpu.status, UpgradeabilityStatus::Soldado);
        assert_eq!(profile.gpus[0].status, UpgradeabilityStatus::Soldado);
        assert_eq!(profile.ram.form_factor, "SO-DIMM");
        assert!(profile.recommendations.iter().any(|r| r.id == "ram-add-matching" && r.target_model.contains("SO-DIMM")));
        assert!(!profile.recommendations.iter().any(|r| r.category == ComponentCategory::Gpu));
        assert!(!profile.recommendations.iter().any(|r| r.category == ComponentCategory::Cpu));
    }

    #[test]
    fn store_links_are_properly_encoded() {
        let links = build_store_links("Memória RAM 8GB DDR4 3200MHz");
        assert_eq!(links.len(), 5);
        assert!(links[0].url.starts_with("https://lista.mercadolivre.com.br/"));
        assert!(links[1].url.contains("kabum.com.br"));
    }

    #[test]
    fn manual_spec_detects_b650_and_parses_pdf_text() {
        let mb = MotherboardInfo {
            manufacturer: "MAXSUN".to_string(),
            model: "MS-Challenger B650M".to_string(),
            bios_version: "1.0".to_string(),
            socket: "AM5".to_string(),
            memory_generation: "DDR5".to_string(),
            memory_form_factor: "DIMM".to_string(),
            total_ram_slots: 4,
            used_ram_slots: 1,
            free_ram_slots: 3,
            max_ram_gb: 128,
            supports_nvme_likely: true,
            status: UpgradeabilityStatus::Trocavel,
        };
        let spec = build_motherboard_manual_spec(&mb, &FormFactor::Desktop);
        assert_eq!(spec.chipset_detected, "B650");
        assert!(spec.compatible_items.iter().any(|i| i.name.contains("9800X3D")));
        assert!(spec.compatible_items.iter().any(|i| i.name.contains("6000MHz")));

        let sample_pdf = "Supports Dual Channel DDR5 4800MHz / 5600MHz / 6400 MHz EXPO up to 192GB\nSupports AMD Ryzen 7000 and 9000 Series Processors\n2x M.2 NVMe PCIe 4.0 x4 slots";
        let parsed = parse_manual_text("manual-b650m.pdf", sample_pdf);
        assert_eq!(parsed.detected_max_ram.as_deref(), Some("192 GB"));
        assert!(parsed.detected_frequencies.contains(&"6400 MHz".to_string()));
        assert!(!parsed.ram_lines.is_empty());
        assert!(!parsed.cpu_lines.is_empty());
        assert!(!parsed.storage_lines.is_empty());
    }
}
