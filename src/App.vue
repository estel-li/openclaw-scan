<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import ScanForm from './components/ScanForm.vue';
import ProgressBar from './components/ProgressBar.vue';
import ResultTable from './components/ResultTable.vue';
import type { ScanResult, ScanProgress, Settings } from './types';

const ipRange = ref('192.168.1.0/24');
const portNumber = ref(18789);
const isScanning = ref(false);
const results = ref<ScanResult[]>([]);
const progress = ref<ScanProgress | null>(null);
const error = ref<string | null>(null);

let unlistenProgress: UnlistenFn | null = null;

onMounted(async () => {
  try {
    const settings: Settings = await invoke('get_settings');
    if (settings.ip_range) ipRange.value = settings.ip_range;
    if (settings.port_number) portNumber.value = settings.port_number;
  } catch (e) {
    console.error('Failed to load settings:', e);
  }

  unlistenProgress = await listen<ScanProgress>('scan-progress', (event) => {
    progress.value = event.payload;
  });
});

onUnmounted(() => {
  if (unlistenProgress) {
    unlistenProgress();
  }
});

async function startScan() {
  if (isScanning.value) return;

  error.value = null;
  results.value = [];
  isScanning.value = true;
  progress.value = null;

  try {
    const scanResults: ScanResult[] = await invoke('start_scan', {
      ipRange: ipRange.value,
      port: portNumber.value,
      concurrency: 100,
    });
    results.value = scanResults;

    await invoke('update_settings', {
      settings: {
        concurrent_threads: 100,
        port_number: portNumber.value,
        ip_range: ipRange.value,
        save_path: '',
      },
    });
  } catch (e) {
    error.value = String(e);
  } finally {
    isScanning.value = false;
  }
}

async function exportResults() {
  if (results.value.length === 0) return;

  try {
    const savePath: string = await invoke('get_default_save_path_cmd');
    const filePath: string = await invoke('export_results', {
      results: results.value,
      savePath,
    });
    alert(`Results exported to: ${filePath}`);
  } catch (e) {
    alert(`Export failed: ${e}`);
  }
}

function updateIpRange(value: string) {
  ipRange.value = value;
}

function updatePortNumber(value: number) {
  portNumber.value = value;
}
</script>

<template>
  <main class="container">
    <header class="app-header">
      <h1>OpenClaw Port Scanner</h1>
      <p class="subtitle">Fast TCP port scanning for network discovery</p>
    </header>

    <section class="scan-section">
      <ScanForm
        :ip-range="ipRange"
        :port-number="portNumber"
        :is-scanning="isScanning"
        @update:ip-range="updateIpRange"
        @update:port-number="updatePortNumber"
      />

      <div class="action-buttons">
        <button
          class="btn btn-primary"
          @click="startScan"
          :disabled="isScanning || !ipRange.trim()"
        >
          {{ isScanning ? 'Scanning...' : 'Start Scan' }}
        </button>
        <button
          class="btn btn-secondary"
          @click="exportResults"
          :disabled="results.length === 0"
        >
          Export Results
        </button>
      </div>
    </section>

    <section class="progress-section" v-if="isScanning || progress">
      <ProgressBar :progress="progress" :is-scanning="isScanning" />
    </section>

    <section class="error-section" v-if="error">
      <div class="error-message">{{ error }}</div>
    </section>

    <section class="results-section">
      <ResultTable :results="results" />
    </section>
  </main>
</template>

<style scoped>
.container {
  max-width: 1000px;
  margin: 0 auto;
  padding: 2rem;
}

.app-header {
  text-align: center;
  margin-bottom: 2.5rem;
}

.app-header h1 {
  font-size: 2rem;
  font-weight: 700;
  color: var(--text-primary);
  margin: 0 0 0.5rem 0;
}

.subtitle {
  color: var(--text-secondary);
  margin: 0;
  font-size: 1rem;
}

.scan-section {
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 12px;
  padding: 1.5rem;
  margin-bottom: 1.5rem;
}

.action-buttons {
  display: flex;
  gap: 1rem;
  margin-top: 1rem;
}

.btn {
  padding: 0.75rem 1.5rem;
  border-radius: 8px;
  font-size: 1rem;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.2s;
  border: none;
}

.btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.btn-primary {
  background: var(--accent-color);
  color: white;
}

.btn-primary:hover:not(:disabled) {
  background: var(--accent-color-hover, var(--accent-color));
}

.btn-secondary {
  background: var(--bg-input);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
}

.btn-secondary:hover:not(:disabled) {
  background: var(--border-color);
}

.progress-section {
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 12px;
  padding: 1.5rem;
  margin-bottom: 1.5rem;
}

.error-section {
  margin-bottom: 1.5rem;
}

.error-message {
  background: var(--error-bg, #fee2e2);
  color: var(--error-color, #dc2626);
  padding: 1rem;
  border-radius: 8px;
  border: 1px solid var(--error-border, #fecaca);
}

.results-section {
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 12px;
  padding: 1.5rem;
}
</style>

<style>
:root {
  font-family: Inter, system-ui, Avenir, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 1.5;
  font-weight: 400;

  color: #0f0f0f;
  background-color: #f6f6f6;

  --text-primary: #0f0f0f;
  --text-secondary: #6b7280;
  --text-muted: #9ca3af;
  --bg-secondary: #ffffff;
  --bg-input: #f9fafb;
  --border-color: #e5e7eb;
  --accent-color: #6366f1;
  --accent-color-light: #818cf8;
  --success-color: #10b981;
  --bg-progress-track: #e5e7eb;
}

@media (prefers-color-scheme: dark) {
  :root {
    color: #f9fafb;
    background-color: #1f1f1f;
    --text-primary: #f9fafb;
    --text-secondary: #9ca3af;
    --text-muted: #6b7280;
    --bg-secondary: #2f2f2f;
    --bg-input: #374151;
    --border-color: #4b5563;
    --accent-color: #6366f1;
    --accent-color-light: #818cf8;
    --success-color: #10b981;
    --bg-progress-track: #374151;
    --error-bg: #450a0a;
    --error-color: #fca5a5;
    --error-border: #7f1d1d;
  }
}

* {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

body {
  margin: 0;
  min-height: 100vh;
}

#app {
  min-height: 100vh;
  padding: 2rem 1rem;
}
</style>
