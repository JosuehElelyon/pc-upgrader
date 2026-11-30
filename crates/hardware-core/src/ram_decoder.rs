use crate::domain::RamStickInfo;

#[derive(Debug, Clone)]
pub struct DecodedRamModel {
    pub commercial_name: String,
    pub brand: String,
    pub rated_mhz: Option<u32>,
    pub cas_latency: Option<u32>,
    pub exact_search_query: String,
}

fn extract_digits_after(s: &str, prefix: &str, max_len: usize) -> Option<u32> {
    let idx = s.find(prefix)?;
    let rest = &s[idx + prefix.len()..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).take(max_len).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u32>().ok()
    }
}

pub fn decode_ram_stick(
    manufacturer: &str,
    part_number: &str,
    capacity_gb: u32,
    generation: &str,
    active_mhz: u32,
    form_factor: &str,
) -> DecodedRamModel {
    let pn = part_number.trim().to_uppercase();
    let mfg_upper = manufacturer.trim().to_uppercase();

    let mut brand = if mfg_upper.contains("A-DATA") || mfg_upper.contains("ADATA") || pn.starts_with("AX") {
        if pn.starts_with("AX") {
            "XPG (ADATA)".to_string()
        } else {
            "ADATA".to_string()
        }
    } else if mfg_upper.contains("KINGSTON") || pn.starts_with("KF") || pn.starts_with("KVR") {
        "Kingston".to_string()
    } else if mfg_upper.contains("CORSAIR") || pn.starts_with("CMK") || pn.starts_with("CMH") || pn.starts_with("CMW") {
        "Corsair".to_string()
    } else if mfg_upper.contains("CRUCIAL") || mfg_upper.contains("MICRON") || pn.starts_with("CT") {
        "Crucial".to_string()
    } else if mfg_upper.contains("G.SKILL") || mfg_upper.contains("GSKILL") || pn.starts_with("F4-") || pn.starts_with("F5-") {
        "G.Skill".to_string()
    } else if mfg_upper.contains("TEAM") || pn.starts_with("TLZ") || pn.starts_with("FF3D") || pn.starts_with("FLBD") {
        "TeamGroup".to_string()
    } else if mfg_upper.contains("SAMSUNG") || pn.starts_with("M378") || pn.starts_with("M471") {
        "Samsung".to_string()
    } else if mfg_upper.contains("HYNIX") || pn.starts_with("HMA") || pn.starts_with("HMCG") {
        "SK hynix".to_string()
    } else if !manufacturer.trim().is_empty() && !mfg_upper.contains("UNKNOWN") && !mfg_upper.contains("GENÉRICO") {
        manufacturer.trim().to_string()
    } else {
        "Memória RAM".to_string()
    };

    let mut line_name = String::new();
    let mut rated_mhz: Option<u32> = None;
    let mut cas_latency: Option<u32> = None;

    if pn.starts_with("AX5U") || pn.starts_with("AX4U") {
        brand = "XPG".to_string();
        rated_mhz = extract_digits_after(&pn, "U", 4);
        cas_latency = extract_digits_after(&pn, "C", 2);
        line_name = if pn.contains("BLA") || pn.contains("SLAB") || pn.contains("LAB") {
            "Lancer Blade".to_string()
        } else if pn.contains("LANC") || pn.contains("LB") {
            "Lancer".to_string()
        } else if pn.contains("D35") {
            "Gammix D35".to_string()
        } else if pn.contains("D45") {
            "Gammix D45".to_string()
        } else if pn.contains("D50") {
            "Spectrix D50".to_string()
        } else {
            "Lancer".to_string()
        };
    } else if pn.starts_with("KF5") || pn.starts_with("KF4") {
        brand = "Kingston".to_string();
        line_name = "Fury Beast".to_string();
        if pn.starts_with("KF5") {
            if let Some(v) = extract_digits_after(&pn, "KF5", 2) {
                rated_mhz = Some(v * 100);
            }
        } else if let Some(v) = extract_digits_after(&pn, "KF4", 2) {
            rated_mhz = Some(v * 100);
        }
        cas_latency = extract_digits_after(&pn, "C", 2);
    } else if pn.starts_with("CMK") || pn.starts_with("CMH") || pn.starts_with("CMW") {
        brand = "Corsair".to_string();
        line_name = if pn.starts_with("CMH") || pn.starts_with("CMW") {
            "Vengeance RGB".to_string()
        } else {
            "Vengeance".to_string()
        };
        cas_latency = extract_digits_after(&pn, "C", 2);
    } else if pn.starts_with("F5-") || pn.starts_with("F4-") {
        brand = "G.Skill".to_string();
        line_name = if pn.contains("TZ5") {
            "Trident Z5".to_string()
        } else if pn.contains("RS5") {
            "Ripjaws S5".to_string()
        } else {
            "Ripjaws".to_string()
        };
        rated_mhz = extract_digits_after(&pn, "-", 4);
    } else if pn.starts_with("CT") {
        brand = "Crucial".to_string();
        line_name = if pn.contains("P") { "Pro".to_string() } else { "Basics".to_string() };
    }

    let display_mhz = rated_mhz.unwrap_or(active_mhz);
    let cl_suffix = cas_latency.map(|c| format!(" CL{}", c)).unwrap_or_default();
    let model_prefix = if line_name.is_empty() {
        brand.clone()
    } else {
        format!("{} {}", brand, line_name)
    };

    let commercial_name = format!(
        "{} {}GB {} {}MHz{} ({})",
        model_prefix, capacity_gb, generation, display_mhz, cl_suffix, form_factor
    );

    let exact_search_query = if !line_name.is_empty() {
        format!("Memoria {} {}GB {} {}MHz {}", model_prefix, capacity_gb, generation, display_mhz, form_factor)
    } else if brand != "Memória RAM" {
        format!("Memoria {} {}GB {} {}MHz {}", brand, capacity_gb, generation, display_mhz, form_factor)
    } else {
        format!("Memoria RAM {}GB {} {}MHz {}", capacity_gb, generation, display_mhz, form_factor)
    };

    DecodedRamModel {
        commercial_name,
        brand,
        rated_mhz,
        cas_latency,
        exact_search_query,
    }
}

