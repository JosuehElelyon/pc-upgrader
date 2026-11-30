<script setup lang="ts">
import HardwareArt from './HardwareArt.vue'
import { formatStorageGb } from '../utils/format'
import type { ComponentCategory, HardwareProfile, UpgradeabilityStatus } from '../types/hardware'

defineProps<{
  profile: HardwareProfile
}>()

const emit = defineEmits<{
  (e: 'focus-category', cat: ComponentCategory): void
}>()

const statusLabel = (s: UpgradeabilityStatus) => {
  switch (s) {
    case 'expansivel':
      return 'Expansível'
    case 'trocavel':
      return 'Trocável'
    case 'soldado':
      return 'Soldado'
    default:
      return 'Ótimo'
  }
}
</script>

<template>
  <section class="inventory-grid">
    <article class="card hw-card">
      <div class="hw-card-top">
        <div class="hw-title-group">
          <HardwareArt kind="ram" size="sm" />
          <div>
            <h3>Memória RAM</h3>
            <span class="sub-label">{{ profile.ram.generation }} · {{ profile.ram.form_factor }}</span>
          </div>
        </div>
        <span class="badge" :class="`badge-${profile.ram.status}`">
          {{ statusLabel(profile.ram.status) }}
        </span>
      </div>

      <div class="hw-main-value">
        {{ profile.ram.total_gb }} GB
        <span class="muted">({{ profile.ram.active_speed_mhz }} MHz · {{ profile.ram.channel_mode }})</span>
      </div>

      <div class="slot-visual">
        <div
          v-for="n in profile.ram.total_slots"
          :key="n"
          class="slot-pill"
          :class="
            n <= profile.ram.used_slots
              ? 'slot-occupied'
              : n === profile.ram.used_slots + 1 && profile.ram.used_slots === 1
                ? 'slot-target'
                : 'slot-empty'
          "
        >
          <template v-if="profile.ram.sticks[n - 1]">
            <strong>{{ profile.ram.sticks[n - 1].capacity_gb }} GB</strong>
            <span>{{ profile.ram.sticks[n - 1].slot }}</span>
          </template>
          <template v-else-if="n === profile.ram.used_slots + 1 && profile.ram.used_slots === 1">
            <strong>ENCAIXAR +1</strong>
            <span>Dual Channel</span>
          </template>
          <template v-else>
            <strong>LIVRE</strong>
            <span>Slot {{ n }}</span>
          </template>
        </div>
      </div>

      <div v-if="profile.ram.sticks.length" class="stick-details">
        <div v-for="(stick, idx) in profile.ram.sticks" :key="idx" class="stick-card">
          <div class="stick-line">
            <strong>{{ stick.commercial_name }}</strong>
            <code v-if="stick.part_number">{{ stick.part_number }}</code>
          </div>
          <div class="stick-meta">
            <span>Slot físico: <strong>{{ stick.slot }}</strong></span>
            <span>Rodando a: <strong>{{ stick.speed_mhz }} MHz</strong></span>
            <span v-if="stick.rated_speed_mhz && stick.rated_speed_mhz > stick.speed_mhz" class="xmp-tip">
              Suporta {{ stick.rated_speed_mhz }} MHz (ative EXPO/XMP)
            </span>
          </div>
        </div>
      </div>

      <div v-if="profile.ram.recommended_next_slot" class="next-slot-tip">
        <strong>Onde instalar a 2ª memória:</strong> {{ profile.ram.recommended_next_slot }}
      </div>

      <p class="hw-note">{{ profile.ram.status_note }}</p>
      <button class="btn btn-ghost" @click="emit('focus-category', 'ram')">
        Ver upgrades de RAM →
      </button>
    </article>

    <article class="card hw-card">
      <div class="hw-card-top">
        <div class="hw-title-group">
          <HardwareArt kind="gpu" size="sm" />
          <div>
            <h3>Placa de Vídeo</h3>
            <span class="sub-label">Processamento Gráfico</span>
          </div>
        </div>
        <span class="badge" :class="`badge-${profile.gpus[0]?.status || 'trocavel'}`">
          {{ statusLabel(profile.gpus[0]?.status || 'trocavel') }}
        </span>
      </div>

      <div v-for="(gpu, idx) in profile.gpus" :key="idx" class="gpu-entry">
        <div class="hw-main-value">{{ gpu.name }}</div>
        <div class="meta-row">
          <span>VRAM: {{ gpu.vram_gb }} GB</span>
          <span>Driver: {{ gpu.driver_version || 'N/A' }}</span>
          <span>{{ gpu.is_integrated ? 'Integrada' : 'Dedicada PCIe' }}</span>
        </div>
        <p class="hw-note">{{ gpu.status_note }}</p>
      </div>

      <button class="btn btn-ghost" @click="emit('focus-category', 'gpu')">
        Ver upgrades de GPU →
      </button>
    </article>

    <article class="card hw-card">
      <div class="hw-card-top">
        <div class="hw-title-group">
          <HardwareArt kind="cpu" size="sm" />
          <div>
            <h3>Processador</h3>
            <span class="sub-label">Socket {{ profile.cpu.socket }}</span>
          </div>
        </div>
        <span class="badge" :class="`badge-${profile.cpu.status}`">
          {{ statusLabel(profile.cpu.status) }}
        </span>
      </div>

      <div class="hw-main-value">{{ profile.cpu.name }}</div>
      <div class="meta-row">
        <span>{{ profile.cpu.cores }} núcleos / {{ profile.cpu.threads }} threads</span>
        <span v-if="profile.cpu.max_clock_mhz">{{ (profile.cpu.max_clock_mhz / 1000).toFixed(2) }} GHz</span>
      </div>

      <p class="hw-note">{{ profile.cpu.status_note }}</p>
      <button class="btn btn-ghost" @click="emit('focus-category', 'cpu')">
        Ver upgrades de CPU →
      </button>
    </article>

    <article class="card hw-card">
      <div class="hw-card-top">
        <div class="hw-title-group">
          <HardwareArt kind="storage" size="sm" />
          <div>
            <h3>Armazenamento</h3>
            <span class="sub-label">SSDs e Discos</span>
          </div>
        </div>
        <span class="badge" :class="`badge-${profile.storage.status}`">
          {{ statusLabel(profile.storage.status) }}
        </span>
      </div>

      <div class="hw-main-value">{{ formatStorageGb(profile.storage.total_gb) }} totais</div>
      <div class="drive-list">
        <div v-for="(d, idx) in profile.storage.drives" :key="idx" class="drive-card">
          <div class="drive-row">
            <div>
              <strong class="drive-model">{{ d.model }}</strong>
              <span class="drive-tier">{{ d.kind }} · {{ d.pcie_gen }} · {{ d.tier_label }}</span>
            </div>
            <strong>{{ formatStorageGb(d.capacity_gb) }}</strong>
          </div>

          <div class="perf-compare">
            <div class="perf-metric">
              <div class="perf-label-row">
                <span>Leitura: <strong>{{ d.read_mb_s.toLocaleString('pt-BR') }} MB/s</strong></span>
                <span class="ref-text">Ref.: {{ d.reference_read_mb_s.toLocaleString('pt-BR') }} MB/s</span>
              </div>
              <div class="perf-track">
                <div
                  class="perf-fill perf-read"
                  :style="{ width: `${Math.min(100, Math.round((d.read_mb_s / Math.max(1, d.reference_read_mb_s)) * 100))}%` }"
                />
              </div>
            </div>

            <div class="perf-metric">
              <div class="perf-label-row">
                <span>Escrita: <strong>{{ d.write_mb_s.toLocaleString('pt-BR') }} MB/s</strong></span>
                <span class="ref-text">Ref.: {{ d.reference_write_mb_s.toLocaleString('pt-BR') }} MB/s</span>
              </div>
              <div class="perf-track">
                <div
                  class="perf-fill perf-write"
                  :style="{ width: `${Math.min(100, Math.round((d.write_mb_s / Math.max(1, d.reference_write_mb_s)) * 100))}%` }"
                />
              </div>
            </div>
            <span class="ref-caption">Referência de comparação: {{ d.reference_label }}</span>
          </div>

          <div class="drive-pros-cons">
            <div v-if="d.strengths.length" class="mini-box ok">
              <strong>Pontos fortes</strong>
              <ul>
                <li v-for="(s, i) in d.strengths" :key="i">{{ s }}</li>
              </ul>
            </div>
            <div v-if="d.weaknesses.length" class="mini-box warn">
              <strong>Pontos fracos (Leitura / Escrita)</strong>
              <ul>
                <li v-for="(w, i) in d.weaknesses" :key="i">{{ w }}</li>
              </ul>
            </div>
          </div>
        </div>
      </div>

      <p class="hw-note">{{ profile.storage.status_note }}</p>
      <button class="btn btn-ghost" @click="emit('focus-category', 'storage')">
        Ver upgrades de SSD →
      </button>
    </article>

    <article class="card hw-card hw-card-wide">
      <div class="hw-card-top">
        <div class="hw-title-group">
          <HardwareArt kind="motherboard" size="sm" />
          <div>
            <h3>Placa-Mãe & Limites Físicos</h3>
            <span class="sub-label">{{ profile.motherboard.manufacturer }} {{ profile.motherboard.model }}</span>
          </div>
        </div>
        <span class="badge" :class="`badge-${profile.motherboard.status}`">
          {{ statusLabel(profile.motherboard.status) }}
        </span>
      </div>

      <div class="meta-row">
        <span>Socket: <strong>{{ profile.motherboard.socket }}</strong></span>
        <span>RAM: <strong>{{ profile.motherboard.memory_generation }} {{ profile.motherboard.memory_form_factor }}</strong></span>
        <span>Máx. RAM: <strong>{{ profile.motherboard.max_ram_gb }} GB</strong></span>
        <span>BIOS: <strong>{{ profile.motherboard.bios_version || 'N/A' }}</strong></span>
        <span>NVMe: <strong>{{ profile.motherboard.supports_nvme_likely ? 'Compatível (provável)' : 'Verificar manual' }}</strong></span>
      </div>
    </article>
  </section>
