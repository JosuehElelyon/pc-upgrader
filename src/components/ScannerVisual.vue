<script setup lang="ts">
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

const isStageActive = (stage: string) =>
  props.scanning && props.progress?.stage === stage

const zoneClass = (zone: ComponentCategory, stage: string) => ({
  'zone-active': isStageActive(stage) || props.selectedZone === zone,
  'zone-ready': !props.scanning && !!props.profile
})
</script>

<template>
  <section class="scanner-grid card">
    <div class="xray-stage">
      <div class="xray-header">
        <span class="xray-tag">
          {{ scanning ? 'VARREDURA EM TEMPO REAL' : profile ? 'RAIO-X DO HARDWARE' : 'PRONTO PARA ESCANEAR' }}
        </span>
        <span v-if="profile" class="form-pill">
          {{ profile.form_factor === 'notebook' ? 'NOTEBOOK' : 'DESKTOP TOWER' }}
        </span>
      </div>

      <svg class="pc-svg" viewBox="0 0 420 280" role="img" aria-label="Esquema interativo do computador">
        <defs>
          <linearGradient id="beamGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="#00e5ff" stop-opacity="0" />
            <stop offset="50%" stop-color="#00e5ff" stop-opacity="0.7" />
            <stop offset="100%" stop-color="#38ef7d" stop-opacity="0" />
          </linearGradient>
        </defs>

        <rect x="16" y="14" width="388" height="252" rx="16" class="chassis-outline" />

        <g
          class="hw-zone"
          :class="zoneClass('motherboard', 'motherboard')"
          @click="emit('select-zone', 'motherboard')"
        >
          <rect x="34" y="28" width="252" height="224" rx="10" class="zone-box" />
          <text x="46" y="47" class="zone-label">PLACA-MÃE</text>
          <text x="46" y="62" class="zone-sub">
            {{ profile ? profile.motherboard.socket : 'Chipset & Slots' }}
          </text>
        </g>

        <g
          class="hw-zone"
          :class="zoneClass('cpu', 'cpu')"
          @click="emit('select-zone', 'cpu')"
        >
          <rect x="58" y="76" width="84" height="76" rx="8" class="zone-box cpu-box" />
          <rect x="74" y="92" width="52" height="44" rx="4" class="cpu-die" />
          <text x="100" y="118" text-anchor="middle" class="zone-label">CPU</text>
          <text x="100" y="145" text-anchor="middle" class="zone-sub">
            {{ profile ? `${profile.cpu.cores}C/${profile.cpu.threads}T` : 'Processador' }}
          </text>
        </g>

        <g
          class="hw-zone"
          :class="zoneClass('ram', 'ram')"
          @click="emit('select-zone', 'ram')"
        >
          <rect x="164" y="54" width="102" height="104" rx="8" class="zone-box" />
          <text x="215" y="72" text-anchor="middle" class="zone-label">RAM</text>
          <rect x="176" y="80" width="14" height="66" rx="3" :class="profile && profile.ram.used_slots >= 1 ? 'ram-used' : 'ram-free'" />
          <rect x="197" y="80" width="14" height="66" rx="3" :class="profile && profile.ram.used_slots >= 2 ? 'ram-used' : 'ram-free'" />
          <rect x="218" y="80" width="14" height="66" rx="3" :class="profile && profile.ram.used_slots >= 3 ? 'ram-used' : 'ram-free'" />
          <rect x="239" y="80" width="14" height="66" rx="3" :class="profile && profile.ram.used_slots >= 4 ? 'ram-used' : 'ram-free'" />
        </g>

        <g
          class="hw-zone"
          :class="zoneClass('gpu', 'gpu')"
          @click="emit('select-zone', 'gpu')"
        >
          <rect x="52" y="174" width="218" height="58" rx="8" class="zone-box gpu-box" />
          <circle cx="96" cy="203" r="16" class="gpu-fan" />
          <circle cx="150" cy="203" r="16" class="gpu-fan" />
          <text x="184" y="198" class="zone-label">GPU</text>
          <text x="184" y="214" class="zone-sub">
            {{ profile && profile.gpus[0] ? `${profile.gpus[0].vram_gb}GB VRAM` : 'Vídeo PCIe' }}
          </text>
        </g>

        <g
          class="hw-zone"
          :class="zoneClass('storage', 'storage')"
          @click="emit('select-zone', 'storage')"
        >
          <rect x="302" y="40" width="86" height="100" rx="8" class="zone-box" />
          <text x="345" y="64" text-anchor="middle" class="zone-label">SSD/HD</text>
          <rect x="316" y="76" width="58" height="18" rx="3" class="drive-bay" />
          <rect x="316" y="102" width="58" height="18" rx="3" class="drive-bay" />
          <text x="345" y="133" text-anchor="middle" class="zone-sub">
            {{ profile ? `${profile.storage.total_gb} GB` : 'Discos' }}
          </text>
        </g>

        <g class="hw-zone zone-static">
          <rect x="302" y="156" width="86" height="92" rx="8" class="zone-box" />
          <text x="345" y="198" text-anchor="middle" class="zone-label">ENERGIA</text>
          <text x="345" y="216" text-anchor="middle" class="zone-sub">
            {{ profile?.form_factor === 'notebook' ? 'Bateria' : 'Fonte PSU' }}
          </text>
        </g>

        <g v-if="scanning" class="scan-beam">
          <rect x="20" y="0" width="380" height="26" fill="url(#beamGrad)" />
          <line x1="20" y1="13" x2="400" y2="13" stroke="#00e5ff" stroke-width="2" />
        </g>
      </svg>

      <p class="xray-hint">Clique em qualquer peça acima para filtrar os upgrades dela.</p>
    </div>

    <div class="telemetry-panel">
      <div v-if="scanning" class="scan-status-box">
        <div class="status-title">{{ progress?.label || 'Iniciando leitura do hardware...' }}</div>
        <p class="status-detail">{{ progress?.detail || 'Preparando sensores do sistema...' }}</p>
        <div class="progress-track">
          <div class="progress-fill" :style="{ width: `${progress?.percent ?? 12}%` }" />
        </div>
        <div class="progress-meta">
          <span>Escaneando componentes físicos</span>
          <strong>{{ progress?.percent ?? 12 }}%</strong>
        </div>
      </div>

      <template v-else-if="profile">
        <div class="score-row">
          <div class="score-circle">
            <span class="score-value">{{ profile.overall_score }}</span>
            <span class="score-caption">ÍNDICE</span>
          </div>
          <div>
            <h2 class="pc-title">{{ profile.hostname }}</h2>
            <p class="pc-os">{{ profile.os_name }}</p>
            <div class="quick-stats">
              <span>{{ profile.ram.total_gb }} GB {{ profile.ram.generation }}</span>
              <span>•</span>
              <span>{{ profile.ram.free_slots }} slot(s) RAM livre(s)</span>
              <span>•</span>
              <span>{{ profile.recommendations.length }} upgrade(s) sugerido(s)</span>
            </div>
          </div>
        </div>

        <div v-if="profile.bottlenecks.length" class="alert-list">
          <h3>Principais pontos de melhoria</h3>
          <ul>
            <li v-for="(item, idx) in profile.bottlenecks" :key="idx">{{ item }}</li>
          </ul>
        </div>

        <div v-if="profile.strengths.length" class="strength-list">
          <h3>Pontos fortes detectados</h3>
          <ul>
            <li v-for="(item, idx) in profile.strengths" :key="idx">{{ item }}</li>
          </ul>
        </div>
      </template>

      <div v-else class="empty-hero">
        <h2>Descubra o potencial real do seu PC</h2>
        <p>
          O PC Upgrader lê suas peças físicas, identifica slots livres e mostra exatamente
          quais modelos compatíveis comprar e como instalar passo a passo.
        </p>
        <button class="btn btn-primary" @click="emit('rescan')">Iniciar Escaneamento</button>
      </div>
    </div>
  </section>
