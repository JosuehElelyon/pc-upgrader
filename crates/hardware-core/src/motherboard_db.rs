use crate::analyzer::{build_store_links, encode_query};
use crate::domain::*;

fn detect_chipset(model: &str, socket: &str) -> String {
    let m = model.to_uppercase();
    let known = [
        "X870E", "X870", "B850", "B840", "X670E", "X670", "B650E", "B650", "A620",
        "X570", "B550", "A520", "X470", "B450", "A320",
        "Z890", "B860", "Z790", "B760", "H770", "Z690", "B660", "H670", "H610",
        "Z590", "B560", "H510", "Z490", "B460", "H410",
        "Z390", "B365", "B360", "H310",
    ];
    for chip in known {
        if m.contains(chip) {
            return chip.to_string();
        }
    }
    match socket {
        "AM5" => "AM5 (Série 600/800)".to_string(),
        "AM4" => "AM4 (Série 300/400/500)".to_string(),
        "LGA 1700" => "LGA 1700 (Série 600/700)".to_string(),
        "LGA 1851" => "LGA 1851 (Série 800)".to_string(),
        "LGA 1200" => "LGA 1200 (Série 400/500)".to_string(),
        _ => "Padrão OEM".to_string(),
    }
}

fn item(
    id: &str,
    category: ComponentCategory,
    tier: CompatibleTier,
    name: &str,
    specs: &str,
    why_compatible: &str,
    search_query: &str,
    estimated_price_brl: &str,
) -> CompatibleItem {
    CompatibleItem {
        id: id.to_string(),
        category,
        tier,
        name: name.to_string(),
        specs: specs.to_string(),
        why_compatible: why_compatible.to_string(),
        search_query: search_query.to_string(),
        estimated_price_brl: estimated_price_brl.to_string(),
        store_links: build_store_links(search_query),
    }
}

