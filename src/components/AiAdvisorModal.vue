<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { askAiAdvisor, getAiConfig, saveAiConfig } from '../services/tauriBridge'
import type { HardwareProfile } from '../types/hardware'

const props = defineProps<{
  profile: HardwareProfile
}>()

const emit = defineEmits<{
  (e: 'close'): void
}>()

const provider = ref('gemini')
const apiKey = ref('')
const hasKey = ref(false)
const saving = ref(false)
const asking = ref(false)
const question = ref('Qual o melhor upgrade custo-benefício até R$ 1.000 para o meu PC atual?')
const answer = ref('')
const errorMsg = ref('')

onMounted(async () => {
  const cfg = await getAiConfig()
  provider.value = cfg.provider
  hasKey.value = cfg.has_key
})

async function handleSaveKey() {
  saving.value = true
  errorMsg.value = ''
  try {
    const res = await saveAiConfig(provider.value, apiKey.value)
    hasKey.value = res.has_key
    apiKey.value = ''
  } catch (err) {
    errorMsg.value = String(err)
  } finally {
    saving.value = false
  }
}

async function handleAsk() {
  if (!question.value.trim()) return
  asking.value = true
  errorMsg.value = ''
  answer.value = ''
  try {
    answer.value = await askAiAdvisor(props.profile, question.value)
  } catch (err) {
    errorMsg.value = String(err)
  } finally {
    asking.value = false
  }
}
</script>

<template>
  <div class="modal-backdrop" @click.self="emit('close')">
    <div class="modal-box">
      <div class="modal-head">
        <div>
          <h2>Consultor IA de Hardware</h2>
          <p class="sub">Análise personalizada usando exatamente as peças detectadas no seu PC.</p>
        </div>
        <button class="btn btn-ghost" @click="emit('close')">Fechar ✕</button>
      </div>

      <div class="config-card">
        <div class="config-row">
          <select v-model="provider" class="field">
            <option value="gemini">Google Gemini (gemini-2.0-flash)</option>
            <option value="openai">OpenAI (gpt-4o-mini)</option>
          </select>
          <input
            v-model="apiKey"
            type="password"
            class="field"
            :placeholder="hasKey ? 'Chave salva no cofre (digite para trocar)' : 'Cole sua chave API aqui'"
          />
          <button class="btn btn-primary" :disabled="saving" @click="handleSaveKey">
            {{ saving ? 'Salvando...' : 'Salvar Chave' }}
          </button>
        </div>
        <span class="key-status">
          {{ hasKey ? 'Chave API configurada com segurança no Windows Credential Manager.' : 'Opcional: informe uma chave API para ativar consultas por IA.' }}
        </span>
      </div>

      <div class="ask-area">
        <textarea
          v-model="question"
          rows="3"
          class="field textarea"
          placeholder="Pergunte sobre compatibilidade, orçamento ou jogos..."
        />
        <button class="btn btn-emerald" :disabled="asking" @click="handleAsk">
          {{ asking ? 'Analisando seu hardware...' : 'Perguntar ao Consultor IA' }}
        </button>
      </div>

      <p v-if="errorMsg" class="err-msg">{{ errorMsg }}</p>
      <div v-if="answer" class="ai-answer">{{ answer }}</div>
    </div>
  </div>
</template>

<style scoped>
.modal-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  margin-bottom: 16px;
}

.modal-head h2 {
  margin: 0;
  color: var(--text-primary);
}

.sub {
  margin: 4px 0 0;
  font-size: 13px;
  color: var(--text-secondary);
}

.config-card {
  padding: 14px;
  border-radius: 12px;
  background: rgba(6, 10, 20, 0.7);
  border: 1px solid var(--border-subtle);
  margin-bottom: 16px;
}

.config-row {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.field {
  flex: 1;
  min-width: 180px;
  padding: 9px 12px;
  border-radius: 8px;
  border: 1px solid var(--border-subtle);
  background: var(--bg-panel-elevated);
  color: var(--text-primary);
  font-size: 13px;
}

.textarea {
  width: 100%;
  resize: vertical;
  margin-bottom: 10px;
}

.key-status {
  display: block;
  margin-top: 8px;
  font-size: 12px;
  color: var(--emerald);
}

.ask-area {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
}

.err-msg {
  color: var(--rose);
  font-size: 13px;
}

.ai-answer {
  margin-top: 14px;
  padding: 14px 16px;
  border-radius: 12px;
  background: rgba(56, 239, 125, 0.08);
  border: 1px solid rgba(56, 239, 125, 0.35);
  white-space: pre-wrap;
  font-size: 14px;
  line-height: 1.6;
}
</style>