</template>

<style scoped>
.scanner-grid {
  display: grid;
  grid-template-columns: 1.08fr 1fr;
  gap: 24px;
  margin-bottom: 22px;
}

@media (max-width: 960px) {
  .scanner-grid {
    grid-template-columns: 1fr;
  }
}

.xray-stage {
  background: rgba(6, 10, 20, 0.72);
  border: 1px solid var(--border-subtle);
  border-radius: 14px;
  padding: 14px 16px;
}

.xray-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 8px;
}

.xray-tag {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 1px;
  color: var(--cyan);
}

.form-pill {
  font-size: 11px;
  font-weight: 700;
  padding: 2px 10px;
  border-radius: 999px;
  background: var(--cyan-soft);
  color: var(--cyan);
  border: 1px solid rgba(0, 229, 255, 0.3);
}

.pc-svg {
  width: 100%;
  height: auto;
  display: block;
}

.chassis-outline {
  fill: #080f1e;
  stroke: rgba(0, 229, 255, 0.28);
  stroke-width: 2;
}

.hw-zone {
  cursor: pointer;
  transition: opacity 0.2s ease;
}

.zone-static {
  cursor: default;
  opacity: 0.7;
}

.zone-box {
  fill: rgba(18, 29, 51, 0.85);
  stroke: rgba(0, 229, 255, 0.24);
  stroke-width: 1.5;
  transition: all 0.2s ease;
}

