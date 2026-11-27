<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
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

async function fetchLiveOffers(rec: UpgradeRecommendation) {
  loadingIds[rec.id] = true
  errorIds[rec.id] = ''
  try {
    const items = await searchMarket(rec.search_query)
    listingsById[rec.id] = items
    if (!items.length) {
      errorIds[rec.id] = 'Nenhuma oferta direta retornada agora. Use os botões das lojas abaixo.'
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
            class="btn btn-primary"
            :disabled="loadingIds[rec.id]"
            @click="fetchLiveOffers(rec)"
          >
            {{ loadingIds[rec.id] ? 'Buscando ofertas...' : 'Buscar Preços ao Vivo' }}
          </button>

          <button class="btn btn-emerald" @click="emit('open-guide', rec.install_guide)">
            Como Trocar (Passo a Passo)
          </button>
        </div>

        <div class="store-links">
          <span class="mini-label">Pesquisar direto nas lojas:</span>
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
  margin-bottom: 16px;
}

.filter-pills {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.pill {
  padding: 7px 14px;
  border-radius: 999px;
  border: 1px solid var(--border-subtle);
  background: rgba(13, 21, 38, 0.7);
  color: var(--text-secondary);
  font-size: 13px;
  font-weight: 600;
}

.pill.active {
  background: var(--cyan-soft);
  color: var(--cyan);
  border-color: var(--cyan);
}

.rec-list {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.rec-card {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.rec-top {
  display: flex;
  justify-content: space-between;
  gap: 16px;
  flex-wrap: wrap;
}

.rec-badges {
  display: flex;
  gap: 8px;
  margin-bottom: 8px;
}

.rec-top h3 {
  margin: 0;
  font-size: 18px;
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
  color: var(--cyan);
}

.compare-strip {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  gap: 14px;
  padding: 12px 14px;
  border-radius: 12px;
  background: rgba(6, 10, 20, 0.65);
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
  font-size: 20px;
  color: var(--cyan);
  font-weight: 800;
}

.compat-list {
  margin: 0;
  padding-left: 18px;
  font-size: 13px;
  color: var(--text-secondary);
}

.compat-list li {
  margin-bottom: 4px;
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
  padding: 6px 12px;
  border-radius: 8px;
  border: 1px solid var(--border-subtle);
  background: rgba(255, 255, 255, 0.04);
  color: var(--text-primary);
  font-size: 12px;
  font-weight: 600;
}

.store-btn:hover {
  border-color: var(--cyan);
  color: var(--cyan);
}

.live-error {
  margin: 0;
  font-size: 13px;
  color: var(--amber);
}

.live-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 10px;
}

.offer-card {
  display: flex;
  gap: 10px;
  padding: 10px;
  border-radius: 10px;
  background: rgba(6, 10, 20, 0.8);
  border: 1px solid var(--border-subtle);
  cursor: pointer;
  transition: border-color 0.16s ease;
}

.offer-card:hover {
  border-color: var(--emerald);
}

.offer-thumb {
  width: 56px;
  height: 56px;
  object-fit: contain;
  border-radius: 6px;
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
  color: var(--cyan);
  font-weight: 700;
}

.empty-filter {
  text-align: center;
  color: var(--text-secondary);
}
</style>
