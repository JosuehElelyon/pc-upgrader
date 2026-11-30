import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type {
  AiConfigStatus,
  HardwareProfile,
  MarketListing,
  ParsedManualExcerpt,
  ScanProgressEvent,
  UpdateInfo,
  UpdateProgressEvent
} from '../types/hardware'

const isTauriEnv = (): boolean =>
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

const MOCK_PROFILE: HardwareProfile = {
  hostname: 'DESKTOP-PREVIEW',
  os_name: 'Windows 11 Pro (Modo Demonstração Web)',
  form_factor: 'desktop',
  overall_score: 52,
  motherboard: {
    manufacturer: 'ASUS',
    model: 'PRIME B450M-GAMING/BR',
    bios_version: '3802',
    socket: 'AM4',
    memory_generation: 'DDR4',
    memory_form_factor: 'DIMM',
    total_ram_slots: 4,
    used_ram_slots: 1,
    free_ram_slots: 3,
    max_ram_gb: 128,
    supports_nvme_likely: true,
    status: 'trocavel'
  },
  cpu: {
    name: 'AMD Ryzen 5 3600 6-Core Processor',
    manufacturer: 'AuthenticAMD',
    cores: 6,
    threads: 12,
    max_clock_mhz: 4200,
    socket: 'AM4',
    tier_score: 58,
    status: 'trocavel',
    status_note: 'Troca direta possível mantendo sua placa-mãe socket AM4.'
  },
  ram: {
    total_gb: 8,
    generation: 'DDR4',
    form_factor: 'DIMM',
    active_speed_mhz: 3200,
    channel_mode: 'Single Channel',
    total_slots: 4,
    used_slots: 1,
    free_slots: 3,
    recommended_next_slot: 'Slot B2 (4º slot a partir do processador)',
    sticks: [
      {
        slot: 'BANK 1 · DIMM_A2',
        bank_label: 'BANK 1',
        device_locator: 'DIMM_A2',
        manufacturer: 'Kingston',
        commercial_name: 'Kingston Fury Beast 8GB DDR4 3200MHz CL16 (DIMM)',
        part_number: 'KF432C16BB/8',
        capacity_gb: 8,
        speed_mhz: 3200,
        rated_speed_mhz: 3200,
        cas_latency: 16,
        generation: 'DDR4',
        form_factor: 'DIMM'
      }
    ],
    status: 'expansivel',
    status_note: '3 slot(s) livre(s) — você pode adicionar mais um pente DDR4 3200 MHz.'
  },
  gpus: [
    {
      name: 'NVIDIA GeForce GTX 1650',
      manufacturer: 'NVIDIA',
      vram_gb: 4,
      driver_version: '560.94',
      is_integrated: false,
      tier_score: 44,
      status: 'trocavel',
      status_note: 'GPU dedicada em slot PCIe x16 — pode ser substituída por um modelo superior.'
    }
  ],
  storage: {
    total_gb: 1000,
    has_nvme: false,
    has_ssd: false,
    has_hdd: true,
    drives: [
      {
        model: 'Seagate Barracuda ST1000DM010',
        kind: 'HD Mecânico (HDD)',
        capacity_gb: 1000,
        is_hdd: true,
        is_nvme: false,
        read_mb_s: 150,
        write_mb_s: 130,
        pcie_gen: 'SATA HDD',
        tier_label: 'Disco Mecânico (Lento)',
        strengths: ['Bom custo por GB para arquivos frios.'],
        weaknesses: ['Leitura (~150 MB/s) e escrita (~130 MB/s) muito abaixo de um SSD NVMe.'],
        reference_read_mb_s: 7300,
        reference_write_mb_s: 6600,
        reference_label: 'NVMe PCIe 4.0 Topo (SN850X / 990 PRO)'
      }
    ],
    status: 'trocavel',
    status_note: 'Sistema operando apenas em HD mecânico — instalar um SSD traz o maior ganho imediato.'
  },
  bottlenecks: [
    'Memória RAM em Single Channel (8GB) com 3 slots livres.',
    'Sem SSD detectado — o HD mecânico limita o tempo de boot.',
    'Placa de vídeo (GTX 1650) é o principal gargalo em jogos modernos.'
  ],
  strengths: [
    'Placa-mãe AM4 com 3 slots de RAM livres e suporte a upgrade de processador.'
  ],
  recommendations: [
    {
      id: 'ram-add-matching',
      category: 'ram',
      action_kind: 'add_module',
      priority: 'alta',
      title: 'Adicionar +1 pente de 8GB (Ativar Dual Channel)',
      subtitle: 'Expansão sem precisar descartar sua memória atual',
      current_summary: '1x 8GB DDR4 3200MHz (Single Channel — 3 slots livres)',
      target_model: 'Memória RAM 8GB DDR4 3200MHz DIMM',
      search_query: 'Memoria RAM 8GB DDR4 3200MHz DIMM',
      compatibility_notes: [
        'Você tem 3 slots livres na placa-mãe.',
        'Mantém o padrão exato atual: DDR4 DIMM a 3200 MHz.',
        'Part Number atual: KF432C16BB/8.'
      ],
      estimated_gain: '+15% a +30% em jogos e multitarefa',
      estimated_price_brl: 'R$ 130 – R$ 230',
      store_links: [
        { store_name: 'Mercado Livre', url: 'https://lista.mercadolivre.com.br/memoria-ram-8gb-ddr4-3200mhz' },
        { store_name: 'KaBuM!', url: 'https://www.kabum.com.br/busca/Memoria%20RAM%208GB%20DDR4%203200MHz' },
        { store_name: 'Pichau', url: 'https://www.pichau.com.br/search?q=Memoria%20RAM%208GB%20DDR4%203200MHz' },
        { store_name: 'Terabyte', url: 'https://www.terabyteshop.com.br/busca?str=Memoria%20RAM%208GB%20DDR4%203200MHz' }
      ],
      install_guide: {
        title: 'Como adicionar mais um pente de RAM (Desktop)',
        difficulty: 'Fácil',
        estimated_time: '10 a 15 minutos',
        tools_needed: ['Chave Philips'],
        safety_warnings: [
          'Desligue o PC e retire o cabo da tomada antes de abrir o gabinete.',
          'Alinhe o chanfro central antes de pressionar.'
        ],
        steps: [
          { number: 1, title: 'Abra a tampa lateral', detail: 'Remova os parafusos traseiros da tampa esquerda.' },
          { number: 2, title: 'Use o slot pareado (B2)', detail: 'Encaixe no 4º slot para ativar Dual Channel com A2.' },
          { number: 3, title: 'Pressione até ouvir o clique', detail: 'As travas laterais fecham automaticamente.' }
        ]
      }
    },
    {
      id: 'gpu-upgrade-mid',
      category: 'gpu',
      action_kind: 'replace_upgrade',
      priority: 'alta',
      title: 'Trocar GPU por RTX 4060 8GB (Salto em Full HD)',
      subtitle: 'Salto massivo em jogos 1080p, DLSS e renderização',
      current_summary: 'NVIDIA GeForce GTX 1650 (4 GB VRAM)',
      target_model: 'Placa de Vídeo RTX 4060 8GB',
      search_query: 'Placa de Video RTX 4060 8GB',
      compatibility_notes: [
        'Usa slot PCIe x16 padrão da placa-mãe.',
        'Requer fonte real de 500W–550W 80 Plus.'
      ],
      estimated_gain: '+180% em jogos Full HD',
      estimated_price_brl: 'R$ 1.750 – R$ 1.980',
      store_links: [
        { store_name: 'Mercado Livre', url: 'https://lista.mercadolivre.com.br/placa-de-video-rtx-4060-8gb' },
        { store_name: 'KaBuM!', url: 'https://www.kabum.com.br/busca/Placa%20de%20Video%20RTX%204060%208GB' }
      ],
      install_guide: {
        title: 'Como instalar ou trocar a Placa de Vídeo (GPU)',
        difficulty: 'Moderada',
        estimated_time: '25 minutos',
        tools_needed: ['Chave Philips', 'DDU'],
        safety_warnings: ['Verifique a potência da fonte e o espaço do gabinete.'],
        steps: [
          { number: 1, title: 'Limpe os drivers com DDU', detail: 'Remova o driver antigo em Modo de Segurança.' },
          { number: 2, title: 'Substitua a GPU no slot PCIe x16', detail: 'Destrave o slot, remova a antiga e encaixe a nova.' }
        ]
      }
    }
  ],
  manual_spec: {
    chipset_detected: 'B450',
    socket: 'AM4',
    supported_cpu_generations: 'AMD Ryzen Série 3000, 4000G e 5000 (BIOS atualizada)',
    ram_generation: 'DDR4',
    ram_form_factor: 'DIMM',
    ram_max_gb: 128,
    ram_slots: 4,
    ram_supported_speeds_mhz: ['2666 MHz (JEDEC)', '3200 MHz (XMP/DOCP — Ideal)', '3600 MHz (OC)'],
    ram_sweet_spot: '2x16GB (32GB) DDR4 3200MHz CL16 DIMM',
    pcie_gpu_spec: 'PCIe 3.0 / 4.0 x16',
    m2_storage_spec: 'Slot M.2 NVMe PCIe 3.0 x4 (2280) + SATA III',
    manual_search_url: 'https://www.google.com/search?q=ASUS+PRIME+B450M+manual+pdf',
    qvl_search_url: 'https://www.google.com/search?q=ASUS+PRIME+B450M+QVL+memory',
    bios_search_url: 'https://www.google.com/search?q=ASUS+PRIME+B450M+BIOS+download',
    notes: ['Chipset B450 identificado (Socket AM4).'],
    compatible_items: [
      {
        id: 'mock-ram-ideal',
        category: 'ram',
        tier: 'ideal',
        name: 'Kit 32GB (2x16GB) DDR4 3200MHz CL16 DIMM',
        specs: '32GB Dual Channel · 3200MHz · XMP',
        why_compatible: 'Melhor equilíbrio de estabilidade e preço para B450.',
        search_query: 'Memoria RAM 32GB 2x16GB DDR4 3200MHz',
        estimated_price_brl: 'R$ 390 – R$ 560',
        store_links: [{ store_name: 'KaBuM!', url: 'https://www.kabum.com.br/busca/Memoria%20RAM%2032GB%20DDR4' }]
      }
    ]
  }
}

