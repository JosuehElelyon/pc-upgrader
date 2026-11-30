<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import HardwareArt from './HardwareArt.vue'
import { openExternalUrl, parseManualPdf, searchMarket } from '../services/tauriBridge'
import type {
  CompatibleItem,
  CompatibleTier,
  ComponentCategory,
  HardwareProfile,
  MarketListing,
  ParsedManualExcerpt
} from '../types/hardware'

const props = defineProps<{
  profile: HardwareProfile
}>()

const selectedCategory = ref<ComponentCategory>('ram')
const fileInput = ref<HTMLInputElement | null>(null)
const parsingPdf = ref(false)
const pdfError = ref('')
const parsedManual = ref<ParsedManualExcerpt | null>(null)

const loadingIds = reactive<Record<string, boolean>>({})
const errorIds = reactive<Record<string, string>>({})
const listingsById = reactive<Record<string, MarketListing[]>>({})

const categories: Array<{ key: ComponentCategory; label: string }> = [
  { key: 'ram', label: 'Memória RAM' },
  { key: 'cpu', label: 'Processadores (CPU)' },
  { key: 'storage', label: 'Armazenamento (M.2 / SSD)' },
  { key: 'gpu', label: 'Placas de Vídeo (GPU)' }
]

const filteredItems = computed(() =>
  props.profile.manual_spec.compatible_items.filter((i) => i.category === selectedCategory.value)
)

const tierLabel = (t: CompatibleTier) => {
  switch (t) {
    case 'padrao':
      return 'Padrão / Econômico'
    case 'ideal':
      return 'Ideal · Sweet Spot'
    default:
      return 'Mais Top da Placa'
  }
}

const tierClass = (t: CompatibleTier) => {
  switch (t) {
    case 'padrao':
      return 'badge-trocavel'
    case 'ideal':
      return 'badge-expansivel'
    default:
      return 'badge-otimo'
  }
}

const formatBrl = (val: number) =>
  val.toLocaleString('pt-BR', { style: 'currency', currency: 'BRL' })

async function openUrl(url: string) {
  await openExternalUrl(url)
}

function triggerPdfPicker() {
  fileInput.value?.click()
}

async function handlePdfSelected(ev: Event) {
  const input = ev.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return
  parsingPdf.value = true
  pdfError.value = ''
  try {
    const buffer = await file.arrayBuffer()
    const bytes = Array.from(new Uint8Array(buffer))
    parsedManual.value = await parseManualPdf(file.name, bytes)
  } catch (err) {
    pdfError.value = String(err)
  } finally {
    parsingPdf.value = false
    input.value = ''
  }
}

async function fetchLiveOffers(item: CompatibleItem) {
  loadingIds[item.id] = true
  errorIds[item.id] = ''
  try {
    const res = await searchMarket(item.search_query)
    listingsById[item.id] = res
    if (!res.length) {
      errorIds[item.id] = 'Nenhuma oferta retornada agora. Use os botões das lojas abaixo.'
    }
  } catch (err) {
    errorIds[item.id] = String(err)
  } finally {
    loadingIds[item.id] = false
  }
}
</script>