pub fn build_motherboard_manual_spec(
    mb: &MotherboardInfo,
    form_factor: &FormFactor,
) -> ManualSpecSummary {
    let chipset = detect_chipset(&mb.model, &mb.socket);
    let board_query = format!("{} {}", mb.manufacturer, mb.model).trim().to_string();
    let manual_search_url = format!(
        "https://www.google.com/search?q={}",
        encode_query(&format!("{} manual pdf especificacoes", board_query))
    );
    let qvl_search_url = format!(
        "https://www.google.com/search?q={}",
        encode_query(&format!("{} QVL memory support list", board_query))
    );
    let bios_search_url = format!(
        "https://www.google.com/search?q={}",
        encode_query(&format!("{} BIOS download suporte oficial", board_query))
    );

    let is_ddr5 = mb.memory_generation == "DDR5";
    let is_notebook = matches!(form_factor, FormFactor::Notebook);
    let ff = mb.memory_form_factor.as_str();

    let (ram_speeds, ram_sweet_spot) = if is_ddr5 {
        (
            vec![
                "4800 MHz (JEDEC nativo)".to_string(),
                "5200 MHz (JEDEC / XMP)".to_string(),
                "5600 MHz (EXPO / XMP)".to_string(),
                "6000 MHz (EXPO / XMP — Ideal)".to_string(),
                "6400+ MHz (OC via BIOS)".to_string(),
            ],
            format!("2x16GB (32GB) DDR5 6000MHz CL30 {} (EXPO/XMP)", ff),
        )
    } else if mb.memory_generation == "DDR3" {
        (
            vec![
                "1333 MHz (JEDEC)".to_string(),
                "1600 MHz (Padrão)".to_string(),
                "1866 MHz (XMP)".to_string(),
            ],
            format!("2x8GB (16GB) DDR3 1600MHz {}", ff),
        )
    } else {
        (
            vec![
                "2400 MHz (JEDEC)".to_string(),
                "2666 MHz (JEDEC)".to_string(),
                "3000 MHz (XMP / DOCP)".to_string(),
                "3200 MHz (XMP / DOCP — Ideal)".to_string(),
                "3600 MHz (OC via BIOS)".to_string(),
            ],
            format!("2x16GB (32GB) DDR4 3200MHz CL16 {}", ff),
        )
    };

    let (cpu_gens, pcie_gpu, m2_spec) = match mb.socket.as_str() {
        "AM5" => (
            "AMD Ryzen Série 7000, 8000G e 9000 (atualize a BIOS para Série 9000)".to_string(),
            "PCIe 4.0 / 5.0 x16 — suporta qualquer GPU atual sem limitação".to_string(),
            "Slots M.2 NVMe PCIe 4.0 x4 (2280) + portas SATA III 6Gb/s".to_string(),
        ),
        "AM4" => (
            "AMD Ryzen Série 3000, 4000G e 5000 (5000X3D com BIOS atualizada)".to_string(),
            "PCIe 3.0 / 4.0 x16 — compatível com RTX 4000 / RX 7000".to_string(),
            "Slot M.2 NVMe PCIe 3.0/4.0 x4 (2280) + portas SATA III 6Gb/s".to_string(),
        ),
        "LGA 1700" => (
            "Intel Core 12ª, 13ª e 14ª Geração (BIOS atualizada para 14ª Gen)".to_string(),
            "PCIe 4.0 / 5.0 x16 — compatível com todas as GPUs modernas".to_string(),
            "Slots M.2 NVMe PCIe 4.0 x4 (2280) + portas SATA III 6Gb/s".to_string(),
        ),
        "LGA 1200" => (
            "Intel Core 10ª e 11ª Geração".to_string(),
            "PCIe 3.0 / 4.0 x16".to_string(),
            "Slot M.2 NVMe PCIe 3.0 x4 + portas SATA III 6Gb/s".to_string(),
        ),
        _ => (
            if is_notebook {
                "Processador BGA soldado na placa-mãe do notebook".to_string()
            } else {
                format!("Processadores compatíveis com socket {}", mb.socket)
            },
            if is_notebook {
                "GPU integrada/dedicada soldada no chassi".to_string()
            } else {
                "Slot PCIe x16 padrão".to_string()
            },
            "M.2 NVMe 2280 e/ou SATA 2.5\" (confirme no manual da placa)".to_string(),
        ),
    };

    let mut items = Vec::new();

    if is_ddr5 {
        items.push(item(
            "manual-ram-std",
            ComponentCategory::Ram,
            CompatibleTier::Padrao,
            &format!("1x 16GB DDR5 5200MHz {} (Kingston Fury / XPG)", ff),
            "16GB · 5200MHz · CL40 · 1.1V–1.25V",
            "Compatível nativamente com placas DDR5 — ótimo para parear com pente existente.",
            &format!("Memoria RAM 16GB DDR5 5200MHz {}", ff),
            "R$ 320 – R$ 460",
        ));
        items.push(item(
            "manual-ram-ideal",
            ComponentCategory::Ram,
            CompatibleTier::Ideal,
            &format!("Kit 32GB (2x16GB) DDR5 6000MHz CL30 {} (EXPO/XMP)", ff),
            "32GB Dual Channel · 6000MHz · Baixa latência CL30",
            "Ponto ideal (Sweet Spot) recomendado para placas AM5 e LGA 1700 DDR5.",
            &format!("Memoria RAM 32GB 2x16GB DDR5 6000MHz {}", ff),
            "R$ 750 – R$ 1.050",
        ));
        items.push(item(
            "manual-ram-top",
            ComponentCategory::Ram,
            CompatibleTier::TopoDeLinha,
            &format!("Kit 64GB (2x32GB) DDR5 6000MHz {} (Corsair Vengeance / XPG Lancer)", ff),
            "64GB Dual Channel · 6000MHz · Para edição 4K, IA local e servidores",
            "Usa apenas 2 slots (melhor estabilidade em DDR5) mantendo folga no limite da placa.",
            &format!("Memoria RAM 64GB 2x32GB DDR5 6000MHz {}", ff),
            "R$ 1.450 – R$ 1.950",
        ));
    } else {
        items.push(item(
            "manual-ram-std",
            ComponentCategory::Ram,
            CompatibleTier::Padrao,
            &format!("1x 8GB {} 3200MHz {} (Kingston Fury Beast)", mb.memory_generation, ff),
            "8GB · 3200MHz · CL16 · 1.35V",
            "Padrão mais difundido em listas QVL de placas DDR4.",
            &format!("Memoria RAM 8GB {} 3200MHz {}", mb.memory_generation, ff),
            "R$ 130 – R$ 190",
        ));
        items.push(item(
            "manual-ram-ideal",
            ComponentCategory::Ram,
            CompatibleTier::Ideal,
            &format!("Kit 32GB (2x16GB) {} 3200MHz CL16 {}", mb.memory_generation, ff),
            "32GB Dual Channel · 3200MHz · XMP/DOCP",
            "Melhor equilíbrio entre estabilidade, capacidade e preço para o chipset.",
            &format!("Memoria RAM 32GB 2x16GB {} 3200MHz {}", mb.memory_generation, ff),
            "R$ 390 – R$ 560",
        ));
        items.push(item(
            "manual-ram-top",
            ComponentCategory::Ram,
            CompatibleTier::TopoDeLinha,
            &format!("Kit 64GB (2x32GB) {} 3600MHz {}", mb.memory_generation, ff),
            "64GB Dual Channel · 3600MHz · Alto desempenho",
            "Máxima densidade em 2 pentes suportada pela placa-mãe.",
            &format!("Memoria RAM 64GB 2x32GB {} 3600MHz {}", mb.memory_generation, ff),
            "R$ 850 – R$ 1.150",
        ));
    }

    if !is_notebook {
        match mb.socket.as_str() {
            "AM5" => {
                items.push(item(
                    "manual-cpu-std",
                    ComponentCategory::Cpu,
                    CompatibleTier::Padrao,
                    "AMD Ryzen 5 7600 / 7600X",
                    "6 Núcleos · 12 Threads · Até 5.3 GHz · AM5",
                    "Excelente porta de entrada AM5 com baixo consumo.",
                    "Processador AMD Ryzen 5 7600 AM5",
                    "R$ 1.150 – R$ 1.450",
                ));
                items.push(item(
                    "manual-cpu-ideal",
                    ComponentCategory::Cpu,
                    CompatibleTier::Ideal,
                    "AMD Ryzen 7 7800X3D",
                    "8 Núcleos · 16 Threads · 96MB 3D V-Cache · AM5",
                    "Um dos processadores mais eficientes e rápidos do mundo para jogos em AM5.",
                    "Processador AMD Ryzen 7 7800X3D AM5",
                    "R$ 2.350 – R$ 2.850",
                ));
                items.push(item(
                    "manual-cpu-top",
                    ComponentCategory::Cpu,
                    CompatibleTier::TopoDeLinha,
                    "AMD Ryzen 7 9800X3D / Ryzen 9 9950X",
                    "8C–16C · Arquitetura Zen 5 · Máximo da plataforma AM5",
                    "Topo absoluto aceito em placas AM5 (requer atualização prévia da BIOS).",
                    "Processador AMD Ryzen 7 9800X3D AM5",
                    "R$ 3.100 – R$ 4.400",
                ));
            }
            "AM4" => {
                items.push(item(
                    "manual-cpu-std",
                    ComponentCategory::Cpu,
                    CompatibleTier::Padrao,
                    "AMD Ryzen 5 5600",
                    "6 Núcleos · 12 Threads · 65W · AM4",
                    "Melhor custo-benefício para ressuscitar placas B450/B550.",
                    "Processador AMD Ryzen 5 5600 AM4",
                    "R$ 720 – R$ 900",
                ));
                items.push(item(
                    "manual-cpu-ideal",
                    ComponentCategory::Cpu,
                    CompatibleTier::Ideal,
                    "AMD Ryzen 7 5700X3D",
                    "8 Núcleos · 16 Threads · 96MB 3D V-Cache · AM4",
                    "Rei custo-benefício em jogos para todo o ecossistema AM4.",
                    "Processador AMD Ryzen 7 5700X3D AM4",
                    "R$ 1.300 – R$ 1.650",
                ));
                items.push(item(
                    "manual-cpu-top",
                    ComponentCategory::Cpu,
                    CompatibleTier::TopoDeLinha,
                    "AMD Ryzen 9 5950X",
                    "16 Núcleos · 32 Threads · Estação de trabalho AM4",
                    "Máximo de núcleos suportado no socket AM4 (verifique VRM e refrigeração).",
                    "Processador AMD Ryzen 9 5950X AM4",
                    "R$ 2.200 – R$ 2.800",
                ));
            }
            "LGA 1700" => {
                items.push(item(
                    "manual-cpu-std",
                    ComponentCategory::Cpu,
                    CompatibleTier::Padrao,
                    "Intel Core i5-12400F / 13400F",
                    "6–10 Núcleos · LGA 1700 · 65W",
                    "Compatível direto com toda a linha 600/700.",
                    "Processador Intel Core i5 13400F LGA 1700",
                    "R$ 880 – R$ 1.200",
                ));
                items.push(item(
                    "manual-cpu-ideal",
                    ComponentCategory::Cpu,
                    CompatibleTier::Ideal,
                    "Intel Core i5-14600KF",
                    "14 Núcleos · 20 Threads · Até 5.3 GHz · LGA 1700",
                    "Sweet spot da plataforma LGA 1700 para jogos e produtividade.",
                    "Processador Intel Core i5 14600KF LGA 1700",
                    "R$ 1.500 – R$ 1.850",
                ));
                items.push(item(
                    "manual-cpu-top",
                    ComponentCategory::Cpu,
                    CompatibleTier::TopoDeLinha,
                    "Intel Core i7-14700K / i9-14900K",
                    "20–24 Núcleos · Topo absoluto LGA 1700",
                    "Máximo suportado pela plataforma (exige Water Cooler 240/360mm e BIOS atualizada).",
                    "Processador Intel Core i7 14700K LGA 1700",
                    "R$ 2.400 – R$ 3.600",
                ));
            }
            _ => {
                items.push(item(
                    "manual-cpu-ideal",
                    ComponentCategory::Cpu,
                    CompatibleTier::Ideal,
                    &format!("Processadores compatíveis com {}", mb.socket),
                    "Consulte a tabela de CPUs suportados na página oficial da placa-mãe",
                    "Confirme a versão mínima da BIOS antes da troca.",
                    &format!("Processador {}", mb.socket),
                    "Varia por modelo",
                ));
            }
        }
    }

    items.push(item(
        "manual-ssd-std",
        ComponentCategory::Storage,
        CompatibleTier::Padrao,
        "SSD Kingston NV3 1TB NVMe M.2 2280",
        "PCIe 4.0 x4 · Até 6.000 MB/s leitura",
        "Compatível com qualquer slot M.2 2280 (PCIe 3.0 ou 4.0).",
        "SSD 1TB Kingston NV3 NVMe M.2",
        "R$ 370 – R$ 470",
    ));
    items.push(item(
        "manual-ssd-ideal",
        ComponentCategory::Storage,
        CompatibleTier::Ideal,
        "SSD Kingston KC3000 / WD Black SN850X 2TB NVMe",
        "PCIe 4.0 x4 · Até 7.300 MB/s · Com DRAM Cache",
        "Altíssima durabilidade e velocidade constante para sistema + jogos.",
        "SSD 2TB NVMe PCIe 4.0 WD Black SN850X",
        "R$ 950 – R$ 1.350",
    ));
    items.push(item(
        "manual-ssd-top",
        ComponentCategory::Storage,
        CompatibleTier::TopoDeLinha,
        "SSD Samsung 990 PRO 2TB / 4TB NVMe M.2",
        "PCIe 4.0 x4 · Topo de linha em IOPS e confiabilidade",
        "Um dos SSDs NVMe mais rápidos e confiáveis do mercado.",
        "SSD 2TB Samsung 990 PRO NVMe M.2",
        "R$ 1.250 – R$ 1.750",
    ));

    if !is_notebook {
        items.push(item(
            "manual-gpu-std",
            ComponentCategory::Gpu,
            CompatibleTier::Padrao,
            "RTX 4060 8GB / RX 7600 8GB",
            "PCIe 4.0 x16 · Full HD Alto/Ultra · Fonte 550W",
            "Encaixe direto PCIe x16 com excelente eficiência energética.",
            "Placa de Video RTX 4060 8GB",
            "R$ 1.750 – R$ 2.150",
        ));
        items.push(item(
            "manual-gpu-ideal",
            ComponentCategory::Gpu,
            CompatibleTier::Ideal,
            "RTX 4070 Super 12GB / RX 7800 XT 16GB",
            "PCIe 4.0 x16 · Quad HD 1440p Ultra · Fonte 650W–750W",
            "Excelente par para plataformas AM5 / LGA 1700 em 1440p.",
            "Placa de Video RTX 4070 Super 12GB",
            "R$ 3.700 – R$ 4.500",
        ));
        items.push(item(
            "manual-gpu-top",
            ComponentCategory::Gpu,
            CompatibleTier::TopoDeLinha,
            "RTX 4080 Super 16GB / RTX 5080 16GB",
            "PCIe 4.0/5.0 x16 · 4K Ultra & IA · Fonte 850W Gold",
            "Desempenho extremo suportado pelo barramento PCIe x16 da placa.",
            "Placa de Video RTX 4080 Super 16GB",
            "R$ 6.800 – R$ 8.900",
        ));
    }

    let mut notes = vec![
        format!(
            "Chipset identificado: {} (Socket {}).",
            chipset, mb.socket
        ),
        format!(
            "Capacidade máxima reportada pela BIOS/SMBIOS: {} GB em {} slot(s).",
            mb.max_ram_gb, mb.total_ram_slots
        ),
        "Dica de estabilidade: usar 2 pentes idênticos (A2 + B2) atinge frequências XMP/EXPO mais altas do que preencher 4 pentes.".to_string(),
    ];
    if is_ddr5 {
        notes.push("Em plataformas DDR5, evite misturar marcas/chips diferentes para não derrubar o clock para 3600–4800 MHz.".to_string());
    }

    ManualSpecSummary {
        chipset_detected: chipset,
        socket: mb.socket.clone(),
        supported_cpu_generations: cpu_gens,
        ram_generation: mb.memory_generation.clone(),
        ram_form_factor: mb.memory_form_factor.clone(),
        ram_max_gb: mb.max_ram_gb,
        ram_slots: mb.total_ram_slots,
        ram_supported_speeds_mhz: ram_speeds,
        ram_sweet_spot,
        pcie_gpu_spec: pcie_gpu,
        m2_storage_spec: m2_spec,
        manual_search_url,
        qvl_search_url,
        bios_search_url,
        notes,
        compatible_items: items,
    }
}

