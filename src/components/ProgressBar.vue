<script setup lang="ts">
import { computed } from 'vue';
import type { ScanProgress } from '../types';

const props = defineProps<{
  progress: ScanProgress | null;
  isScanning: boolean;
}>();

const percentage = computed(() => {
  if (!props.progress || props.progress.total === 0) return 0;
  return Math.round((props.progress.scanned / props.progress.total) * 100);
});
</script>

<template>
  <div class="progress-container">
    <div class="progress-info" v-if="isScanning && progress">
      <span>Scanning: {{ progress.current_ip }}</span>
      <span>{{ progress.scanned }} / {{ progress.total }} ({{ percentage }}%)</span>
    </div>
    <div class="progress-bar">
      <div
        class="progress-fill"
        :style="{ width: `${percentage}%` }"
        :class="{ scanning: isScanning }"
      ></div>
    </div>
    <div class="progress-stats" v-if="progress">
      <span>Open ports found: <strong>{{ progress.open_ports }}</strong></span>
    </div>
  </div>
</template>

<style scoped>
.progress-container {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.progress-info {
  display: flex;
  justify-content: space-between;
  font-size: 0.85rem;
  color: var(--text-secondary);
}

.progress-bar {
  height: 8px;
  background: var(--bg-progress-track);
  border-radius: 4px;
  overflow: hidden;
}

.progress-fill {
  height: 100%;
  background: var(--accent-color);
  border-radius: 4px;
  transition: width 0.3s ease;
}

.progress-fill.scanning {
  background: linear-gradient(
    90deg,
    var(--accent-color) 0%,
    var(--accent-color-light) 50%,
    var(--accent-color) 100%
  );
  background-size: 200% 100%;
  animation: shimmer 1.5s infinite;
}

@keyframes shimmer {
  0% {
    background-position: 200% 0;
  }
  100% {
    background-position: -200% 0;
  }
}

.progress-stats {
  font-size: 0.9rem;
  color: var(--text-secondary);
}

.progress-stats strong {
  color: var(--success-color);
}
</style>
