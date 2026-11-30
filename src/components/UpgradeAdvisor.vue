<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import HardwareArt from './HardwareArt.vue'
import { openExternalUrl, searchMarket } from '../services/tauriBridge'
import type {
  ComponentCategory,
  InstallGuide,
  MarketListing,
  UpgradeRecommendation
} from '../types/hardware'

const props = defineProps<{
  recommendations: UpgradeRecommendation[]
  categoryFilter: ComponentCategory | null
}>()

const emit = defineEmits<{
  (e: 'clear-category'): void
  (e: 'open-guide', guide: InstallGuide): void
}>()

const actionFilter = ref<'all' | 'add' | 'replace'>('all')
const loadingIds = reactive<Record<string, boolean>>({})
const errorIds = reactive<Record<string, string>>({})
const listingsById = reactive<Record<string, MarketListing[]>>({})

const filtered = computed(() => {
  return props.recommendations.filter((rec) => {
    if (props.categoryFilter && rec.category !== props.categoryFilter) {
      return false
    }
    if (actionFilter.value === 'add') {
      return rec.action_kind === 'add_module' || rec.action_kind === 'add_drive'
    }
    if (actionFilter.value === 'replace') {
      return rec.action_kind === 'replace_upgrade'
    }
    return true
  })
})

const formatBrl = (val: number) =>
  val.toLocaleString('pt-BR', { style: 'currency', currency: 'BRL' })

async function fetchLiveOffers(rec: UpgradeRecommendation, customQuery?: string) {
  loadingIds[rec.id] = true
  errorIds[rec.id] = ''
  try {
    const query = customQuery || rec.search_query
    const items = await searchMarket(query)
    listingsById[rec.id] = items
    if (!items.length) {
      errorIds[rec.id] = customQuery
        ? `Modelo exato (${customQuery}) está sem estoque no catálogo KaBuM! agora. Use "Buscar Preços ao Vivo" para modelos compatíveis ou pesquise o código nas lojas.`
        : 'Nenhuma oferta direta retornada agora. Use os botões das lojas abaixo.'
    }
  } catch (err) {
    errorIds[rec.id] = String(err)
  } finally {
    loadingIds[rec.id] = false
  }
}

async function openUrl(url: string) {
  await openExternalUrl(url)
}
</script>

<template>
  <section class="upgrades-section">
    <div class="filter-bar">
      <div class="filter-pills">
        <button class="pill" :class="{ active: actionFilter === 'all' }" @click="actionFilter = 'all'">
          Todos ({{ recommendations.length }})
        </button>
        <button class="pill" :class="{ active: actionFilter === 'add' }" @click="actionFilter = 'add'">
          Adicionar Peça (+RAM / +SSD)
        </button>
        <button class="pill" :class="{ active: actionFilter === 'replace' }" @click="actionFilter = 'replace'">
          Trocar por Melhor
        </button>
      </div>

      <button v-if="categoryFilter" class="btn btn-ghost" @click="emit('clear-category')">
        Filtro: {{ categoryFilter.toUpperCase() }} ✕
      </button>
    </div>

    <div v-if="!filtered.length" class="card empty-filter">
      Nenhuma recomendação encontrada para este filtro.
    </div>

    <div class="rec-list">
      <article v-for="rec in filtered" :key="rec.id" class="card rec-card">
        <div class="rec-top">
          <div class="rec-lead">
            <HardwareArt :kind="rec.category" size="sm" />
            <div>
              <div class="rec-badges">
                <span class="badge" :class="`badge-${rec.priority}`">
                  Prioridade {{ rec.priority }}
                </span>
                <span class="badge badge-trocavel">
                  {{ rec.action_kind === 'add_module' || rec.action_kind === 'add_drive' ? 'Expansão' : 'Substituição' }}
                </span>
              </div>
              <h3>{{ rec.title }}</h3>
              <p class="rec-sub">{{ rec.subtitle }}</p>
            </div>
          </div>
          <div class="price-box">
            <span class="price-label">Faixa estimada</span>
            <strong>{{ rec.estimated_price_brl }}</strong>
            <span class="gain-tag">{{ rec.estimated_gain }}</span>
          </div>
        </div>

        <div class="compare-strip">
          <div>
            <span class="mini-label">ATUAL</span>
            <p>{{ rec.current_summary }}</p>
          </div>
          <div class="arrow">→</div>
          <div>
            <span class="mini-label target-label">SUGERIDO</span>
            <p>{{ rec.target_model }}</p>
          </div>
        </div>

        <ul class="compat-list">
          <li v-for="(note, idx) in rec.compatibility_notes" :key="idx">{{ note }}</li>
        </ul>

        <div class="rec-actions">
          <button
            class="btn btn-accent"
            :disabled="loadingIds[rec.id]"
            @click="fetchLiveOffers(rec)"
          >
            {{ loadingIds[rec.id] ? 'Buscando ofertas...' : 'Buscar Preços ao Vivo' }}
          </button>

          <button
            v-if="rec.exact_part_number"
            class="btn"
            :disabled="loadingIds[rec.id]"
            @click="fetchLiveOffers(rec, rec.exact_part_number)"
          >
            Buscar Idêntico ({{ rec.exact_part_number }})
          </button>

          <button class="btn btn-emerald" @click="emit('open-guide', rec.install_guide)">
            Como Trocar (Passo a Passo)
          </button>
        </div>

        <div class="store-links">
          <span class="mini-label">Pesquisar direto nas lojas</span>
          <div class="store-buttons">
            <button
              v-for="link in rec.store_links"
              :key="link.store_name"
              class="store-btn"
              @click="openUrl(link.url)"
            >
              {{ link.store_name }} ↗
            </button>
          </div>
        </div>

        <p v-if="errorIds[rec.id]" class="live-error">{{ errorIds[rec.id] }}</p>

        <div v-if="listingsById[rec.id]?.length" class="live-grid">
          <div
            v-for="(item, idx) in listingsById[rec.id]"
            :key="idx"
            class="offer-card"
            @click="openUrl(item.permalink)"
          >
            <img v-if="item.thumbnail" :src="item.thumbnail" :alt="item.title" class="offer-thumb" />
            <div class="offer-body">
              <div class="offer-title">{{ item.title }}</div>
              <div class="offer-price">{{ formatBrl(item.price_brl) }}</div>
              <div class="offer-meta">
                <span>{{ item.store }}</span>
                <span v-if="item.free_shipping" class="free-ship">Frete Grátis</span>
              </div>
            </div>
          </div>
        </div>
      </article>
    </div>
  </section>