</template>

<style scoped>
.inventory-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 18px;
}

@media (max-width: 860px) {
  .inventory-grid {
    grid-template-columns: 1fr;
  }
}

.hw-card {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.hw-card-wide {
  grid-column: 1 / -1;
}

.hw-card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.hw-title-group {
  display: flex;
  align-items: center;
  gap: 12px;
}

.hw-title-group h3 {
  margin: 0;
  font-size: 16px;
}

.sub-label {
  font-size: 12px;
  color: var(--text-secondary);
}

.hw-main-value {
  font-size: 17px;
  font-weight: 700;
}

.muted {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-secondary);
}

.slot-visual {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(84px, 1fr));
  gap: 8px;
}

.slot-pill {
  padding: 9px 10px;
  border-radius: 12px;
  display: flex;
  flex-direction: column;
  align-items: center;
  font-size: 12px;
}

.slot-occupied {
  background: var(--emerald-soft);
  border: 1px solid rgba(52, 211, 153, 0.35);
  color: var(--emerald);
}

.slot-empty {
  background: rgba(255, 255, 255, 0.025);
  border: 1px dashed rgba(255, 255, 255, 0.2);
  color: var(--text-secondary);
}

.slot-target {
  background: var(--accent-soft);
  border: 1px dashed var(--accent);
  color: var(--accent);
}