<template>
  <section class="manual-shell">
    <article class="card board-hero">
      <div class="board-head">
        <div class="board-identity">
          <HardwareArt kind="motherboard" size="md" />
          <div>
            <span class="eyebrow">
              CHIPSET {{ profile.manual_spec.chipset_detected }} · SOCKET {{ profile.manual_spec.socket }}
            </span>
            <h2>{{ profile.motherboard.manufacturer }} {{ profile.motherboard.model }}</h2>
            <p class="sub">
              Especificações oficiais, memórias aceitas (QVL) e os melhores componentes compatíveis com esta placa.
            </p>
          </div>
        </div>

        <div class="manual-actions">
          <button class="btn btn-accent" @click="triggerPdfPicker" :disabled="parsingPdf">
            {{ parsingPdf ? 'Lendo Manual PDF...' : 'Importar Manual PDF' }}
          </button>
          <button class="btn" @click="openUrl(profile.manual_spec.manual_search_url)">
            Baixar Manual Oficial ↗
          </button>
          <button class="btn" @click="openUrl(profile.manual_spec.qvl_search_url)">
            Lista QVL de RAM ↗
          </button>
          <button class="btn btn-ghost" @click="openUrl(profile.manual_spec.bios_search_url)">
            BIOS Oficial ↗
          </button>
          <input
            ref="fileInput"
            type="file"
            accept=".pdf,application/pdf"
            class="hidden-input"
            @change="handlePdfSelected"
          />
        </div>
      </div>

      <p v-if="pdfError" class="pdf-error">{{ pdfError }}</p>

      <div v-if="parsedManual" class="pdf-result">
        <div class="pdf-result-head">
          <div>
            <span class="badge badge-expansivel">MANUAL PDF LIDO COM SUCESSO</span>
            <h3>{{ parsedManual.file_name }}</h3>
          </div>
          <button class="btn btn-ghost" @click="parsedManual = null">Fechar ✕</button>
        </div>

        <div class="pdf-chips">
          <span v-if="parsedManual.detected_max_ram" class="chip-highlight">
            Máx. RAM no Manual: {{ parsedManual.detected_max_ram }}
          </span>
          <span v-for="f in parsedManual.detected_frequencies" :key="f" class="chip-freq">
            {{ f }}
          </span>
        </div>

        <div class="pdf-columns">
          <div v-if="parsedManual.ram_lines.length" class="pdf-col">
            <h4>Trechos de Memória RAM</h4>
            <ul>
              <li v-for="(l, i) in parsedManual.ram_lines" :key="i">{{ l }}</li>
            </ul>
          </div>
          <div v-if="parsedManual.cpu_lines.length" class="pdf-col">
            <h4>Trechos de Processadores</h4>
            <ul>
              <li v-for="(l, i) in parsedManual.cpu_lines" :key="i">{{ l }}</li>
            </ul>
          </div>
          <div v-if="parsedManual.storage_lines.length" class="pdf-col">
            <h4>Trechos de M.2 / Armazenamento</h4>
            <ul>
              <li v-for="(l, i) in parsedManual.storage_lines" :key="i">{{ l }}</li>
            </ul>
          </div>
        </div>
      </div>

      <div class="spec-grid">
        <div class="spec-box">
          <span class="spec-label">MEMÓRIA RAM SUPORTADA</span>
          <strong>
            {{ profile.manual_spec.ram_generation }} {{ profile.manual_spec.ram_form_factor }} · Até {{ profile.manual_spec.ram_max_gb }} GB ({{ profile.manual_spec.ram_slots }} slots)
          </strong>
          <div class="speed-pills">
            <span v-for="sp in profile.manual_spec.ram_supported_speeds_mhz" :key="sp" class="speed-pill">
              {{ sp }}
            </span>
          </div>
          <p class="sweet-spot">Sweet Spot recomendado: <strong>{{ profile.manual_spec.ram_sweet_spot }}</strong></p>
        </div>

        <div class="spec-box">
          <span class="spec-label">PROCESSADORES ACEITOS</span>
          <strong>{{ profile.manual_spec.supported_cpu_generations }}</strong>
          <span class="spec-label mt">ARMAZENAMENTO M.2 / SATA</span>
          <strong>{{ profile.manual_spec.m2_storage_spec }}</strong>
          <span class="spec-label mt">BARRAMENTO GPU</span>
          <strong>{{ profile.manual_spec.pcie_gpu_spec }}</strong>
        </div>
      </div>

      <ul class="notes-list">
        <li v-for="(n, idx) in profile.manual_spec.notes" :key="idx">{{ n }}</li>
      </ul>
    </article>

    <div class="cat-bar">
      <button
        v-for="cat in categories"
        :key="cat.key"
        class="cat-pill"
        :class="{ active: selectedCategory === cat.key }"
        @click="selectedCategory = cat.key"
      >
        {{ cat.label }}
      </button>
    </div>

    <div v-if="!filteredItems.length" class="card empty-cat">
      Esta categoria é soldada/integrada neste modelo de equipamento (Notebook).
    </div>

    <div class="compat-grid">
      <article v-for="item in filteredItems" :key="item.id" class="card compat-card">
        <div class="compat-head">
          <div class="compat-lead">
            <HardwareArt :kind="item.category" size="sm" />
            <div>
              <span class="badge" :class="tierClass(item.tier)">{{ tierLabel(item.tier) }}</span>
              <h3>{{ item.name }}</h3>
              <p class="specs-line">{{ item.specs }}</p>
            </div>
          </div>
          <div class="price-col">
            <span class="mini-label">Faixa estimada</span>
            <strong>{{ item.estimated_price_brl }}</strong>
          </div>
        </div>

        <p class="why-text">{{ item.why_compatible }}</p>

        <div class="item-actions">
          <button
            class="btn btn-accent"
            :disabled="loadingIds[item.id]"
            @click="fetchLiveOffers(item)"
          >
            {{ loadingIds[item.id] ? 'Buscando ofertas...' : 'Buscar Preços ao Vivo' }}
          </button>

          <div class="store-buttons">
            <button
              v-for="link in item.store_links"
              :key="link.store_name"
              class="store-btn"
              @click="openUrl(link.url)"
            >
              {{ link.store_name }} ↗
            </button>
          </div>
        </div>

        <p v-if="errorIds[item.id]" class="live-error">{{ errorIds[item.id] }}</p>

        <div v-if="listingsById[item.id]?.length" class="live-grid">
          <div
            v-for="(offer, idx) in listingsById[item.id]"
            :key="idx"
            class="offer-card"
            @click="openUrl(offer.permalink)"
          >
            <img v-if="offer.thumbnail" :src="offer.thumbnail" :alt="offer.title" class="offer-thumb" />
            <div class="offer-body">
              <div class="offer-title">{{ offer.title }}</div>
              <div class="offer-price">{{ formatBrl(offer.price_brl) }}</div>
              <div class="offer-meta">
                <span>{{ offer.store }}</span>
                <span v-if="offer.free_shipping" class="free-ship">Frete Grátis</span>
              </div>
            </div>
          </div>
        </div>
      </article>
    </div>
  </section>
