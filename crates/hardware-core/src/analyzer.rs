use crate::domain::*;
use crate::guides;

pub fn format_storage_gb(gb: u32) -> String {
    if gb >= 1000 {
        let tb = (gb as f64) / 1000.0;
        let rounded_tenth = (tb * 10.0).round() / 10.0;
        if (rounded_tenth - rounded_tenth.round()).abs() < 0.05 {
            format!("{} TB", rounded_tenth.round() as u32)
        } else {
            format!("{:.1} TB", rounded_tenth).replace('.', ",")
        }
    } else {
        format!("{} GB", gb)
    }
}

pub fn encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => {
                out.push('%');
                out.push_str(&format!("{:02X}", b));
            }
        }
    }
    out
}

pub fn build_store_links(query: &str) -> Vec<StoreLink> {
    let q = encode_query(query);
    let ml_slug = query
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    vec![
        StoreLink {
            store_name: "Mercado Livre".to_string(),
            url: format!("https://lista.mercadolivre.com.br/{}", ml_slug),
        },
        StoreLink {
            store_name: "KaBuM!".to_string(),
            url: format!("https://www.kabum.com.br/busca/{}", q),
        },
        StoreLink {
            store_name: "Pichau".to_string(),
            url: format!("https://www.pichau.com.br/search?q={}", q),
        },
        StoreLink {
            store_name: "Terabyte".to_string(),
            url: format!("https://www.terabyteshop.com.br/busca?str={}", q),
        },
        StoreLink {
            store_name: "Amazon BR".to_string(),
            url: format!("https://www.amazon.com.br/s?k={}", q),
        },
    ]
}

fn detect_form_factor(raw: &RawHardwareScan) -> FormFactor {
    let notebook_chassis = [8u32, 9, 10, 11, 14, 30, 31, 32];
    if raw.has_battery
        || raw.chassis_types.iter().any(|c| notebook_chassis.contains(c))
        || raw.ram_sticks.iter().any(|s| s.form_factor_code == 12)
    {
        return FormFactor::Notebook;
    }
    let cpu_upper = raw.cpu.name.to_uppercase();
    if cpu_upper.contains("MOBILE")
        || cpu_upper.ends_with('U')
        || cpu_upper.contains("U ")
        || cpu_upper.contains("H ")
        || cpu_upper.contains("HS ")
        || cpu_upper.contains("HX ")
    {
        return FormFactor::Notebook;
    }
    FormFactor::Desktop
}

fn detect_ram_generation(smbios_code: u32, speed_mhz: u32) -> String {
    match smbios_code {
        24 => "DDR3".to_string(),
        26 => "DDR4".to_string(),
        34 => "DDR5".to_string(),
        29 | 30 => "LPDDR4".to_string(),
        35 => "LPDDR5".to_string(),
        _ => {
            if speed_mhz >= 4400 {
                "DDR5".to_string()
            } else if speed_mhz >= 2100 {
                "DDR4".to_string()
            } else if speed_mhz >= 1000 {
                "DDR3".to_string()
            } else {
                "DDR4".to_string()
            }
        }
    }
}

fn detect_ram_form_factor(code: u32, system_ff: &FormFactor) -> String {
    match code {
        8 => "DIMM".to_string(),
        12 => "SO-DIMM".to_string(),
        _ => match system_ff {
            FormFactor::Notebook => "SO-DIMM".to_string(),
            FormFactor::Desktop => "DIMM".to_string(),
        },
    }
}

fn detect_cpu_socket(cpu_name: &str, raw_socket: &str, board_model: &str, form_factor: &FormFactor) -> String {
    if matches!(form_factor, FormFactor::Notebook) {
        return "BGA (Soldado)".to_string();
    }
    let s = raw_socket.to_uppercase();
    let c = cpu_name.to_uppercase();
    let b = board_model.to_uppercase();

    if s.contains("AM5") || b.contains("B650") || b.contains("X670") || b.contains("A620") || b.contains("B850") || b.contains("X870") {
        return "AM5".to_string();
    }
    if s.contains("AM4") || b.contains("B450") || b.contains("B550") || b.contains("A320") || b.contains("A520") || b.contains("X470") || b.contains("X570") {
        return "AM4".to_string();
    }
    if s.contains("1700") || b.contains("B660") || b.contains("B760") || b.contains("Z690") || b.contains("Z790") || b.contains("H610") {
        return "LGA 1700".to_string();
    }
    if s.contains("1851") || b.contains("Z890") || b.contains("B860") {
        return "LGA 1851".to_string();
    }
    if s.contains("1200") || b.contains("B460") || b.contains("B560") || b.contains("H410") || b.contains("H510") || b.contains("Z490") || b.contains("Z590") {
        return "LGA 1200".to_string();
    }
    if s.contains("1151") || b.contains("H310") || b.contains("B360") || b.contains("B365") || b.contains("Z370") || b.contains("Z390") {
        return "LGA 1151".to_string();
    }

    if c.contains("RYZEN") {
        if c.contains("7000") || c.contains(" 7500") || c.contains(" 7600") || c.contains(" 7700") || c.contains(" 7800") || c.contains(" 7900") || c.contains(" 7950") || c.contains(" 9600") || c.contains(" 9700") || c.contains(" 9800") || c.contains(" 9900") || c.contains(" 9950") {
            return "AM5".to_string();
        }
        return "AM4".to_string();
    }
    if c.contains("I3-12") || c.contains("I5-12") || c.contains("I7-12") || c.contains("I9-12")
        || c.contains("I3-13") || c.contains("I5-13") || c.contains("I7-13") || c.contains("I9-13")
        || c.contains("I3-14") || c.contains("I5-14") || c.contains("I7-14") || c.contains("I9-14")
    {
        return "LGA 1700".to_string();
    }
    if c.contains("I3-10") || c.contains("I5-10") || c.contains("I7-10") || c.contains("I9-10")
        || c.contains("I3-11") || c.contains("I5-11") || c.contains("I7-11") || c.contains("I9-11")
    {
        return "LGA 1200".to_string();
    }
    if !raw_socket.trim().is_empty() {
        return raw_socket.trim().to_string();
    }
    "Desconhecido".to_string()
}

