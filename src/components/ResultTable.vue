<script setup lang="ts">
import type { ScanResult } from '../types';

defineProps<{
  results: ScanResult[];
}>();

const openResults = (results: ScanResult[]) => results.filter(r => r.is_open);
</script>

<template>
  <div class="result-table">
    <div class="table-header">
      <h3>Scan Results</h3>
      <span class="count">{{ openResults(results).length }} open ports</span>
    </div>

    <div class="table-container">
      <table v-if="openResults(results).length > 0">
        <thead>
          <tr>
            <th>IP Address</th>
            <th>Port</th>
            <th>Status</th>
            <th>Scan Time</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="result in openResults(results)" :key="result.ip + '-' + result.port">
            <td class="ip">{{ result.ip }}</td>
            <td class="port">{{ result.port }}</td>
            <td class="status open">OPEN</td>
            <td class="time">{{ result.scan_time_ms }}ms</td>
          </tr>
        </tbody>
      </table>
      <div v-else class="no-results">
        No open ports found
      </div>
    </div>
  </div>
</template>

<style scoped>
.result-table {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  flex: 1;
  min-height: 0;
}

.table-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.table-header h3 {
  margin: 0;
  font-size: 1.1rem;
}

.count {
  font-size: 0.9rem;
  color: var(--text-secondary);
}

.table-container {
  flex: 1;
  overflow: auto;
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

table {
  width: 100%;
  border-collapse: collapse;
}

thead {
  position: sticky;
  top: 0;
  background: var(--bg-secondary);
}

th {
  text-align: left;
  padding: 0.75rem 1rem;
  font-weight: 600;
  font-size: 0.85rem;
  color: var(--text-secondary);
  border-bottom: 1px solid var(--border-color);
}

td {
  padding: 0.75rem 1rem;
  border-bottom: 1px solid var(--border-color);
}

tr:last-child td {
  border-bottom: none;
}

.ip {
  font-family: monospace;
  font-weight: 500;
}

.port {
  font-family: monospace;
}

.status.open {
  color: var(--success-color);
  font-weight: 600;
}

.time {
  color: var(--text-muted);
  font-size: 0.85rem;
}

.no-results {
  padding: 2rem;
  text-align: center;
  color: var(--text-muted);
}
</style>
