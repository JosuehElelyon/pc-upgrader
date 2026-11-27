<script setup lang="ts">
import type { ComponentCategory } from '../types/hardware'

defineProps<{
  kind: ComponentCategory
  active?: boolean
  size?: 'sm' | 'md' | 'lg'
}>()
</script>

<template>
  <div class="art-wrap" :class="[`art-${size || 'md'}`, { 'art-active': active }]">
    <svg v-if="kind === 'ram'" viewBox="0 0 120 68" class="art-svg" aria-hidden="true">
      <defs>
        <linearGradient id="ramBody" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stop-color="#1e293b" />
          <stop offset="100%" stop-color="#0f172a" />
        </linearGradient>
      </defs>
      <rect x="6" y="14" width="108" height="36" rx="5" fill="url(#ramBody)" stroke="#38bdf8" stroke-opacity="0.55" stroke-width="1.5" />
      <rect x="10" y="10" width="100" height="5" rx="2" fill="#38bdf8" fill-opacity="0.7" />
      <rect x="14" y="23" width="14" height="16" rx="2" fill="#38bdf8" fill-opacity="0.22" stroke="#38bdf8" stroke-opacity="0.6" />
      <rect x="33" y="23" width="14" height="16" rx="2" fill="#38bdf8" fill-opacity="0.22" stroke="#38bdf8" stroke-opacity="0.6" />
      <rect x="52" y="23" width="14" height="16" rx="2" fill="#38bdf8" fill-opacity="0.22" stroke="#38bdf8" stroke-opacity="0.6" />
      <rect x="71" y="23" width="14" height="16" rx="2" fill="#38bdf8" fill-opacity="0.22" stroke="#38bdf8" stroke-opacity="0.6" />
      <rect x="90" y="23" width="14" height="16" rx="2" fill="#38bdf8" fill-opacity="0.22" stroke="#38bdf8" stroke-opacity="0.6" />
      <rect x="14" y="50" width="38" height="5" rx="1" fill="#eab308" fill-opacity="0.8" />
      <rect x="60" y="50" width="46" height="5" rx="1" fill="#eab308" fill-opacity="0.8" />
    </svg>

    <svg v-else-if="kind === 'gpu'" viewBox="0 0 120 68" class="art-svg" aria-hidden="true">
      <defs>
        <linearGradient id="gpuBody" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stop-color="#1e1b4b" />
          <stop offset="100%" stop-color="#0f172a" />
        </linearGradient>
      </defs>
      <rect x="8" y="12" width="104" height="40" rx="7" fill="url(#gpuBody)" stroke="#a78bfa" stroke-opacity="0.6" stroke-width="1.5" />
      <line x1="8" y1="18" x2="112" y2="18" stroke="#a78bfa" stroke-opacity="0.3" />
      <g :class="{ 'spin-fan': active }" style="transform-origin: 38px 34px">
        <circle cx="38" cy="34" r="13" fill="#0b0e14" stroke="#a78bfa" stroke-width="1.5" />
        <circle cx="38" cy="34" r="4" fill="#a78bfa" fill-opacity="0.65" />
        <line x1="38" y1="22" x2="38" y2="46" stroke="#a78bfa" stroke-opacity="0.55" stroke-width="1.4" />
        <line x1="26" y1="34" x2="50" y2="34" stroke="#a78bfa" stroke-opacity="0.55" stroke-width="1.4" />
      </g>
      <g :class="{ 'spin-fan': active }" style="transform-origin: 82px 34px">
        <circle cx="82" cy="34" r="13" fill="#0b0e14" stroke="#a78bfa" stroke-width="1.5" />
        <circle cx="82" cy="34" r="4" fill="#a78bfa" fill-opacity="0.65" />
        <line x1="82" y1="22" x2="82" y2="46" stroke="#a78bfa" stroke-opacity="0.55" stroke-width="1.4" />
        <line x1="70" y1="34" x2="94" y2="34" stroke="#a78bfa" stroke-opacity="0.55" stroke-width="1.4" />
      </g>
      <rect x="24" y="52" width="52" height="5" rx="1" fill="#eab308" fill-opacity="0.8" />
    </svg>

    <svg v-else-if="kind === 'cpu'" viewBox="0 0 120 68" class="art-svg" aria-hidden="true">
      <rect x="30" y="6" width="60" height="56" rx="8" fill="#0f172a" stroke="#34d399" stroke-opacity="0.65" stroke-width="1.5" />
      <rect x="40" y="15" width="40" height="38" rx="5" fill="#1e293b" stroke="#34d399" stroke-opacity="0.45" />
      <rect x="49" y="24" width="22" height="20" rx="3" fill="#34d399" fill-opacity="0.28" stroke="#34d399" />
      <polygon points="34,54 40,54 34,48" fill="#eab308" />
      <line x1="22" y1="20" x2="30" y2="20" stroke="#34d399" stroke-opacity="0.45" stroke-width="2" />
      <line x1="22" y1="34" x2="30" y2="34" stroke="#34d399" stroke-opacity="0.45" stroke-width="2" />
      <line x1="22" y1="48" x2="30" y2="48" stroke="#34d399" stroke-opacity="0.45" stroke-width="2" />
      <line x1="90" y1="20" x2="98" y2="20" stroke="#34d399" stroke-opacity="0.45" stroke-width="2" />
      <line x1="90" y1="34" x2="98" y2="34" stroke="#34d399" stroke-opacity="0.45" stroke-width="2" />
      <line x1="90" y1="48" x2="98" y2="48" stroke="#34d399" stroke-opacity="0.45" stroke-width="2" />
    </svg>

    <svg v-else-if="kind === 'storage'" viewBox="0 0 120 68" class="art-svg" aria-hidden="true">
      <rect x="10" y="18" width="96" height="32" rx="4" fill="#0f172a" stroke="#fbbf24" stroke-opacity="0.6" stroke-width="1.5" />
      <rect x="20" y="25" width="22" height="18" rx="2" fill="#fbbf24" fill-opacity="0.22" stroke="#fbbf24" stroke-opacity="0.55" />
      <rect x="48" y="25" width="22" height="18" rx="2" fill="#fbbf24" fill-opacity="0.22" stroke="#fbbf24" stroke-opacity="0.55" />
      <rect x="76" y="26" width="16" height="16" rx="2" fill="#38bdf8" fill-opacity="0.2" stroke="#38bdf8" stroke-opacity="0.55" />
      <rect x="106" y="22" width="6" height="24" rx="1" fill="#eab308" fill-opacity="0.85" />
      <circle cx="14" cy="34" r="2.5" fill="#94a3b8" />
    </svg>

    <svg v-else viewBox="0 0 120 68" class="art-svg" aria-hidden="true">
      <rect x="18" y="6" width="84" height="56" rx="6" fill="#0f172a" stroke="#94a3b8" stroke-opacity="0.45" stroke-width="1.5" />
      <rect x="28" y="14" width="24" height="22" rx="3" fill="#1e293b" stroke="#38bdf8" stroke-opacity="0.65" />
      <rect x="60" y="12" width="5" height="26" rx="1" fill="#34d399" fill-opacity="0.7" />
      <rect x="68" y="12" width="5" height="26" rx="1" fill="#475569" />
      <rect x="76" y="12" width="5" height="26" rx="1" fill="#475569" />
      <rect x="84" y="12" width="5" height="26" rx="1" fill="#475569" />
      <rect x="28" y="44" width="52" height="6" rx="2" fill="#a78bfa" fill-opacity="0.5" />
      <rect x="28" y="53" width="34" height="4" rx="1.5" fill="#fbbf24" fill-opacity="0.5" />
    </svg>
  </div>
</template>

<style scoped>
.art-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 14px;
  background: rgba(255, 255, 255, 0.025);
  border: 1px solid rgba(255, 255, 255, 0.07);
  transition: border-color 0.2s ease, background 0.2s ease;
}

.art-sm {
  width: 68px;
  height: 44px;
  padding: 4px;
}

.art-md {
  width: 100px;
  height: 60px;
  padding: 6px;
}

.art-lg {
  width: 120px;
  height: 70px;
  padding: 6px;
}

.art-active {
  border-color: rgba(56, 189, 248, 0.6);
  background: rgba(56, 189, 248, 0.08);
  box-shadow: 0 0 24px rgba(56, 189, 248, 0.16);
}

.art-svg {
  width: 100%;
  height: 100%;
  display: block;
}

.spin-fan {
  animation: spinSlow 2.4s linear infinite;
}

@keyframes spinSlow {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}
</style>
