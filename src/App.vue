<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import AiAdvisorModal from './components/AiAdvisorModal.vue'
import ComponentInventory from './components/ComponentInventory.vue'
import InstallGuideModal from './components/InstallGuideModal.vue'
import MotherboardManual from './components/MotherboardManual.vue'
import ScannerVisual from './components/ScannerVisual.vue'
import UpgradeAdvisor from './components/UpgradeAdvisor.vue'
import {
  checkUpdate,
  getAppVersion,
  installUpdate,
  listenScanProgress,
  listenUpdateProgress,
  scanHardware
} from './services/tauriBridge'
import type {
  ComponentCategory,
  HardwareProfile,
  InstallGuide,
  ScanProgressEvent,
  UpdateInfo,
  UpdateProgressEvent
} from './types/hardware'

const AUTO_UPDATE_KEY = 'pc_upgrader_auto_update'

const scanning = ref(false)
const progress = ref<ScanProgressEvent | null>(null)
const profile = ref<HardwareProfile | null>(null)
const errorText = ref('')
const activeTab = ref<'upgrades' | 'inventory' | 'manual'>('upgrades')
const categoryFilter = ref<ComponentCategory | null>(null)
const activeGuide = ref<InstallGuide | null>(null)
const showAiModal = ref(false)
const appVersion = ref('1.1.0')

const checkingUpdate = ref(false)
const updatingApp = ref(false)
const updateInfo = ref<UpdateInfo | null>(null)
const updateProgress = ref<UpdateProgressEvent | null>(null)
const updateStatusNote = ref('')
const autoUpdateEnabled = ref(localStorage.getItem(AUTO_UPDATE_KEY) !== 'false')

let unlistenProgress: (() => void) | null = null
let unlistenUpdate: (() => void) | null = null

function toggleAutoUpdate() {
  autoUpdateEnabled.value = !autoUpdateEnabled.value
  localStorage.setItem(AUTO_UPDATE_KEY, String(autoUpdateEnabled.value))
}

async function applyUpdateNow() {
  if (!updateInfo.value?.download_url || updatingApp.value) return
  updatingApp.value = true
  updateStatusNote.value = ''
  updateProgress.value = {
    stage: 'downloading',
    percent: 4,
    detail: 'Preparando download da nova versão...'
  }
  try {
    await installUpdate(updateInfo.value.download_url)
  } catch (err) {
    updatingApp.value = false
    updateProgress.value = null
    updateStatusNote.value = String(err)
  }
}

async function checkForUpdates(silent: boolean) {
  if (checkingUpdate.value || updatingApp.value) return
  checkingUpdate.value = true
  if (!silent) updateStatusNote.value = ''
  try {
    const info = await checkUpdate()
    updateInfo.value = info
    if (info.available) {
      if (silent && autoUpdateEnabled.value) {
        await applyUpdateNow()
      }
    } else if (!silent) {
      updateStatusNote.value = `Você já está na versão mais recente (v${info.current}).`
    }
  } catch (err) {
    if (!silent) {
      updateStatusNote.value = String(err)
    }
  } finally {
    checkingUpdate.value = false
  }
}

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
  unlistenUpdate = await listenUpdateProgress((ev) => {
    updateProgress.value = ev
  })
  void checkForUpdates(true)
  await runScan()
})

onUnmounted(() => {
  if (unlistenProgress) unlistenProgress()
  if (unlistenUpdate) unlistenUpdate()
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
        <button
          class="btn btn-ghost"
          :disabled="checkingUpdate || updatingApp"
          @click="checkForUpdates(false)"
        >
          {{ checkingUpdate ? 'Verificando...' : 'Atualizações' }}
        </button>
        <button v-if="profile" class="btn btn-emerald" @click="showAiModal = true">
          Consultor IA
        </button>
        <button class="btn btn-primary" :disabled="scanning" @click="runScan">
          {{ scanning ? 'Escaneando...' : 'Reescanear PC' }}
        </button>
      </div>
    </header>

    <div v-if="updateInfo?.available || updatingApp" class="card update-banner">
      <div class="update-row">
        <div>
          <span class="badge badge-expansivel">ATUALIZAÇÃO DISPONÍVEL</span>
          <h3>Nova versão v{{ updateInfo?.version }} pronta para instalar</h3>
          <p class="update-sub">
            {{ updateProgress?.detail || `Versão atual: v${updateInfo?.current} → v${updateInfo?.version} (GitHub Releases)` }}
          </p>
        </div>

        <div class="update-controls">
          <label class="auto-toggle">
            <input type="checkbox" :checked="autoUpdateEnabled" @change="toggleAutoUpdate" />
            <span>Auto-atualizar</span>
          </label>
          <button
            class="btn btn-accent"
            :disabled="updatingApp"
            @click="applyUpdateNow"
          >
            {{ updatingApp ? `Atualizando (${updateProgress?.percent ?? 0}%)` : 'Atualizar Agora' }}
          </button>
        </div>
      </div>

      <div v-if="updatingApp && updateProgress" class="update-track">
        <div class="update-fill" :style="{ width: `${updateProgress.percent}%` }" />
      </div>
    </div>

    <div v-if="updateStatusNote" class="card status-toast">
      <span>{{ updateStatusNote }}</span>
      <button class="btn btn-ghost" @click="updateStatusNote = ''">✕</button>
    </div>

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
.update-banner {
  margin-bottom: 18px;
  border-color: rgba(52, 211, 153, 0.38);
  background: rgba(52, 211, 153, 0.06);
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.update-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 16px;
  flex-wrap: wrap;
}

.update-banner h3 {
  margin: 6px 0 2px;
  font-size: 16px;
}

.update-sub {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
}

.update-controls {
  display: flex;
  align-items: center;
  gap: 14px;
  flex-wrap: wrap;
}

.auto-toggle {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: var(--text-secondary);
  cursor: pointer;
}

.update-track {
  height: 6px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.1);
  overflow: hidden;
}

.update-fill {
  height: 100%;
  background: linear-gradient(90deg, var(--accent), var(--emerald));
  transition: width 0.25s ease;
}

.status-toast {
  margin-bottom: 16px;
  padding: 12px 18px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 13px;
  color: var(--text-secondary);
}

.error-banner {
  margin-bottom: 16px;
  border-color: var(--rose);
  background: var(--rose-soft);
  color: var(--text-primary);
}
</style>
