<script setup lang="ts">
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
      <div class="hw-card-head">
        <h3>Memória RAM</h3>
        <span class="badge" :class="`badge-${profile.ram.status}`">
          {{ statusLabel(profile.ram.status) }}
        </span>
      </div>

      <div class="hw-main-value">
        {{ profile.ram.total_gb }} GB {{ profile.ram.generation }}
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
          <span>{{ stick.slot }}: {{ stick.manufacturer }}</span>
          <code v-if="stick.part_number">{{ stick.part_number }}</code>
        </div>
      </div>

      <p class="hw-note">{{ profile.ram.status_note }}</p>
      <button class="btn btn-ghost" @click="emit('focus-category', 'ram')">
        Ver upgrades de RAM
      </button>
    </article>

    <article class="card hw-card">
      <div class="hw-card-head">
        <h3>Placa de Vídeo (GPU)</h3>
        <span class="badge" :class="`badge-${profile.gpus[0]?.status || 'trocavel'}`">
          {{ statusLabel(profile.gpus[0]?.status || 'trocavel') }}
        </span>
      </div>

      <div v-for="(gpu, idx) in profile.gpus" :key="idx" class="gpu-entry">
        <div class="hw-main-value">{{ gpu.name }}</div>
        <div class="meta-row">
          <span>VRAM: {{ gpu.vram_gb }} GB</span>
          <span>Driver: {{ gpu.driver_version || 'N/A' }}</span>
          <span>{{ gpu.is_integrated ? 'Vídeo Integrado' : 'Dedicada PCIe' }}</span>
        </div>
        <p class="hw-note">{{ gpu.status_note }}</p>
      </div>

      <button class="btn btn-ghost" @click="emit('focus-category', 'gpu')">
        Ver upgrades de GPU
      </button>
    </article>

    <article class="card hw-card">
      <div class="hw-card-head">
        <h3>Processador (CPU)</h3>
        <span class="badge" :class="`badge-${profile.cpu.status}`">
          {{ statusLabel(profile.cpu.status) }}
        </span>
      </div>

      <div class="hw-main-value">{{ profile.cpu.name }}</div>
      <div class="meta-row">
        <span>Socket: {{ profile.cpu.socket }}</span>
        <span>{{ profile.cpu.cores }} núcleos / {{ profile.cpu.threads }} threads</span>
        <span v-if="profile.cpu.max_clock_mhz">{{ (profile.cpu.max_clock_mhz / 1000).toFixed(2) }} GHz</span>
      </div>

      <p class="hw-note">{{ profile.cpu.status_note }}</p>
      <button class="btn btn-ghost" @click="emit('focus-category', 'cpu')">
        Ver upgrades de CPU
      </button>
    </article>

    <article class="card hw-card">
      <div class="hw-card-head">
        <h3>Armazenamento (SSD / HD)</h3>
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
        Ver upgrades de SSD
      </button>
    </article>

    <article class="card hw-card hw-card-wide">
      <div class="hw-card-head">
        <h3>Placa-Mãe & Limites Físicos</h3>
        <span class="badge" :class="`badge-${profile.motherboard.status}`">
          {{ statusLabel(profile.motherboard.status) }}
        </span>
      </div>

      <div class="hw-main-value">
        {{ profile.motherboard.manufacturer }} {{ profile.motherboard.model }}
      </div>
      <div class="meta-row">
        <span>Socket: {{ profile.motherboard.socket }}</span>
        <span>RAM: {{ profile.motherboard.memory_generation }} {{ profile.motherboard.memory_form_factor }}</span>
        <span>Máx. RAM: {{ profile.motherboard.max_ram_gb }} GB</span>
        <span>BIOS: {{ profile.motherboard.bios_version || 'N/A' }}</span>
        <span>Suporte NVMe: {{ profile.motherboard.supports_nvme_likely ? 'Sim (provável)' : 'Verificar manual' }}</span>
      </div>
    </article>
  </section>
</template>

<style scoped>
.inventory-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
}

@media (max-width: 860px) {
  .inventory-grid {
    grid-template-columns: 1fr;
  }
}

.hw-card {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.hw-card-wide {
  grid-column: 1 / -1;
}

.hw-card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.hw-card-head h3 {
  margin: 0;
  font-size: 16px;
  color: var(--cyan);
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
  padding: 8px 10px;
  border-radius: 10px;
  display: flex;
  flex-direction: column;
  align-items: center;
  font-size: 12px;
}

.slot-occupied {
  background: var(--emerald-soft);
  border: 1px solid rgba(56, 239, 125, 0.45);
  color: var(--emerald);
}

.slot-empty {
  background: rgba(152, 174, 200, 0.08);
  border: 1px dashed rgba(152, 174, 200, 0.4);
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
  padding: 6px 10px;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.03);
}

.stick-line code {
  color: var(--cyan);
}

.meta-row {
  display: flex;
  flex-wrap: wrap;
  gap: 10px 16px;
  font-size: 13px;
  color: var(--text-secondary);
}

.hw-note {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
}

.gpu-entry {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
</style>
