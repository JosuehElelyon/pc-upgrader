<script setup lang="ts">
import HardwareArt from './HardwareArt.vue'
import { formatStorageGb } from '../utils/format'
import type { ComponentCategory, HardwareProfile, ScanProgressEvent } from '../types/hardware'

const props = defineProps<{
  scanning: boolean
  progress: ScanProgressEvent | null
  profile: HardwareProfile | null
  selectedZone: ComponentCategory | null
}>()

const emit = defineEmits<{
  (e: 'rescan'): void
  (e: 'select-zone', zone: ComponentCategory): void
}>()

const stages: Array<{ key: ComponentCategory; stage: string; label: string }> = [
  { key: 'motherboard', stage: 'motherboard', label: 'Placa-Mãe' },
  { key: 'cpu', stage: 'cpu', label: 'Processador' },
  { key: 'ram', stage: 'ram', label: 'Memória RAM' },
  { key: 'gpu', stage: 'gpu', label: 'Placa de Vídeo' },
  { key: 'storage', stage: 'storage', label: 'Armazenamento' }
]

const isStageActive = (stage: string) =>
  props.scanning && props.progress?.stage === stage

const shortMetric = (key: ComponentCategory): string => {
  if (!props.profile) return 'Aguardando...'
  switch (key) {
    case 'motherboard':
      return props.profile.motherboard.socket
    case 'cpu':
      return `${props.profile.cpu.cores}C / ${props.profile.cpu.threads}T`
    case 'ram':
      return `${props.profile.ram.total_gb} GB · ${props.profile.ram.free_slots} livre(s)`
    case 'gpu':
      return props.profile.gpus[0] ? `${props.profile.gpus[0].vram_gb} GB VRAM` : 'Integrada'
    case 'storage':
      return formatStorageGb(props.profile.storage.total_gb)
    default:
      return ''
  }
}
</script>

<template>
  <section class="studio-hero card">
    <div v-if="scanning" class="scan-banner">
      <div class="scan-sheen" />
      <div class="scan-top">
        <div>
          <span class="eyebrow">DIAGNÓSTICO EM ANDAMENTO</span>
          <h2>{{ progress?.label || 'Escaneando hardware físico...' }}</h2>
          <p>{{ progress?.detail || 'Identificando peças, slots livres e compatibilidade...' }}</p>
        </div>
        <div class="scan-pct">{{ progress?.percent ?? 12 }}%</div>
      </div>
      <div class="progress-track">
        <div class="progress-fill" :style="{ width: `${progress?.percent ?? 12}%` }" />
      </div>
    </div>

    <div v-else-if="profile" class="summary-top">
      <div class="identity-col">
        <div class="score-ring">
          <svg viewBox="0 0 88 88" class="ring-svg">
            <circle cx="44" cy="44" r="37" class="ring-bg" />
            <circle
              cx="44"
              cy="44"
              r="37"
              class="ring-fg"
              :stroke-dasharray="232.5"
              :stroke-dashoffset="232.5 - (232.5 * profile.overall_score) / 100"
            />
          </svg>
          <div class="ring-text">
            <strong>{{ profile.overall_score }}</strong>
            <span>ÍNDICE</span>
          </div>
        </div>

        <div>
          <span class="eyebrow">
            {{ profile.form_factor === 'notebook' ? 'NOTEBOOK DETECTADO' : 'DESKTOP DETECTADO' }}
          </span>
          <h2 class="host-title">{{ profile.hostname }}</h2>
          <p class="host-os">{{ profile.os_name }}</p>
        </div>
      </div>

      <div class="insights-col">
        <div v-if="profile.bottlenecks.length" class="insight-pill warn">
          <strong>Pontos de melhoria</strong>
          <span>{{ profile.bottlenecks[0] }}</span>
        </div>
        <div v-if="profile.strengths.length" class="insight-pill ok">
          <strong>Ponto forte</strong>
          <span>{{ profile.strengths[0] }}</span>
        </div>
      </div>
    </div>

    <div v-else class="empty-state">
      <h2>Pronto para escanear seu computador</h2>
      <p>Detectamos suas peças físicas e mostramos exatamente o que pode ser expandido ou trocado.</p>
      <button class="btn btn-primary" @click="emit('rescan')">Iniciar Escaneamento</button>
    </div>

    <div class="hardware-strip">
      <button
        v-for="item in stages"
        :key="item.key"
        class="hw-tile"
        :class="{
          active: isStageActive(item.stage) || selectedZone === item.key
        }"
        @click="emit('select-zone', item.key)"
      >
        <HardwareArt
          :kind="item.key"
          :active="isStageActive(item.stage) || selectedZone === item.key"
          size="md"
        />
        <span class="tile-title">{{ item.label }}</span>
        <span class="tile-sub">{{ shortMetric(item.key) }}</span>
      </button>
    </div>
  </section>
