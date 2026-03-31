export interface Settings {
  concurrent_threads: number;
  port_number: number;
  ip_range: string;
  save_path: string;
}

export interface ScanResult {
  ip: string;
  port: number;
  is_open: boolean;
  scan_time_ms: number;
}

export interface ScanProgress {
  scanned: number;
  total: number;
  current_ip: string;
  open_ports: number;
}