</template>

<style scoped>
.filter-bar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
  margin-bottom: 18px;
}

.filter-pills {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.pill {
  padding: 7px 16px;
  border-radius: 999px;
  border: 1px solid var(--border-subtle);
  background: var(--surface-glass);
  color: var(--text-secondary);
  font-size: 13px;
  font-weight: 600;
  transition: all 0.16s ease;
}

.pill.active {
  background: var(--accent-soft);
  color: var(--accent);
  border-color: rgba(56, 189, 248, 0.45);
}

.rec-list {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.rec-card {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.rec-top {
  display: flex;
  justify-content: space-between;
  gap: 16px;
  flex-wrap: wrap;
}

.rec-lead {
  display: flex;
  align-items: flex-start;
  gap: 14px;
}

.rec-badges {
  display: flex;
  gap: 8px;
  margin-bottom: 8px;
}

.rec-top h3 {
  margin: 0;
  font-size: 18px;
  letter-spacing: -0.2px;
}

.rec-sub {
  margin: 4px 0 0;
  font-size: 13px;
  color: var(--text-secondary);
}

.price-box {
  text-align: right;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.price-label {
  font-size: 11px;
  color: var(--text-muted);
  text-transform: uppercase;
}

.price-box strong {
  font-size: 18px;
  color: var(--emerald);
}

.gain-tag {
  font-size: 12px;
  color: var(--accent);
}

.compare-strip {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  gap: 14px;
  padding: 14px 16px;
  border-radius: 14px;
  background: rgba(255, 255, 255, 0.025);
  border: 1px solid var(--border-subtle);
}

.compare-strip p {
  margin: 4px 0 0;
  font-size: 14px;
  font-weight: 600;
}

.mini-label {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.6px;
  color: var(--text-muted);
}

.target-label {
  color: var(--emerald);
}

.arrow {
  font-size: 18px;
  color: var(--accent);
  font-weight: 700;
}

.compat-list {
  margin: 0;
  padding-left: 18px;
  font-size: 13px;
  color: var(--text-secondary);
}

.compat-list li {
  margin-bottom: 5px;
}

.rec-actions {
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
}

.store-links {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.store-buttons {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.store-btn {
  padding: 6px 14px;
  border-radius: 999px;
  border: 1px solid var(--border-subtle);
  background: rgba(255, 255, 255, 0.03);
  color: var(--text-primary);
  font-size: 12px;
  font-weight: 600;
  transition: all 0.15s ease;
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
  transition: border-color 0.16s ease, transform 0.16s ease;
}

.offer-card:hover {
  border-color: var(--emerald);
  transform: translateY(-2px);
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

.empty-filter {
  text-align: center;
  color: var(--text-secondary);
}
</style>
