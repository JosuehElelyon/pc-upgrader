<script setup lang="ts">
import HardwareArt from './HardwareArt.vue'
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
          :class="n <= profile.ram.used_slots ? 'slot-occupied' : 'slot-empty'"
        >
          <template v-if="profile.ram.sticks[n - 1]">
            <strong>{{ profile.ram.sticks[n - 1].capacity_gb }} GB</strong>
            <span>{{ profile.ram.sticks[n - 1].slot }}</span>
          </template>
          <template v-else>
            <strong>LIVRE</strong>
            <span>Slot {{ n }}</span>
          </template>
        </div>
      </div>

      <div v-if="profile.ram.sticks.length" class="stick-details">
        <div v-for="(stick, idx) in profile.ram.sticks" :key="idx" class="stick-line">
          <span>{{ stick.slot }} · {{ stick.manufacturer }}</span>
          <code v-if="stick.part_number">{{ stick.part_number }}</code>
        </div>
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

      <div class="hw-main-value">{{ profile.storage.total_gb }} GB totais</div>
      <div class="drive-list">
        <div v-for="(d, idx) in profile.storage.drives" :key="idx" class="drive-row">
          <span>{{ d.model }}</span>
          <strong>{{ d.kind }} · {{ d.capacity_gb }} GB</strong>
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

.stick-details,
.drive-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 12px;
  color: var(--text-secondary);
}

.stick-line,
.drive-row {
  display: flex;
  justify-content: space-between;
  gap: 10px;
  padding: 8px 12px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.03);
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
