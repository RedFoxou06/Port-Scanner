import { invoke } from "@tauri-apps/api/core";
import type { ScanReport, ScanRequest } from "./types";

export function scan(request: ScanRequest): Promise<ScanReport> {
  return invoke<ScanReport>("scan", { request });
}
