#[derive(Debug, Clone)]
pub struct StoragePerfProfile {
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

pub fn evaluate_drive(model: &str, is_nvme: bool, is_hdd: bool, board_supports_nvme: bool) -> StoragePerfProfile {
    let m = model.to_uppercase();

    let (ref_read, ref_write, ref_label) = if board_supports_nvme {
        (7300u32, 6600u32, "NVMe PCIe 4.0 Topo (SN850X / 990 PRO)".to_string())
    } else {
        (550u32, 500u32, "SSD SATA III Padrão".to_string())
    };

    if is_hdd {
        return StoragePerfProfile {
            read_mb_s: 150,
            write_mb_s: 130,
            pcie_gen: "SATA HDD".to_string(),
            tier_label: "Disco Mecânico (Lento)".to_string(),
            strengths: vec!["Bom custo por GB para guardar arquivos frios (fotos, backups).".to_string()],
            weaknesses: vec![
                "Leitura (~150 MB/s) e escrita (~130 MB/s) até 45x mais lentas que um NVMe PCIe 4.0.".to_string(),
                "Alta latência mecânica causa travamentos ao abrir Windows e jogos.".to_string(),
            ],
            reference_read_mb_s: ref_read,
            reference_write_mb_s: ref_write,
            reference_label: ref_label,
        };
    }

    if !is_nvme {
        return StoragePerfProfile {
            read_mb_s: 540,
            write_mb_s: 490,
            pcie_gen: "SATA III 6Gb/s".to_string(),
            tier_label: "SSD SATA 2.5\"".to_string(),
            strengths: vec![
                "Boot rápido e silencioso comparado a HDs mecânicos.".to_string(),
                "Compatível com praticamente qualquer placa-mãe.".to_string(),
            ],
            weaknesses: vec![
                "Limitado pelo barramento SATA III (~550 MB/s leitura / ~500 MB/s escrita).".to_string(),
                "Até 13x mais lento em leitura sequencial que um SSD NVMe PCIe 4.0.".to_string(),
            ],
            reference_read_mb_s: ref_read,
            reference_write_mb_s: ref_write,
            reference_label: ref_label,
        };
    }

    if m.contains("990 PRO") || m.contains("SN850X") || m.contains("KC3000") || m.contains("FURY RENEGADE") || m.contains("T500") || m.contains("P44 PRO") {
        return StoragePerfProfile {
            read_mb_s: 7300,
            write_mb_s: 6600,
            pcie_gen: "PCIe 4.0 x4".to_string(),
            tier_label: "NVMe Topo de Linha (Com DRAM)".to_string(),
            strengths: vec![
                "Leitura e escrita no teto do PCIe 4.0 (~7.300 / 6.600 MB/s).".to_string(),
                "Possui DRAM Cache — escrita sustentada forte mesmo em arquivos gigantes.".to_string(),
            ],
            weaknesses: vec!["Sem gargalos relevantes; requer dissipador da placa-mãe sob carga intensa.".to_string()],
            reference_read_mb_s: ref_read,
            reference_write_mb_s: ref_write,
            reference_label: ref_label,
        };
    }

    if m.contains("NV3") || m.contains("SN770") || m.contains("P3 PLUS") || m.contains("MP44L") || m.contains("980 PRO") || m.contains("S70") {
        return StoragePerfProfile {
            read_mb_s: 5500,
            write_mb_s: 4500,
            pcie_gen: "PCIe 4.0 x4".to_string(),
            tier_label: "NVMe PCIe 4.0 Intermediário".to_string(),
            strengths: vec![
                "Ótima leitura (~5.500 MB/s) para jogos e carregamento de sistema.".to_string(),
                "Excelente equilíbrio entre preço e temperatura.".to_string(),
            ],
            weaknesses: vec![
                "Escrita sustentada (~4.500 MB/s) abaixo dos modelos com DRAM dedicada em cópias muito grandes.".to_string(),
            ],
            reference_read_mb_s: ref_read,
            reference_write_mb_s: ref_write,
            reference_label: ref_label,
        };
    }

    if m.contains("SN350") || m.contains("WD GREEN") || m.contains("NV2") || m.contains("A1000") || m.contains("P3 ") || m.contains("SN570") {
        return StoragePerfProfile {
            read_mb_s: 3200,
            write_mb_s: 2500,
            pcie_gen: "PCIe 3.0 x4".to_string(),
            tier_label: "NVMe de Entrada (DRAM-less)".to_string(),
            strengths: vec![
                "Muito mais rápido que SSD SATA (~6x na leitura) e baixo consumo.".to_string(),
                "Suficiente para uso diário e boot rápido do Windows.".to_string(),
            ],
            weaknesses: vec![
                "Limitado a PCIe 3.0 (~3.200 MB/s leitura / ~2.500 MB/s escrita) — menos da metade do PCIe 4.0.".to_string(),
                "Sem DRAM Cache (DRAM-less): a velocidade de escrita cai bastante ao mover arquivos grandes ou quando o disco passa de 75% cheio.".to_string(),
                "Durabilidade (TBW) menor que modelos intermediários/topo (ex.: SN850X / KC3000).".to_string(),
            ],
            reference_read_mb_s: ref_read,
            reference_write_mb_s: ref_write,
            reference_label: ref_label,
        };
    }

    StoragePerfProfile {
        read_mb_s: 3500,
        write_mb_s: 3000,
        pcie_gen: "PCIe 3.0/4.0 x4".to_string(),
        tier_label: "SSD NVMe M.2".to_string(),
        strengths: vec!["Armazenamento NVMe com baixa latência e boot rápido.".to_string()],
        weaknesses: vec![
            "Modelos PCIe 4.0 topo com DRAM alcançam até ~7.300 MB/s de leitura e ~6.600 MB/s de escrita.".to_string(),
        ],
        reference_read_mb_s: ref_read,
        reference_write_mb_s: ref_write,
        reference_label: ref_label,
    }
}