pub fn format_slot_location(bank_label: &str, device_locator: &str, idx: usize) -> String {
    let bank = bank_label.trim();
    let loc = device_locator.trim();
    match (!bank.is_empty(), !loc.is_empty()) {
        (true, true) if !loc.eq_ignore_ascii_case(bank) => format!("{} · {}", bank, loc),
        (_, true) => loc.to_string(),
        (true, false) => bank.to_string(),
        (false, false) => format!("Slot {}", idx + 1),
    }
}

pub fn suggest_dual_channel_slot(sticks: &[RamStickInfo], total_slots: u32) -> Option<String> {
    if sticks.len() != 1 || total_slots < 2 {
        return None;
    }
    let current = sticks[0].slot.to_uppercase();
    if current.contains("CHANNEL B") {
        return Some("Canal A · mesmo índice do slot atual (ex.: P0 CHANNEL A / A2)".to_string());
    }
    if current.contains("CHANNEL A") {
        return Some("Canal B · mesmo índice do slot atual (ex.: P0 CHANNEL B / B2)".to_string());
    }
    if current.contains("A2") {
        return Some("Slot B2 (4º slot a partir do processador)".to_string());
    }
    if current.contains("B2") {
        return Some("Slot A2 (2º slot a partir do processador)".to_string());
    }
    if current.contains("A1") {
        return Some("Slot B1 (3º slot a partir do processador)".to_string());
    }
    if current.contains("B1") {
        return Some("Slot A1 (1º slot a partir do processador)".to_string());
    }
    if total_slots >= 4 {
        Some("Slot alternado do outro canal (pule 1 slot vazio entre os dois pentes)".to_string())
    } else {
        Some("Slot 2 livre ao lado do pente atual".to_string())
    }
}