fn score_cpu(cpu_name: &str, cores: u32) -> u8 {
    let c = cpu_name.to_uppercase();
    if c.contains("7800X3D") || c.contains("9800X3D") || c.contains("7950") || c.contains("9950") || c.contains("I9-14") || c.contains("I9-13") || c.contains("ULTRA 9") {
        return 96;
    }
    if c.contains("5700X3D") || c.contains("5800X3D") || c.contains("7700") || c.contains("9700") || c.contains("I7-14") || c.contains("I7-13") || c.contains("I7-12") || c.contains("I5-14600") || c.contains("I5-13600") {
        return 86;
    }
    if c.contains("5600") || c.contains("5700") || c.contains("7600") || c.contains("I5-12400") || c.contains("I5-13400") || c.contains("I5-14400") {
        return 74;
    }
    if c.contains("3600") || c.contains("4600") || c.contains("5500") || c.contains("I5-10") || c.contains("I5-11") || c.contains("I3-12") || c.contains("I3-13") {
        return 58;
    }
    if cores >= 8 {
        70
    } else if cores >= 6 {
        56
    } else if cores >= 4 {
        42
    } else {
        28
    }
}

fn is_integrated_gpu(name: &str) -> bool {
    let g = name.to_uppercase();
    g.contains("UHD")
        || g.contains("HD GRAPHICS")
        || g.contains("IRIS")
        || g.contains("RADEON(TM) GRAPHICS")
        || g.contains("VEGA 3")
        || g.contains("VEGA 6")
        || g.contains("VEGA 7")
        || g.contains("VEGA 8")
        || g.contains("VEGA 11")
        || g.contains("BASIC DISPLAY")
}

fn score_gpu(name: &str, vram_gb: f32, integrated: bool) -> u8 {
    if integrated {
        return 25;
    }
    let g = name.to_uppercase();
    if g.contains("4090") || g.contains("5090") || g.contains("5080") || g.contains("4080") || g.contains("7900 XTX") {
        return 97;
    }
    if g.contains("4070") || g.contains("5070") || g.contains("7800 XT") || g.contains("7900 XT") || g.contains("3080") || g.contains("3090") || g.contains("6800 XT") || g.contains("6900") {
        return 86;
    }
    if g.contains("4060") || g.contains("7700 XT") || g.contains("7600") || g.contains("6700") || g.contains("6750") || g.contains("3060 TI") || g.contains("3070") {
        return 74;
    }
    if g.contains("6600") || g.contains("6650") || g.contains("3060") || g.contains("2060") || g.contains("3050") || g.contains("5700") {
        return 60;
    }
    if g.contains("1660") || g.contains("1650") || g.contains("1060") || g.contains("1070") || g.contains("RX 580") || g.contains("RX 570") {
        return 44;
    }
    if vram_gb >= 12.0 {
        76
    } else if vram_gb >= 8.0 {
        62
    } else if vram_gb >= 4.0 {
        42
    } else {
        28
    }
}

