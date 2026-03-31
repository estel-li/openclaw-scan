<script setup lang="ts">

defineProps<{
  ipRange: string;
  portNumber: number;
  isScanning: boolean;
}>();

const emit = defineEmits<{
  (e: 'update:ipRange', value: string): void;
  (e: 'update:portNumber', value: number): void;
  (e: 'startScan'): void;
}>();

function updateIpRange(e: Event) {
  const target = e.target as HTMLInputElement;
  emit('update:ipRange', target.value);
}

function updatePort(e: Event) {
  const target = e.target as HTMLInputElement;
  emit('update:portNumber', parseInt(target.value) || 18789);
}
</script>

<template>
  <div class="scan-form">
    <div class="form-group">
      <label for="ip-range">IP Range</label>
      <input
        id="ip-range"
        type="text"
        :value="ipRange"
        @input="updateIpRange"
        placeholder="192.168.1.0/24 or 192.168.1.1-254"
        :disabled="isScanning"
      />
      <span class="hint">CIDR notation (192.168.1.0/24) or range (192.168.1.1-254)</span>
    </div>

    <div class="form-group">
      <label for="port">Port</label>
      <input
        id="port"
        type="number"
        :value="portNumber"
        @input="updatePort"
        placeholder="18789"
        min="1"
        max="65535"
        :disabled="isScanning"
      />
    </div>
  </div>
</template>

<style scoped>
.scan-form {
  display: flex;
  gap: 1.5rem;
  flex-wrap: wrap;
  align-items: flex-end;
}

.form-group {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  flex: 1;
  min-width: 200px;
}

label {
  font-weight: 600;
  font-size: 0.9rem;
  color: var(--text-secondary);
}

input {
  padding: 0.6em 1em;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  font-size: 1rem;
  background: var(--bg-input);
  color: var(--text-primary);
  transition: border-color 0.2s;
}

input:focus {
  outline: none;
  border-color: var(--accent-color);
}

input:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.hint {
  font-size: 0.75rem;
  color: var(--text-muted);
}
</style>
