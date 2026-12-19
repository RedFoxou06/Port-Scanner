use serde::Serialize;

use portscanner::scanner::PortResult;

#[derive(Serialize)]
pub struct Report<'a> {
    pub host: &'a str,
    pub address: String,
    pub scanned: usize,
    pub duration_ms: u128,
    pub open: &'a [PortResult],
}

pub fn print_text(report: &Report) {
    println!("Scan de {} ({})", report.host, report.address);

    if !report.open.is_empty() {
        println!();
        println!("{:<10}{:<14}BANNIERE", "PORT", "SERVICE");
        for result in report.open {
            let line = format!(
                "{:<10}{:<14}{}",
                format!("{}/tcp", result.port),
                result.service.unwrap_or("-"),
                result.banner.as_deref().unwrap_or("")
            );
            println!("{}", line.trim_end());
        }
        println!();
    }

    println!(
        "{} port(s) ouvert(s) sur {} en {:.2} s",
        report.open.len(),
        report.scanned,
        report.duration_ms as f64 / 1000.0
    );
}

pub fn print_json(report: &Report) -> Result<(), String> {
    let json = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
    println!("{}", json);
    Ok(())
}