fn clean_manufacturer(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("unknown") || trimmed.eq_ignore_ascii_case("to be filled by o.e.m.") {
        "Genérico / OEM".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn analyze_hardware(raw: RawHardwareScan) -> HardwareProfile {
    let form_factor = detect_form_factor(&raw);

    let sticks: Vec<RamStickInfo> = raw
        .ram_sticks
        .iter()
        .filter(|s| s.capacity_bytes > 0)
        .enumerate()
        .map(|(idx, s)| {
            let cap_gb = ((s.capacity_bytes as f64) / 1_073_741_824.0).round().max(1.0) as u32;
            let gen = detect_ram_generation(s.smbios_memory_type, s.speed_mhz);
            let ff = detect_ram_form_factor(s.form_factor_code, &form_factor);
            let slot_name = crate::ram_decoder::format_slot_location(
                &s.bank_label,
                &s.device_locator,
                idx,
            );
            let mfg = clean_manufacturer(&s.manufacturer);
            let pn = s.part_number.trim().to_string();
            let decoded = crate::ram_decoder::decode_ram_stick(
                &mfg,
                &pn,
                cap_gb,
                &gen,
                s.speed_mhz,
                &ff,
            );
            RamStickInfo {
                slot: slot_name,
                bank_label: s.bank_label.trim().to_string(),
                device_locator: s.device_locator.trim().to_string(),
                manufacturer: decoded.brand,
                commercial_name: decoded.commercial_name,
                part_number: pn,
                capacity_gb: cap_gb,
                speed_mhz: s.speed_mhz,
                rated_speed_mhz: decoded.rated_mhz,
                cas_latency: decoded.cas_latency,
                generation: gen,
                form_factor: ff,
            }
        })
        .collect();

    let total_ram_gb: u32 = sticks.iter().map(|s| s.capacity_gb).sum();
    let used_slots = sticks.len() as u32;
    let total_slots = raw.total_ram_slots.max(used_slots).max(2);
    let free_slots = total_slots.saturating_sub(used_slots);
    let ram_gen = sticks
        .first()
        .map(|s| s.generation.clone())
        .unwrap_or_else(|| "DDR4".to_string());
    let ram_ff = sticks
        .first()
        .map(|s| s.form_factor.clone())
        .unwrap_or_else(|| match form_factor {
            FormFactor::Desktop => "DIMM".to_string(),
            FormFactor::Notebook => "SO-DIMM".to_string(),
        });
    let active_speed_mhz = sticks
        .iter()
        .map(|s| s.speed_mhz)
        .filter(|&v| v > 0)
        .min()
        .unwrap_or(if ram_gen == "DDR5" { 4800 } else { 3200 });
    let channel_mode = if used_slots >= 2 {
        "Dual Channel".to_string()
    } else if used_slots == 1 {
        "Single Channel".to_string()
    } else {
        "Desconhecido".to_string()
    };

    let (ram_status, ram_note) = if ram_gen.starts_with("LP") {
        (
            UpgradeabilityStatus::Soldado,
            "Memória LPDDR soldada na placa-mãe (sem slots expansíveis).".to_string(),
        )
    } else if free_slots > 0 {
        (
            UpgradeabilityStatus::Expansivel,
            format!(
                "{} slot(s) livre(s) — você pode adicionar mais um pente {} {} MHz.",
                free_slots, ram_gen, active_speed_mhz
            ),
        )
    } else if total_ram_gb < 32 {
        (
            UpgradeabilityStatus::Trocavel,
            "Todos os slots ocupados — upgrade possível trocando os pentes por módulos maiores.".to_string(),
        )
    } else {
        (
            UpgradeabilityStatus::Otimo,
            format!("{} GB em {} — capacidade excelente para jogos e multitarefa.", total_ram_gb, channel_mode),
        )
    };

    let socket = detect_cpu_socket(
        &raw.cpu.name,
        &raw.cpu.socket_designation,
        &raw.motherboard.product,
        &form_factor,
    );
    let cpu_score = score_cpu(&raw.cpu.name, raw.cpu.cores);
    let (cpu_status, cpu_note) = if matches!(form_factor, FormFactor::Notebook) {
        (
            UpgradeabilityStatus::Soldado,
            "Processador de notebook (BGA) soldado na placa-mãe.".to_string(),
        )
    } else if cpu_score >= 82 {
        (
            UpgradeabilityStatus::Otimo,
            format!("Processador forte no socket {} — sem necessidade imediata de troca.", socket),
        )
    } else {
        (
            UpgradeabilityStatus::Trocavel,
            format!("Troca direta possível mantendo sua placa-mãe socket {}.", socket),
        )
    };

    let max_ram_gb = if raw.max_ram_capacity_kb > 0 {
        ((raw.max_ram_capacity_kb as f64) / 1_048_576.0).round() as u32
    } else if total_slots >= 4 {
        128
    } else {
        64
    };

    let supports_nvme_likely = ram_gen == "DDR4" || ram_gen == "DDR5" || ram_gen.starts_with("LP");

    let motherboard = MotherboardInfo {
        manufacturer: clean_manufacturer(&raw.motherboard.manufacturer),
        model: if raw.motherboard.product.trim().is_empty() {
            "Placa-Mãe Padrão".to_string()
        } else {
            raw.motherboard.product.trim().to_string()
        },
        bios_version: raw.motherboard.bios_version.trim().to_string(),
        socket: socket.clone(),
        memory_generation: ram_gen.clone(),
        memory_form_factor: ram_ff.clone(),
        total_ram_slots: total_slots,
        used_ram_slots: used_slots,
        free_ram_slots: free_slots,
        max_ram_gb,
        supports_nvme_likely,
        status: if matches!(form_factor, FormFactor::Notebook) {
            UpgradeabilityStatus::Soldado
        } else {
            UpgradeabilityStatus::Trocavel
        },
    };

    let cpu = CpuInfo {
        name: if raw.cpu.name.trim().is_empty() {
            "Processador Desconhecido".to_string()
        } else {
            raw.cpu.name.trim().to_string()
        },
        manufacturer: clean_manufacturer(&raw.cpu.manufacturer),
        cores: raw.cpu.cores.max(1),
        threads: raw.cpu.logical_processors.max(raw.cpu.cores.max(1)),
        max_clock_mhz: raw.cpu.max_clock_mhz,
        socket: socket.clone(),
        tier_score: cpu_score,
        status: cpu_status,
        status_note: cpu_note,
    };

    let recommended_next_slot = crate::ram_decoder::suggest_dual_channel_slot(&sticks, total_slots);

    let ram = RamSummary {
        total_gb: total_ram_gb,
        generation: ram_gen.clone(),
        form_factor: ram_ff.clone(),
        active_speed_mhz,
        channel_mode: channel_mode.clone(),
        total_slots,
        used_slots,
        free_slots,
        recommended_next_slot: recommended_next_slot.clone(),
        sticks: sticks.clone(),
        status: ram_status,
        status_note: ram_note,
    };

    let gpus: Vec<GpuInfo> = raw
        .gpus
        .iter()
        .filter(|g| !g.name.trim().is_empty())
        .map(|g| {
            let integrated = is_integrated_gpu(&g.name);
            let vram_gb = ((g.vram_bytes as f64) / 1_073_741_824.0 * 10.0).round() as f32 / 10.0;
            let score = score_gpu(&g.name, vram_gb, integrated);
            let (status, note) = if matches!(form_factor, FormFactor::Notebook) {
                (
                    UpgradeabilityStatus::Soldado,
                    "Chip gráfico integrado/soldado no notebook (não removível).".to_string(),
                )
            } else if integrated {
                (
                    UpgradeabilityStatus::Expansivel,
                    "Vídeo integrado — você pode instalar uma placa de vídeo dedicada PCIe x16.".to_string(),
                )
            } else if score >= 82 {
                (
                    UpgradeabilityStatus::Otimo,
                    "GPU dedicada de alto desempenho.".to_string(),
                )
            } else {
                (
                    UpgradeabilityStatus::Trocavel,
                    "GPU dedicada em slot PCIe x16 — pode ser substituída por um modelo superior.".to_string(),
                )
            };
            GpuInfo {
                name: g.name.trim().to_string(),
                manufacturer: clean_manufacturer(&g.adapter_compatibility),
                vram_gb,
                driver_version: g.driver_version.trim().to_string(),
                is_integrated: integrated,
                tier_score: score,
                status,
                status_note: note,
            }
        })
        .collect();

    let drives: Vec<StorageDriveInfo> = raw
        .storage_drives
        .iter()
        .filter(|d| d.size_bytes > 0)
        .map(|d| {
            let cap_gb = ((d.size_bytes as f64) / 1_000_000_000.0).round() as u32;
            let text = format!(
                "{} {} {} {}",
                d.model, d.interface_type, d.media_type, d.bus_type
            )
            .to_uppercase();
            let is_nvme = text.contains("NVME") || text.contains("PCIE");
            let is_hdd = !is_nvme && (text.contains("HDD") || text.contains("ROTATIONAL") || (!text.contains("SSD") && !text.contains("SOLID")));
            let kind = if is_nvme {
                "SSD NVMe M.2".to_string()
            } else if is_hdd {
                "HD Mecânico (HDD)".to_string()
            } else {
                "SSD SATA".to_string()
            };
            let perf = crate::storage_perf::evaluate_drive(
                d.model.trim(),
                is_nvme,
                is_hdd,
                supports_nvme_likely,
            );
            StorageDriveInfo {
                model: d.model.trim().to_string(),
                kind,
                capacity_gb: cap_gb,
                is_hdd,
                is_nvme,
                read_mb_s: perf.read_mb_s,
                write_mb_s: perf.write_mb_s,
                pcie_gen: perf.pcie_gen,
                tier_label: perf.tier_label,
                strengths: perf.strengths,
                weaknesses: perf.weaknesses,
                reference_read_mb_s: perf.reference_read_mb_s,
                reference_write_mb_s: perf.reference_write_mb_s,
                reference_label: perf.reference_label,
            }
        })
        .collect();

    let total_storage_gb: u32 = drives.iter().map(|d| d.capacity_gb).sum();
    let has_nvme = drives.iter().any(|d| d.is_nvme);
    let has_ssd = drives.iter().any(|d| !d.is_hdd);
    let has_hdd = drives.iter().any(|d| d.is_hdd);

    let (storage_status, storage_note) = if !has_ssd {
        (
            UpgradeabilityStatus::Trocavel,
            "Sistema operando apenas em HD mecânico — instalar um SSD traz o maior ganho imediato de velocidade.".to_string(),
        )
    } else if !has_nvme && supports_nvme_likely {
        (
            UpgradeabilityStatus::Expansivel,
            "SSD SATA detectado — você pode adicionar um SSD NVMe M.2 até 6x mais rápido.".to_string(),
        )
    } else if total_storage_gb < 600 {
        (
            UpgradeabilityStatus::Expansivel,
            format!("Espaço total de {} — recomendado expandir com SSD de 1 TB.", format_storage_gb(total_storage_gb)),
        )
    } else {
        (
            UpgradeabilityStatus::Otimo,
            format!("{} em armazenamento rápido.", format_storage_gb(total_storage_gb)),
        )
    };

    let storage = StorageSummary {
        total_gb: total_storage_gb,
        has_nvme,
        has_ssd,
        has_hdd,
        drives,
        status: storage_status,
        status_note: storage_note,
    };

    let mut bottlenecks = Vec::new();
    let mut strengths = Vec::new();
    let mut recommendations = Vec::new();

    if !ram_gen.starts_with("LP") {
        if free_slots > 0 && used_slots == 1 {
            let stick = &sticks[0];
            let decoded = crate::ram_decoder::decode_ram_stick(
                &stick.manufacturer,
                &stick.part_number,
                stick.capacity_gb,
                &stick.generation,
                stick.speed_mhz,
                &stick.form_factor,
            );
            let target = if !stick.part_number.is_empty() {
                format!("{} — Código: {}", stick.commercial_name, stick.part_number)
            } else {
                stick.commercial_name.clone()
            };
            let mut notes = vec![
                format!(
                    "Pente atual detectado: {} instalado no slot {}.",
                    stick.commercial_name, stick.slot
                ),
            ];
            if let Some(ref next_slot) = recommended_next_slot {
                notes.push(format!(
                    "Onde encaixar o novo pente: {} (ativa Dual Channel).",
                    next_slot
                ));
            }
            if let Some(rated) = stick.rated_speed_mhz {
                if rated > stick.speed_mhz {
                    notes.push(format!(
                        "Dica BIOS: seu pente suporta {} MHz, mas está rodando a {} MHz — ative EXPO/XMP na BIOS.",
                        rated, stick.speed_mhz
                    ));
                }
            }
            notes.push(format!(
                "Você tem {} slot(s) livre(s) na placa-mãe ({} {}).",
                free_slots, stick.generation, stick.form_factor
            ));
            if !stick.part_number.is_empty() {
                notes.push(format!(
                    "Part Number exato: {} (comprar o mesmo modelo garante 100% de compatibilidade em Dual Channel).",
                    stick.part_number
                ));
            }
            recommendations.push(UpgradeRecommendation {
                id: "ram-add-matching".to_string(),
                category: ComponentCategory::Ram,
                action_kind: UpgradeActionKind::AddModule,
                priority: UpgradePriority::Alta,
                title: format!(
                    "Adicionar +1 pente idêntico ({}GB {})",
                    stick.capacity_gb, stick.manufacturer
                ),
                subtitle: "Mesma memória do seu PC — ativa Dual Channel sem desperdiçar o pente atual".to_string(),
                current_summary: format!(
                    "{} · Slot: {}",
                    stick.commercial_name, stick.slot
                ),
                target_model: target.clone(),
                search_query: decoded.exact_search_query.clone(),
                exact_part_number: if stick.part_number.is_empty() {
                    None
                } else {
                    Some(stick.part_number.clone())
                },
                compatibility_notes: notes,
                estimated_gain: "+15% a +30% em jogos e multitarefa".to_string(),
                estimated_price_brl: if stick.generation == "DDR5" {
                    "R$ 320 – R$ 520".to_string()
                } else {
                    "R$ 130 – R$ 230".to_string()
                },
                store_links: build_store_links(&decoded.exact_search_query),
                install_guide: guides::ram_guide(&form_factor, true),
            });
            bottlenecks.push(format!(
                "Memória RAM em Single Channel ({} no slot {}) com {} slot(s) livre(s).",
                stick.commercial_name, stick.slot, free_slots
            ));
        } else if free_slots > 0 && total_ram_gb <= 16 {
            let add_size = sticks.first().map(|s| s.capacity_gb).unwrap_or(8);
            let target = format!(
                "Memória RAM {}GB {} {}MHz {}",
                add_size, ram_gen, active_speed_mhz, ram_ff
            );
            recommendations.push(UpgradeRecommendation {
                id: "ram-expand-extra".to_string(),
                category: ComponentCategory::Ram,
                action_kind: UpgradeActionKind::AddModule,
                priority: UpgradePriority::Media,
                title: format!("Expandir RAM usando {} slot(s) livre(s)", free_slots),
                subtitle: "Adicione mais memória mantendo os pentes existentes".to_string(),
                current_summary: format!(
                    "{}GB total ({} de {} slots ocupados)",
                    total_ram_gb, used_slots, total_slots
                ),
                target_model: target.clone(),
                search_query: format!("Memoria RAM {}GB {} {}", add_size, ram_gen, ram_ff),
                exact_part_number: None,
                compatibility_notes: vec![
                    format!("Compatível com geração {} e formato {}.", ram_gen, ram_ff),
                    format!("Frequência recomendada: {} MHz ou superior.", active_speed_mhz),
                    format!("Limite da placa-mãe: até {} GB.", max_ram_gb),
                ],
                estimated_gain: "Mais folga para navegador, edição e jogos pesados".to_string(),
                estimated_price_brl: if ram_gen == "DDR5" {
                    "R$ 260 – R$ 480".to_string()
                } else {
                    "R$ 140 – R$ 260".to_string()
                },
                store_links: build_store_links(&target),
                install_guide: guides::ram_guide(&form_factor, true),
            });
        }

        if total_ram_gb < 32 {
            let kit_speed = if ram_gen == "DDR5" { 5600 } else { 3200 };
            let target = format!("Kit Memória RAM 32GB (2x16GB) {} {}MHz {}", ram_gen, kit_speed, ram_ff);
            recommendations.push(UpgradeRecommendation {
                id: "ram-kit-32gb".to_string(),
                category: ComponentCategory::Ram,
                action_kind: UpgradeActionKind::ReplaceUpgrade,
                priority: if total_ram_gb <= 8 && free_slots == 0 {
                    UpgradePriority::Alta
                } else {
                    UpgradePriority::Baixa
                },
                title: "Upgrade para Kit 32GB (2x16GB Dual Channel)".to_string(),
                subtitle: "Ideal para jogos AAA, máquinas virtuais, edição de vídeo e IA local".to_string(),
                current_summary: format!("{}GB {} {}MHz", total_ram_gb, ram_gen, active_speed_mhz),
                target_model: target.clone(),
                search_query: format!("Memoria RAM 32GB 2x16GB {} {}", ram_gen, ram_ff),
                exact_part_number: None,
                compatibility_notes: vec![
                    format!("Substitui os pentes atuais por kit pareado {} {}.", ram_gen, ram_ff),
                    format!("Suportado pelo limite de {} GB da placa-mãe.", max_ram_gb),
                ],
                estimated_gain: "Elimina engasgos de memória em multitarefa pesada".to_string(),
                estimated_price_brl: if ram_gen == "DDR5" {
                    "R$ 680 – R$ 980".to_string()
                } else {
                    "R$ 380 – R$ 550".to_string()
                },
                store_links: build_store_links(&format!("Memoria RAM 32GB 2x16GB {} {}", ram_gen, ram_ff)),
                install_guide: guides::ram_guide(&form_factor, false),
            });
        } else {
            strengths.push(format!("{} GB de RAM {} em {}.", total_ram_gb, ram_gen, channel_mode));
        }
    }

    if !has_ssd {
        let is_nvme = supports_nvme_likely;
        let target = if is_nvme {
            "SSD 1TB Kingston NV3 NVMe M.2".to_string()
        } else {
            "SSD 1TB Kingston A400 SATA 2.5".to_string()
        };
        bottlenecks.push("Sem SSD detectado — o HD mecânico limita drasticamente o tempo de boot e carregamento.".to_string());
        recommendations.push(UpgradeRecommendation {
            id: "storage-first-ssd".to_string(),
            category: ComponentCategory::Storage,
            action_kind: UpgradeActionKind::AddDrive,
            priority: UpgradePriority::Alta,
            title: if is_nvme {
                "Instalar SSD NVMe M.2 de 1TB para o Windows".to_string()
            } else {
                "Instalar SSD SATA de 1TB para o Windows".to_string()
            },
            subtitle: "O upgrade com maior sensação imediata de velocidade no dia a dia".to_string(),
            current_summary: format!("{} apenas em HDD", format_storage_gb(total_storage_gb)),
            target_model: target.clone(),
            search_query: target.clone(),
            exact_part_number: None,
            compatibility_notes: vec![
                if is_nvme {
                    "Verifique visualmente se a placa-mãe tem conector M.2 livre (padrão 2280).".to_string()
                } else {
                    "Compatível com qualquer porta SATA de 2.5\".".to_string()
                },
                "Você pode manter o HD antigo como armazenamento secundário de arquivos.".to_string(),
            ],
            estimated_gain: "Windows liga até 5x mais rápido".to_string(),
            estimated_price_brl: "R$ 360 – R$ 480".to_string(),
            store_links: build_store_links(&target),
            install_guide: guides::storage_guide(is_nvme),
        });
    } else if !has_nvme && supports_nvme_likely {
        let target = "SSD 1TB Kingston NV3 NVMe M.2 PCIe 4.0".to_string();
        recommendations.push(UpgradeRecommendation {
            id: "storage-add-nvme".to_string(),
            category: ComponentCategory::Storage,
            action_kind: UpgradeActionKind::AddDrive,
            priority: UpgradePriority::Media,
            title: "Adicionar SSD NVMe M.2 de 1TB".to_string(),
            subtitle: "Leitura até 6x mais rápida que SSD SATA tradicional".to_string(),
            current_summary: format!("{} (SSD SATA sem NVMe)", format_storage_gb(total_storage_gb)),
            target_model: target.clone(),
            search_query: "SSD 1TB NVMe M.2 2280".to_string(),
            exact_part_number: None,
            compatibility_notes: vec![
                "Formato padrão M.2 2280 compatível com PCIe 3.0 e PCIe 4.0.".to_string(),
                "Pode trabalhar em conjunto com seu SSD SATA atual.".to_string(),
            ],
            estimated_gain: "Carregamento instantâneo de jogos e projetos grandes".to_string(),
            estimated_price_brl: "R$ 370 – R$ 490".to_string(),
            store_links: build_store_links("SSD 1TB NVMe M.2 2280"),
            install_guide: guides::storage_guide(true),
        });
    } else if total_storage_gb < 600 {
        let target = "SSD 1TB NVMe M.2 2280".to_string();
        recommendations.push(UpgradeRecommendation {
            id: "storage-expand-1tb".to_string(),
            category: ComponentCategory::Storage,
            action_kind: UpgradeActionKind::AddDrive,
            priority: UpgradePriority::Media,
            title: "Expandir armazenamento com +1TB NVMe".to_string(),
            subtitle: "Mais espaço para jogos modernos e arquivos sem perder velocidade".to_string(),
            current_summary: format!("{} totais", format_storage_gb(total_storage_gb)),
            target_model: target.clone(),
            search_query: target.clone(),
            exact_part_number: None,
            compatibility_notes: vec![
                "Confira se há um segundo slot M.2 livre na placa-mãe; se não houver, use SSD SATA 2.5\" ou clone para o novo NVMe.".to_string(),
            ],
            estimated_gain: "Mais que dobra o espaço de alta velocidade".to_string(),
            estimated_price_brl: "R$ 370 – R$ 500".to_string(),
            store_links: build_store_links(&target),
            install_guide: guides::storage_guide(true),
        });
    } else {
        strengths.push(format!("Armazenamento rápido com {}.", format_storage_gb(total_storage_gb)));
    }

    let best_gpu = gpus.iter().max_by_key(|g| g.tier_score);
    let gpu_score = best_gpu.map(|g| g.tier_score).unwrap_or(25);
    if matches!(form_factor, FormFactor::Desktop) {
        if let Some(gpu) = best_gpu {
            if gpu.is_integrated || gpu.tier_score < 55 {
                let target = "Placa de Vídeo RX 6600 8GB ou RTX 4060 8GB".to_string();
                let query = "Placa de Video RTX 4060 8GB".to_string();
                bottlenecks.push(format!(
                    "Placa de vídeo ({}) é o principal gargalo para jogos e aceleração gráfica.",
                    gpu.name
                ));
                recommendations.push(UpgradeRecommendation {
                    id: "gpu-upgrade-mid".to_string(),
                    category: ComponentCategory::Gpu,
                    action_kind: if gpu.is_integrated {
                        UpgradeActionKind::AddModule
                    } else {
                        UpgradeActionKind::ReplaceUpgrade
                    },
                    priority: UpgradePriority::Alta,
                    title: if gpu.is_integrated {
                        "Instalar Placa de Vídeo Dedicada (RTX 4060 / RX 6600)".to_string()
                    } else {
                        "Trocar GPU por RTX 4060 8GB (Salto em Full HD)".to_string()
                    },
                    subtitle: "Salto massivo em jogos 1080p, DLSS/FSR e renderização".to_string(),
                    current_summary: format!("{} ({:.0} GB VRAM)", gpu.name, gpu.vram_gb),
                    target_model: target,
                    search_query: query.clone(),
                    exact_part_number: None,
                    compatibility_notes: vec![
                        "Usa slot PCIe x16 padrão da placa-mãe.".to_string(),
                        "Requer fonte real de pelo menos 500W–550W 80 Plus com conector PCIe 8 pinos.".to_string(),
                        "Baixo consumo (~115W na RTX 4060), cabe na maioria dos gabinetes.".to_string(),
                    ],
                    estimated_gain: "+150% a +400% em desempenho gráfico".to_string(),
                    estimated_price_brl: "R$ 1.350 – R$ 1.950".to_string(),
                    store_links: build_store_links(&query),
                    install_guide: guides::gpu_guide(),
                });
            } else if gpu.tier_score < 80 {
                let query = "Placa de Video RTX 4070 Super 12GB".to_string();
                recommendations.push(UpgradeRecommendation {
                    id: "gpu-upgrade-high".to_string(),
                    category: ComponentCategory::Gpu,
                    action_kind: UpgradeActionKind::ReplaceUpgrade,
                    priority: UpgradePriority::Media,
                    title: "Upgrade para 1440p Ultra (RTX 4070 Super / RX 7800 XT)".to_string(),
                    subtitle: "12GB–16GB de VRAM para jogos em Quad HD e IA generativa".to_string(),
                    current_summary: format!("{} ({:.0} GB VRAM)", gpu.name, gpu.vram_gb),
                    target_model: "RTX 4070 Super 12GB ou RX 7800 XT 16GB".to_string(),
                    search_query: query.clone(),
                    exact_part_number: None,
                    compatibility_notes: vec![
                        "Recomendado fonte de 650W ou 750W 80 Plus Gold.".to_string(),
                        "Verifique comprimento máximo de GPU suportado pelo seu gabinete.".to_string(),
                    ],
                    estimated_gain: "+55% a +85% em Quad HD (1440p)".to_string(),
                    estimated_price_brl: "R$ 3.600 – R$ 4.500".to_string(),
                    store_links: build_store_links(&query),
                    install_guide: guides::gpu_guide(),
                });
            } else {
                strengths.push(format!("GPU dedicada de alto nível ({}).", gpu.name));
            }
        }
    }

    if matches!(form_factor, FormFactor::Desktop) && cpu_score < 80 {
        let (target_cpu, query, price, gain) = match socket.as_str() {
            "AM4" => (
                "AMD Ryzen 7 5700X3D (ou Ryzen 5 5600)",
                "Processador AMD Ryzen 7 5700X3D AM4",
                "R$ 1.250 – R$ 1.650",
                "+35% a +70% em jogos competitivos sem trocar placa-mãe",
            ),
            "AM5" => (
                "AMD Ryzen 7 7800X3D",
                "Processador AMD Ryzen 7 7800X3D AM5",
                "R$ 2.300 – R$ 2.800",
                "+40% em jogos e multitarefa",
            ),
            "LGA 1700" => (
                "Intel Core i5-14600KF (ou i7-14700K)",
                "Processador Intel Core i5 14600KF LGA 1700",
                "R$ 1.450 – R$ 1.950",
                "+40% a +65% em produtividade e jogos",
            ),
            "LGA 1200" => (
                "Intel Core i7-11700 (ou i5-11400F)",
                "Processador Intel Core i7 11700 LGA 1200",
                "R$ 900 – R$ 1.350",
                "+30% a +50% sem trocar placa-mãe",
            ),
            _ => (
                "Kit Upgrade Placa-Mãe + CPU + RAM (AM5 / LGA 1700)",
                "Kit Upgrade Ryzen 5 7600 B650 DDR5",
                "R$ 2.200 – R$ 2.900",
                "Atualiza toda a plataforma para geração atual",
            ),
        };
        if cpu_score < 60 {
            bottlenecks.push(format!("Processador ({}) pode limitar GPUs mais recentes.", cpu.name));
        }
        recommendations.push(UpgradeRecommendation {
            id: "cpu-upgrade".to_string(),
            category: ComponentCategory::Cpu,
            action_kind: UpgradeActionKind::ReplaceUpgrade,
            priority: if cpu_score < 55 {
                UpgradePriority::Alta
            } else {
                UpgradePriority::Media
            },
            title: format!("Upgrade de Processador: {}", target_cpu),
            subtitle: format!("Compatível com o socket {} da sua placa-mãe", socket),
            current_summary: format!("{} ({} núcleos / {} threads)", cpu.name, cpu.cores, cpu.threads),
            target_model: target_cpu.to_string(),
            search_query: query.to_string(),
            exact_part_number: None,
            compatibility_notes: vec![
                format!("Socket detectado: {}.", socket),
                "Atualize a BIOS da placa-mãe antes de remover o processador antigo.".to_string(),
                "Considere um Air Cooler torre de 120mm (ex: DeepCool AG400) se usar cooler box.".to_string(),
            ],
            estimated_gain: gain.to_string(),
            estimated_price_brl: price.to_string(),
            store_links: build_store_links(query),
            install_guide: guides::cpu_guide(&socket),
        });
    } else if cpu_score >= 80 {
        strengths.push(format!("Processador excelente ({}).", cpu.name));
    }

    let ram_score: u8 = if total_ram_gb >= 32 && used_slots >= 2 {
        95
    } else if total_ram_gb >= 16 && used_slots >= 2 {
        80
    } else if total_ram_gb >= 16 {
        65
    } else if total_ram_gb >= 8 && used_slots >= 2 {
        52
    } else {
        35
    };
    let storage_score: u8 = if has_nvme && total_storage_gb >= 900 {
        95
    } else if has_nvme {
        80
    } else if has_ssd {
        65
    } else {
        28
    };

    let overall_score = ((cpu_score as u32 * 30
        + gpu_score as u32 * 35
        + ram_score as u32 * 20
        + storage_score as u32 * 15)
        / 100) as u8;

    recommendations.sort_by_key(|r| match r.priority {
        UpgradePriority::Alta => 0,
        UpgradePriority::Media => 1,
        UpgradePriority::Baixa => 2,
    });

    let manual_spec = crate::motherboard_db::build_motherboard_manual_spec(&motherboard, &form_factor);

    HardwareProfile {
        hostname: if raw.hostname.trim().is_empty() {
            "Meu Computador".to_string()
        } else {
            raw.hostname.trim().to_string()
        },
        os_name: if raw.os_name.trim().is_empty() {
            "Windows".to_string()
        } else {
            raw.os_name.trim().to_string()
        },
        form_factor,
        overall_score,
        motherboard,
        cpu,
        ram,
        gpus,
        storage,
        bottlenecks,
        strengths,
        recommendations,
        manual_spec,
    }
}