export async function listenScanProgress(
  callback: (ev: ScanProgressEvent) => void
): Promise<UnlistenFn> {
  if (!isTauriEnv()) {
    return () => {}
  }
  return listen<ScanProgressEvent>('scan-progress', (event) => {
    callback(event.payload)
  })
}

export async function scanHardware(
  onMockProgress?: (ev: ScanProgressEvent) => void
): Promise<HardwareProfile> {
  if (isTauriEnv()) {
    return invoke<HardwareProfile>('scan_hardware')
  }
  const stages: ScanProgressEvent[] = [
    { stage: 'motherboard', label: 'Mapeando Placa-Mãe & BIOS', percent: 18, detail: 'Consultando chipset e slots...' },
    { stage: 'cpu', label: 'Identificando Processador', percent: 38, detail: 'Lendo núcleos, threads e socket...' },
    { stage: 'ram', label: 'Escaneando Slots de RAM', percent: 60, detail: 'Detectando pentes DDR e slots livres...' },
    { stage: 'gpu', label: 'Inspecionando Placa de Vídeo', percent: 78, detail: 'Lendo GPU e VRAM...' },
    { stage: 'storage', label: 'Analisando SSDs e HDs', percent: 92, detail: 'Verificando NVMe e SATA...' },
    { stage: 'done', label: 'Varredura Concluída', percent: 100, detail: 'Hardware mapeado com sucesso.' }
  ]
  for (const s of stages) {
    onMockProgress?.(s)
    await new Promise((r) => setTimeout(r, 220))
  }
  return MOCK_PROFILE
}