</template>

<style scoped>
.manual-shell {
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.board-hero {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.board-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 16px;
  flex-wrap: wrap;
}

.board-identity {
  display: flex;
  align-items: center;
  gap: 16px;
}

.eyebrow {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.9px;
  color: var(--accent);
}

.board-identity h2 {
  margin: 2px 0 4px;
  font-size: 20px;
}

.sub {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
}

.manual-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.hidden-input {
  display: none;
}

.pdf-error {
  margin: 0;
  color: var(--rose);
  font-size: 13px;
}

.pdf-result {
  padding: 16px;
  border-radius: 14px;
  background: rgba(52, 211, 153, 0.06);
  border: 1px solid rgba(52, 211, 153, 0.3);
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.pdf-result-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
}

.pdf-result-head h3 {
  margin: 6px 0 0;
  font-size: 16px;
}

.pdf-chips {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.chip-highlight {
  padding: 4px 12px;
  border-radius: 999px;
  background: var(--emerald-soft);
  color: var(--emerald);
  font-size: 12px;
  font-weight: 700;
}

.chip-freq {
  padding: 4px 10px;
  border-radius: 999px;
  background: var(--accent-soft);
  color: var(--accent);
  font-size: 12px;
  font-weight: 600;
}

.pdf-columns {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
  gap: 14px;
}

.pdf-col h4 {
  margin: 0 0 6px;
  font-size: 12px;
  text-transform: uppercase;
  color: var(--accent);
}

.pdf-col ul {
  margin: 0;
  padding-left: 16px;
  font-size: 12px;
  color: var(--text-secondary);
}

.pdf-col li {
  margin-bottom: 4px;
}

.spec-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px;
}

@media (max-width: 820px) {
  .spec-grid {
    grid-template-columns: 1fr;
  }
}

.spec-box {
  padding: 16px;
  border-radius: 14px;
  background: rgba(255, 255, 255, 0.025);
  border: 1px solid var(--border-subtle);
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 13px;
}

.spec-label {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.7px;
  color: var(--text-muted);
}

.spec-label.mt {
  margin-top: 8px;
}

.speed-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 4px;
}

.speed-pill {
  padding: 3px 10px;
  border-radius: 999px;
  background: var(--accent-soft);
  color: var(--accent);
  font-size: 11px;
  font-weight: 600;
}

.sweet-spot {
  margin: 6px 0 0;
  font-size: 12px;
  color: var(--emerald);
}

.notes-list {
  margin: 0;
  padding-left: 18px;
  font-size: 13px;
  color: var(--text-secondary);
}

.notes-list li {
  margin-bottom: 4px;
}

.cat-bar {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.cat-pill {
  padding: 8px 16px;
  border-radius: 999px;
  border: 1px solid var(--border-subtle);
  background: var(--surface-glass);
  color: var(--text-secondary);
  font-size: 13px;
  font-weight: 600;
}

.cat-pill.active {
  background: #f8fafc;
  color: #0b0e14;
  border-color: #f8fafc;
}

.compat-grid {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.compat-card {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.compat-head {
  display: flex;
  justify-content: space-between;
  gap: 14px;
  flex-wrap: wrap;
}

.compat-lead {
  display: flex;
  align-items: flex-start;
  gap: 14px;
}

.compat-lead h3 {
  margin: 6px 0 2px;
  font-size: 17px;
}

.specs-line {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
}

.price-col {
  text-align: right;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.mini-label {
  font-size: 11px;
  color: var(--text-muted);
  text-transform: uppercase;
}

.price-col strong {
  font-size: 17px;
  color: var(--emerald);
}

.why-text {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
}

.item-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}

.store-buttons {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.store-btn {
  padding: 6px 13px;
  border-radius: 999px;
  border: 1px solid var(--border-subtle);
  background: rgba(255, 255, 255, 0.03);
  color: var(--text-primary);
  font-size: 12px;
  font-weight: 600;
}

.store-btn:hover {
  border-color: var(--accent);
  color: var(--accent);
}

.live-error {
  margin: 0;
  font-size: 13px;
  color: var(--amber);
}

.live-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 12px;
}

.offer-card {
  display: flex;
  gap: 10px;
  padding: 12px;
  border-radius: 14px;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid var(--border-subtle);
  cursor: pointer;
}

.offer-card:hover {
  border-color: var(--emerald);
}

.offer-thumb {
  width: 56px;
  height: 56px;
  object-fit: contain;
  border-radius: 8px;
  background: #fff;
  flex-shrink: 0;
}

.offer-body {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.offer-title {
  font-size: 12px;
  font-weight: 600;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.offer-price {
  font-size: 15px;
  font-weight: 800;
  color: var(--emerald);
}

.offer-meta {
  display: flex;
  gap: 8px;
  font-size: 11px;
  color: var(--text-secondary);
}

.free-ship {
  color: var(--accent);
  font-weight: 700;
}

.empty-cat {
  text-align: center;
  color: var(--text-secondary);
}
</style>
