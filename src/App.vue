<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import AiAdvisorModal from './components/AiAdvisorModal.vue'
import ComponentInventory from './components/ComponentInventory.vue'
import InstallGuideModal from './components/InstallGuideModal.vue'
import MotherboardManual from './components/MotherboardManual.vue'
import ScannerVisual from './components/ScannerVisual.vue'
import UpgradeAdvisor from './components/UpgradeAdvisor.vue'
import { getAppVersion, listenScanProgress, scanHardware } from './services/tauriBridge'
import type {
  ComponentCategory,
  HardwareProfile,
  InstallGuide,
  ScanProgressEvent
} from './types/hardware'

const scanning = ref(false)
const progress = ref<ScanProgressEvent | null>(null)
const profile = ref<HardwareProfile | null>(null)
const errorText = ref('')
const activeTab = ref<'upgrades' | 'inventory' | 'manual'>('upgrades')
const categoryFilter = ref<ComponentCategory | null>(null)
const activeGuide = ref<InstallGuide | null>(null)
const showAiModal = ref(false)
const appVersion = ref('1.0.0')

let unlistenProgress: (() => void) | null = null

async function runScan() {
  scanning.value = true
  errorText.value = ''
  progress.value = {
    stage: 'motherboard',
    label: 'Iniciando Varredura do Sistema',
    percent: 8,
    detail: 'Conectando aos sensores de hardware...'
  }
  try {
    const result = await scanHardware((ev) => {
      progress.value = ev
    })
    profile.value = result
  } catch (err) {
    errorText.value = String(err)
  } finally {
    scanning.value = false
  }
}

function handleSelectZone(zone: ComponentCategory) {
  if (zone === 'motherboard') {
    activeTab.value = 'manual'
    return
  }
  categoryFilter.value = zone
  activeTab.value = 'upgrades'
}

onMounted(async () => {
  appVersion.value = await getAppVersion()
  unlistenProgress = await listenScanProgress((ev) => {
    progress.value = ev
  })
  await runScan()
})

onUnmounted(() => {
  if (unlistenProgress) unlistenProgress()
})
</script>

<template>
  <div class="app-shell">
    <header class="topbar">
      <div class="brand">
        <div class="brand-icon">▲</div>
        <div>
          <h1>PC Upgrader</h1>
          <span>Scanner de Hardware & Guia de Upgrades · v{{ appVersion }}</span>
        </div>
      </div>

      <div class="topbar-actions">
        <button v-if="profile" class="btn btn-emerald" @click="showAiModal = true">
          Consultor IA
        </button>
        <button class="btn btn-primary" :disabled="scanning" @click="runScan">
          {{ scanning ? 'Escaneando...' : 'Reescanear PC' }}
        </button>
      </div>
    </header>

    <div v-if="errorText" class="card error-banner">
      <strong>Erro ao escanear:</strong> {{ errorText }}
    </div>

    <ScannerVisual
      :scanning="scanning"
      :progress="progress"
      :profile="profile"
      :selected-zone="categoryFilter"
      @rescan="runScan"
      @select-zone="handleSelectZone"
    />

    <template v-if="profile && !scanning">
      <nav class="nav-tabs" aria-label="Seções principais">
        <button
          class="nav-tab"
          :class="{ active: activeTab === 'upgrades' }"
          @click="activeTab = 'upgrades'"
        >
          Upgrades Recomendados ({{ profile.recommendations.length }})
        </button>
        <button
          class="nav-tab"
          :class="{ active: activeTab === 'inventory' }"
          @click="activeTab = 'inventory'"
        >
          Peças Físicas Detectadas
        </button>
        <button
          class="nav-tab"
          :class="{ active: activeTab === 'manual' }"
          @click="activeTab = 'manual'"
        >
          Manual & Compatibilidade
        </button>
      </nav>

      <main>
        <UpgradeAdvisor
          v-if="activeTab === 'upgrades'"
          :recommendations="profile.recommendations"
          :category-filter="categoryFilter"
          @clear-category="categoryFilter = null"
          @open-guide="(g) => (activeGuide = g)"
        />
        <ComponentInventory
          v-else-if="activeTab === 'inventory'"
          :profile="profile"
          @focus-category="handleSelectZone"
        />
        <MotherboardManual
          v-else
          :profile="profile"
        />
      </main>
    </template>

    <InstallGuideModal
      v-if="activeGuide"
      :guide="activeGuide"
      @close="activeGuide = null"
    />

    <AiAdvisorModal
      v-if="showAiModal && profile"
      :profile="profile"
      @close="showAiModal = false"
    />
  </div>
</template>

<style scoped>
.error-banner {
  margin-bottom: 16px;
  border-color: var(--rose);
  background: var(--rose-soft);
  color: var(--text-primary);
}
</style>