pub fn parse_manual_text(file_name: &str, text: &str) -> ParsedManualExcerpt {
    let mut freqs = Vec::new();
    let mut ram_lines = Vec::new();
    let mut cpu_lines = Vec::new();
    let mut storage_lines = Vec::new();
    let mut detected_max_ram: Option<String> = None;

    let known_speeds = [
        "3200", "3600", "4000", "4400", "4800", "5200", "5600", "6000", "6200", "6400", "6800",
        "7200", "7600", "8000",
    ];
    let upper_all = text.to_uppercase();
    for sp in known_speeds {
        if upper_all.contains(&format!("{}MHZ", sp))
            || upper_all.contains(&format!("{} MHZ", sp))
            || upper_all.contains(&format!("{}MT/S", sp))
            || upper_all.contains(&format!("{} MT/S", sp))
        {
            freqs.push(format!("{} MHz", sp));
        }
    }

    for cap in ["256GB", "192GB", "128GB", "96GB", "64GB", "32GB"] {
        if upper_all.contains(cap) || upper_all.contains(&cap.replace("GB", " GB")) {
            detected_max_ram = Some(cap.replace("GB", " GB"));
            break;
        }
    }

    for raw_line in text.lines() {
        let line = raw_line.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.len() < 12 || line.len() > 220 {
            continue;
        }
        let u = line.to_uppercase();
        if (u.contains("DDR5") || u.contains("DDR4") || u.contains("DIMM") || u.contains("EXPO") || u.contains("XMP") || u.contains("DUAL CHANNEL"))
            && ram_lines.len() < 10
            && !ram_lines.contains(&line)
        {
            ram_lines.push(line.clone());
        } else if (u.contains("RYZEN") || u.contains("INTEL CORE") || u.contains("AM5") || u.contains("AM4") || u.contains("LGA1700") || u.contains("LGA 1700") || u.contains("PROCESSOR"))
            && cpu_lines.len() < 8
            && !cpu_lines.contains(&line)
        {
            cpu_lines.push(line.clone());
        } else if (u.contains("M.2") || u.contains("NVME") || u.contains("PCIE 4.0") || u.contains("PCIE 5.0") || u.contains("SATA"))
            && storage_lines.len() < 8
            && !storage_lines.contains(&line)
        {
            storage_lines.push(line.clone());
        }
    }

    ParsedManualExcerpt {
        file_name: file_name.to_string(),
        detected_frequencies: freqs,
        detected_max_ram,
        ram_lines,
        cpu_lines,
        storage_lines,
        total_chars: text.len(),
    }
}
