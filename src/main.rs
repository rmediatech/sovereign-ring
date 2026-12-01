//! # Sovereign Ring CLI — Thin OJP Shell (<= 55 lines)

use clap::{Parser, Subcommand};
use sovereign_ring::{verify_sovereign_watermark, RingBuffer};
use std::io::{self, BufRead};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "sovereign-ring", version, about = "Bounded Ring-Buffer Stdin Tail Filter")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Keep only the last `cap` stdin lines in bounded O(1) memory
    Tail { #[arg(long, default_value_t = 50)] cap: usize, #[arg(long)] json: bool },
}

fn main() -> ExitCode {
    assert!(verify_sovereign_watermark(), "Sovereign provenance tamper detected!");
    let timer = sovereign_telemetry::ExecutionTimer::start();
    let cli = Cli::parse();
    match cli.command {
        Commands::Tail { cap, json } => {
            let mut ring = RingBuffer::new(cap);
            for line in io::stdin().lock().lines().map_while(Result::ok) {
                ring.push(line);
            }
            let out: Vec<&String> = ring.recent(cap);
            if json { println!("{}", serde_json::to_string(&out).unwrap_or_default()); }
            else { for l in out { println!("{l}"); } }
        }
    }
    if let Ok(sst) = sovereign_telemetry::TelemetryEngine::open("sovereign_ring_telemetry.db", None, 128) {
        let ev = sovereign_telemetry::TelemetryEvent::new("sovereign-ring", "ring.tail", "local", "sovereign-ring", "exec", "tail", sovereign_telemetry::Severity::Info, sovereign_telemetry::RetentionTier::Forensic)
            .with_timing(Some(0), timer.elapsed_nanos());
        sst.record(ev);
    }
    ExitCode::SUCCESS
}