.stick-details,
.drive-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  font-size: 12px;
  color: var(--text-secondary);
}

.stick-card {
  padding: 10px 12px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid var(--border-subtle);
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.stick-line {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.stick-line strong {
  color: var(--text-primary);
  font-size: 13px;
}

.stick-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 14px;
  font-size: 12px;
}

.stick-meta strong {
  color: var(--text-primary);
}

.xmp-tip {
  color: var(--amber);
  font-weight: 600;
}

.next-slot-tip {
  padding: 10px 12px;
  border-radius: 10px;
  background: var(--accent-soft);
  border: 1px solid rgba(56, 189, 248, 0.3);
  font-size: 12px;
  color: var(--text-primary);
}

.next-slot-tip strong {
  color: var(--accent);
}

.drive-card {
  padding: 12px;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid var(--border-subtle);
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.drive-row {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 10px;
}

.drive-model {
  display: block;
  color: var(--text-primary);
  font-size: 13px;
}

.drive-tier {
  display: block;
  font-size: 11px;
  color: var(--text-secondary);
}

.perf-compare {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 10px;
  border-radius: 10px;
  background: rgba(0, 0, 0, 0.22);
}

.perf-metric {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.perf-label-row {
  display: flex;
  justify-content: space-between;
  font-size: 11px;
}

.perf-label-row strong {
  color: var(--text-primary);
}

.ref-text {
  color: var(--text-muted);
}

.perf-track {
  height: 6px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.09);
  overflow: hidden;
}

.perf-fill {
  height: 100%;
  border-radius: 999px;
}

.perf-read {
  background: var(--accent);
}

.perf-write {
  background: var(--emerald);
}

.ref-caption {
  font-size: 10px;
  color: var(--text-muted);
}

.drive-pros-cons {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.mini-box {
  padding: 8px 10px;
  border-radius: 8px;
  font-size: 11px;
}

.mini-box.ok {
  background: var(--emerald-soft);
  border: 1px solid rgba(52, 211, 153, 0.22);
}

.mini-box.ok strong {
  color: var(--emerald);
}

.mini-box.warn {
  background: var(--amber-soft);
  border: 1px solid rgba(251, 191, 36, 0.24);
}

.mini-box.warn strong {
  color: var(--amber);
}

.mini-box ul {
  margin: 4px 0 0;
  padding-left: 16px;
  color: var(--text-primary);
}

.mini-box li {
  margin-bottom: 2px;
}

.stick-line code {
  color: var(--accent);
}

.meta-row {
  display: flex;
  flex-wrap: wrap;
  gap: 10px 18px;
  font-size: 13px;
  color: var(--text-secondary);
}

.meta-row strong {
  color: var(--text-primary);
}

.hw-note {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
}

.gpu-entry {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
</style>