export async function searchMarket(query: string): Promise<MarketListing[]> {
  if (isTauriEnv()) {
    return invoke<MarketListing[]>('search_market', { query })
  }
  return [
    {
      title: `${query} — Oferta Demonstração`,
      price_brl: 189.9,
      permalink: `https://lista.mercadolivre.com.br/${encodeURIComponent(query)}`,
      thumbnail: '',
      store: 'Mercado Livre',
      condition: 'Novo',
      free_shipping: true
    }
  ]
}

export async function openExternalUrl(url: string): Promise<void> {
  if (isTauriEnv()) {
    await invoke('open_external_url', { url })
    return
  }
  window.open(url, '_blank', 'noopener,noreferrer')
}

export async function getAiConfig(): Promise<AiConfigStatus> {
  if (isTauriEnv()) {
    return invoke<AiConfigStatus>('get_ai_config')
  }
  return { provider: 'gemini', has_key: false }
}

export async function saveAiConfig(provider: string, apiKey: string): Promise<AiConfigStatus> {
  if (isTauriEnv()) {
    return invoke<AiConfigStatus>('save_ai_config', { provider, apiKey })
  }
  return { provider, has_key: apiKey.trim().length > 0 }
}

export async function askAiAdvisor(profile: HardwareProfile, question: string): Promise<string> {
  if (isTauriEnv()) {
    return invoke<string>('ask_ai_advisor', { profile, question })
  }
  return `Análise simulada para ${profile.hostname}: para a pergunta "${question}", recomendamos começar ativando Dual Channel na RAM e instalando um SSD NVMe.`
}

export async function parseManualPdf(fileName: string, bytes: number[]): Promise<ParsedManualExcerpt> {
  if (isTauriEnv()) {
    return invoke<ParsedManualExcerpt>('parse_manual_pdf', { fileName, bytes })
  }
  return {
    file_name: fileName,
    detected_frequencies: ['4800 MHz', '5600 MHz', '6000 MHz', '6400 MHz'],
    detected_max_ram: '128 GB',
    ram_lines: ['Dual Channel DDR5 up to 6400+ MHz (EXPO / XMP)'],
    cpu_lines: ['Supports AMD Ryzen 7000 / 8000 / 9000 Series'],
    storage_lines: ['2x M.2 NVMe PCIe 4.0 x4 Slots'],
    total_chars: bytes.length
  }
}

export async function listenUpdateProgress(
  callback: (ev: UpdateProgressEvent) => void
): Promise<UnlistenFn> {
  if (!isTauriEnv()) {
    return () => {}
  }
  return listen<UpdateProgressEvent>('update-progress', (event) => {
    callback(event.payload)
  })
}

export async function checkUpdate(): Promise<UpdateInfo> {
  if (isTauriEnv()) {
    return invoke<UpdateInfo>('check_update')
  }
  return {
    available: false,
    version: '1.1.0',
    current: '1.1.0-web',
    notes: '',
    download_url: ''
  }
}

export async function installUpdate(downloadUrl: string): Promise<void> {
  if (isTauriEnv()) {
    await invoke('install_update', { downloadUrl })
  }
}

export async function getAppVersion(): Promise<string> {
  if (isTauriEnv()) {
    return invoke<string>('get_app_version')
  }
  return '1.0.0-web'
}