</template>

<style scoped>
.studio-hero {
  display: flex;
  flex-direction: column;
  gap: 22px;
  margin-bottom: 24px;
}

.scan-banner {
  position: relative;
  overflow: hidden;
  padding: 20px;
  border-radius: 16px;
  background: rgba(56, 189, 248, 0.06);
  border: 1px solid rgba(56, 189, 248, 0.25);
}

.scan-sheen {
  position: absolute;
  inset: 0;
  width: 45%;
  background: linear-gradient(90deg, transparent, rgba(56, 189, 248, 0.14), transparent);
  animation: studioSheen 1.9s ease-in-out infinite;
  pointer-events: none;
}

.scan-top {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 16px;
  margin-bottom: 14px;
}

.scan-top h2 {
  margin: 4px 0 4px;
  font-size: 20px;
}

.scan-top p {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
}

.scan-pct {
  font-size: 28px;
  font-weight: 800;
  color: var(--accent);
}

.progress-track {
  height: 6px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.08);
  overflow: hidden;
}

.progress-fill {
  height: 100%;
  background: linear-gradient(90deg, var(--accent), var(--emerald));
  transition: width 0.25s ease;
}

.summary-top {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 20px;
  flex-wrap: wrap;
}

.identity-col {
  display: flex;
  align-items: center;
  gap: 18px;
}

.score-ring {
  position: relative;
  width: 82px;
  height: 82px;
  flex-shrink: 0;
}

.ring-svg {
  width: 100%;
  height: 100%;
  transform: rotate(-90deg);
}

.ring-bg {
  fill: none;
  stroke: rgba(255, 255, 255, 0.08);
  stroke-width: 6;
}

.ring-fg {
  fill: none;
  stroke: var(--accent);
  stroke-width: 6;
  stroke-linecap: round;
  transition: stroke-dashoffset 0.6s ease;
}

.ring-text {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
}

.ring-text strong {
  font-size: 22px;
  line-height: 1;
}

.ring-text span {
  font-size: 9px;
  letter-spacing: 0.8px;
  color: var(--text-secondary);
  margin-top: 2px;
}

.eyebrow {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.9px;
  color: var(--accent);
}

.host-title {
  margin: 2px 0;
  font-size: 22px;
  letter-spacing: -0.3px;
}

.host-os {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
}

.insights-col {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-width: 480px;
  flex: 1;
}

.insight-pill {
  padding: 10px 14px;
  border-radius: 12px;
  font-size: 13px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.insight-pill.warn {
  background: var(--amber-soft);
  border: 1px solid rgba(251, 191, 36, 0.25);
}

.insight-pill.warn strong {
  color: var(--amber);
  font-size: 11px;
  text-transform: uppercase;
}

.insight-pill.ok {
  background: var(--emerald-soft);
  border: 1px solid rgba(52, 211, 153, 0.25);
}

.insight-pill.ok strong {
  color: var(--emerald);
  font-size: 11px;
  text-transform: uppercase;
}

.hardware-strip {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 12px;
}

@media (max-width: 900px) {
  .hardware-strip {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.hw-tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 14px 10px;
  border-radius: 16px;
  border: 1px solid var(--border-subtle);
  background: rgba(255, 255, 255, 0.02);
  color: var(--text-primary);
  text-align: center;
  transition: all 0.18s ease;
}

.hw-tile:hover,
.hw-tile.active {
  background: rgba(56, 189, 248, 0.08);
  border-color: rgba(56, 189, 248, 0.5);
  transform: translateY(-2px);
}

.tile-title {
  font-size: 13px;
  font-weight: 600;
}

.tile-sub {
  font-size: 11px;
  color: var(--text-secondary);
}

.empty-state {
  text-align: center;
  padding: 12px 0;
}
</style>
