export type FormFactor = 'desktop' | 'notebook'
export type ComponentCategory = 'ram' | 'gpu' | 'cpu' | 'storage' | 'motherboard' | 'power'
export type UpgradeActionKind = 'add_module' | 'replace_upgrade' | 'add_drive' | 'info_only'
export type UpgradePriority = 'alta' | 'media' | 'baixa'
export type UpgradeabilityStatus = 'expansivel' | 'trocavel' | 'soldado' | 'otimo'

export interface MotherboardInfo {
  manufacturer: string
  model: string
  bios_version: string
  socket: string
  memory_generation: string
  memory_form_factor: string
  total_ram_slots: number
  used_ram_slots: number
  free_ram_slots: number
  max_ram_gb: number
  supports_nvme_likely: boolean
  status: UpgradeabilityStatus
}

export interface CpuInfo {
  name: string
  manufacturer: string
  cores: number
  threads: number
  max_clock_mhz: number
  socket: string
  tier_score: number
  status: UpgradeabilityStatus
  status_note: string
}

export interface RamStickInfo {
  slot: string
  manufacturer: string
  part_number: string
  capacity_gb: number
  speed_mhz: number
  generation: string
  form_factor: string
}

export interface RamSummary {
  total_gb: number
  generation: string
  form_factor: string
  active_speed_mhz: number
  channel_mode: string
  total_slots: number
  used_slots: number
  free_slots: number
  sticks: RamStickInfo[]
  status: UpgradeabilityStatus
  status_note: string
}

export interface GpuInfo {
  name: string
  manufacturer: string
  vram_gb: number
  driver_version: string
  is_integrated: boolean
  tier_score: number
  status: UpgradeabilityStatus
  status_note: string
}

export interface StorageDriveInfo {
  model: string
  kind: string
  capacity_gb: number
  is_hdd: boolean
  is_nvme: boolean
}

export interface StorageSummary {
  total_gb: number
  has_nvme: boolean
  has_ssd: boolean
  has_hdd: boolean
  drives: StorageDriveInfo[]
  status: UpgradeabilityStatus
  status_note: string
}

export interface StoreLink {
  store_name: string
  url: string
}

export interface InstallStep {
  number: number
  title: string
  detail: string
}

export interface InstallGuide {
  title: string
  difficulty: string
  estimated_time: string
  tools_needed: string[]
  safety_warnings: string[]
  steps: InstallStep[]
}

export interface UpgradeRecommendation {
  id: string
  category: ComponentCategory
  action_kind: UpgradeActionKind
  priority: UpgradePriority
  title: string
  subtitle: string
  current_summary: string
  target_model: string
  search_query: string
  exact_part_number?: string | null
  compatibility_notes: string[]
  estimated_gain: string
  estimated_price_brl: string
  store_links: StoreLink[]
  install_guide: InstallGuide
}

export interface HardwareProfile {
  hostname: string
  os_name: string
  form_factor: FormFactor
  overall_score: number
  motherboard: MotherboardInfo
  cpu: CpuInfo
  ram: RamSummary
  gpus: GpuInfo[]
  storage: StorageSummary
  bottlenecks: string[]
  strengths: string[]
  recommendations: UpgradeRecommendation[]
}

export interface ScanProgressEvent {
  stage: string
  label: string
  percent: number
  detail: string
}

export interface MarketListing {
  title: string
  price_brl: number
  permalink: string
  thumbnail: string
  store: string
  condition: string
  free_shipping: boolean
}

export interface AiConfigStatus {
  provider: string
  has_key: boolean
}
