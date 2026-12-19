#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::{Duration, Instant};

use portscanner::ports;
use portscanner::scanner::{self, PortResult, ScanConfig};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScanRequest {
    host: String,
    ports: String,
    threads: u32,
    timeout: u64,
    banner: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanReport {
    host: String,
    address: String,
    scanned: usize,
    duration_ms: u128,
    open: Vec<PortResult>,
}

fn run_scan(request: ScanRequest) -> Result<ScanReport, String> {
    let host = request.host.trim().to_string();
    if host.is_empty() {
        return Err("Hôte manquant".to_string());
    }
    if !(1..=5000).contains(&request.threads) {
        return Err("Nombre de threads invalide (1 à 5000)".to_string());
    }
    if !(1..=60000).contains(&request.timeout) {
        return Err("Délai invalide (1 à 60000 ms)".to_string());
    }

    let ports = ports::parse_ports(&request.ports)?;
    let addr = scanner::resolve_host(&host)?;
    let config = ScanConfig {
        threads: request.threads as usize,
        timeout: Duration::from_millis(request.timeout),
        banner: request.banner,
    };

    let started = Instant::now();
    let open = scanner::scan(addr, &ports, &config);

    Ok(ScanReport {
        host,
        address: addr.ip().to_string(),
        scanned: ports.len(),
        duration_ms: started.elapsed().as_millis(),
        open,
    })
}

#[tauri::command]
async fn scan(request: ScanRequest) -> Result<ScanReport, String> {
    tauri::async_runtime::spawn_blocking(move || run_scan(request))
        .await
        .map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![scan])
        .run(tauri::generate_context!())
        .expect("Erreur au lancement de l'application Tauri");
}
