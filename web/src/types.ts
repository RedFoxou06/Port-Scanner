export interface ScanRequest {
  host: string;
  ports: string;
  threads: number;
  timeout: number;
  banner: boolean;
}

export interface PortResult {
  port: number;
  service: string | null;
  banner: string | null;
}

export interface ScanReport {
  host: string;
  address: string;
  scanned: number;
  durationMs: number;
  open: PortResult[];
}
