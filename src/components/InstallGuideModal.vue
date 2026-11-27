<script setup lang="ts">
import { reactive } from 'vue'
import type { InstallGuide } from '../types/hardware'

defineProps<{
  guide: InstallGuide
}>()

const emit = defineEmits<{
  (e: 'close'): void
}>()

const doneSteps = reactive<Record<number, boolean>>({})

const toggleStep = (num: number) => {
  doneSteps[num] = !doneSteps[num]
}
</script>

<template>
  <div class="modal-backdrop" @click.self="emit('close')">
    <div class="modal-box">
      <div class="modal-head">
        <div>
          <h2>{{ guide.title }}</h2>
          <div class="guide-meta">
            <span>Dificuldade: <strong>{{ guide.difficulty }}</strong></span>
            <span>Tempo estimado: <strong>{{ guide.estimated_time }}</strong></span>
          </div>
        </div>
        <button class="btn btn-ghost" @click="emit('close')">Fechar ✕</button>
      </div>

      <div class="guide-block warn-block">
        <h3>Cuidados obrigatórios antes de começar</h3>
        <ul>
          <li v-for="(w, idx) in guide.safety_warnings" :key="idx">{{ w }}</li>
        </ul>
      </div>

      <div class="guide-block tools-block">
        <h3>Ferramentas necessárias</h3>
        <ul>
          <li v-for="(t, idx) in guide.tools_needed" :key="idx">{{ t }}</li>
        </ul>
      </div>

      <div class="steps-wrap">
        <h3>Passo a passo (clique para marcar como concluído)</h3>
        <div
          v-for="step in guide.steps"
          :key="step.number"
          class="step-item"
          :class="{ done: doneSteps[step.number] }"
          @click="toggleStep(step.number)"
        >
          <div class="step-num">{{ doneSteps[step.number] ? '✓' : step.number }}</div>
          <div>
            <strong>{{ step.title }}</strong>
            <p>{{ step.detail }}</p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.modal-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
  margin-bottom: 18px;
}

.modal-head h2 {
  margin: 0 0 6px;
  font-size: 20px;
  color: var(--text-primary);
}

.guide-meta {
  display: flex;
  gap: 16px;
  font-size: 13px;
  color: var(--text-secondary);
}

.guide-block {
  padding: 14px 16px;
  border-radius: 12px;
  margin-bottom: 14px;
}

.guide-block h3 {
  margin: 0 0 8px;
  font-size: 13px;
  text-transform: uppercase;
  letter-spacing: 0.5px;
}

.guide-block ul {
  margin: 0;
  padding-left: 18px;
  font-size: 13px;
}

.guide-block li {
  margin-bottom: 5px;
}

.warn-block {
  background: var(--rose-soft);
  border: 1px solid rgba(255, 77, 109, 0.35);
}

.warn-block h3 {
  color: var(--rose);
}

.tools-block {
  background: var(--accent-soft);
  border: 1px solid rgba(56, 189, 248, 0.3);
}

.tools-block h3 {
  color: var(--accent);
}

.steps-wrap h3 {
  margin: 0 0 12px;
  font-size: 14px;
  color: var(--emerald);
}

.step-item {
  display: flex;
  gap: 14px;
  padding: 12px 14px;
  border-radius: 12px;
  background: rgba(6, 10, 20, 0.65);
  border: 1px solid var(--border-subtle);
  margin-bottom: 10px;
  cursor: pointer;
  transition: all 0.16s ease;
}

.step-item:hover {
  border-color: var(--accent);
}

.step-item.done {
  border-color: var(--emerald);
  background: var(--emerald-soft);
}

.step-num {
  width: 28px;
  height: 28px;
  border-radius: 50%;
  background: var(--accent-soft);
  border: 1px solid var(--accent);
  color: var(--accent);
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 800;
  flex-shrink: 0;
}

.step-item.done .step-num {
  background: var(--emerald);
  border-color: var(--emerald);
  color: #06130b;
}

.step-item p {
  margin: 4px 0 0;
  font-size: 13px;
  color: var(--text-secondary);
}
</style>