.hw-zone:hover .zone-box,
.zone-active .zone-box {
  fill: rgba(0, 229, 255, 0.14);
  stroke: var(--cyan);
  stroke-width: 2.2;
}

.cpu-die {
  fill: rgba(0, 229, 255, 0.12);
  stroke: rgba(0, 229, 255, 0.45);
}

.ram-used {
  fill: var(--emerald);
  opacity: 0.85;
}

.ram-free {
  fill: rgba(152, 174, 200, 0.18);
  stroke: rgba(152, 174, 200, 0.4);
  stroke-dasharray: 3 2;
}

.gpu-fan {
  fill: rgba(0, 229, 255, 0.08);
  stroke: rgba(0, 229, 255, 0.45);
  stroke-width: 1.5;
}

.drive-bay {
  fill: rgba(56, 239, 125, 0.16);
  stroke: rgba(56, 239, 125, 0.45);
}

.zone-label {
  fill: var(--text-primary);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.6px;
}

.zone-sub {
  fill: var(--text-secondary);
  font-size: 10px;
}

.scan-beam {
  animation: scanSweep 1.8s ease-in-out infinite;
}

.xray-hint {
  margin: 8px 0 0;
  font-size: 12px;
  color: var(--text-muted);
  text-align: center;
}

.telemetry-panel {
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 16px;
}

.scan-status-box {
  padding: 18px;
  border-radius: 14px;
  background: rgba(0, 229, 255, 0.06);
  border: 1px solid var(--border-strong);
}

.status-title {
  font-size: 18px;
  font-weight: 700;
  color: var(--cyan);
  margin-bottom: 6px;
}

.status-detail {
  margin: 0 0 14px;
  color: var(--text-secondary);
  font-size: 14px;
}

.progress-track {
  height: 10px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.08);
  overflow: hidden;
}

.progress-fill {
  height: 100%;
  background: linear-gradient(90deg, var(--cyan), var(--emerald));
  transition: width 0.25s ease;
}

.progress-meta {
  display: flex;
  justify-content: space-between;
  margin-top: 8px;
  font-size: 12px;
  color: var(--text-secondary);
}

.score-row {
  display: flex;
  align-items: center;
  gap: 18px;
}

.score-circle {
  width: 82px;
  height: 82px;
  border-radius: 50%;
  flex-shrink: 0;
  border: 3px solid var(--cyan);
  background: radial-gradient(circle, rgba(0, 229, 255, 0.16), transparent 70%);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
}

.score-value {
  font-size: 26px;
  font-weight: 800;
  line-height: 1;
}

.score-caption {
  font-size: 10px;
  letter-spacing: 0.8px;
  color: var(--cyan);
  margin-top: 3px;
}

.pc-title {
  margin: 0;
  font-size: 20px;
}

.pc-os {
  margin: 2px 0 8px;
  font-size: 13px;
  color: var(--text-secondary);
}

.quick-stats {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  font-size: 12px;
  color: var(--emerald);
  font-weight: 600;
}

.alert-list,
.strength-list {
  padding: 12px 14px;
  border-radius: 12px;
}

.alert-list {
  background: var(--amber-soft);
  border: 1px solid rgba(255, 176, 32, 0.3);
}

.strength-list {
  background: var(--emerald-soft);
  border: 1px solid rgba(56, 239, 125, 0.3);
}

.alert-list h3,
.strength-list h3 {
  margin: 0 0 6px;
  font-size: 13px;
  text-transform: uppercase;
  letter-spacing: 0.5px;
}

.alert-list h3 {
  color: var(--amber);
}

.strength-list h3 {
  color: var(--emerald);
}

.alert-list ul,
.strength-list ul {
  margin: 0;
  padding-left: 18px;
  font-size: 13px;
  color: var(--text-primary);
}

.alert-list li,
.strength-list li {
  margin-bottom: 4px;
}

.empty-hero h2 {
  margin: 0 0 8px;
  font-size: 22px;
}

.empty-hero p {
  margin: 0 0 16px;
  color: var(--text-secondary);
}
</style>
