mod cli;
mod engine;
mod stats;
mod ui;

use anyhow::Result;
use clap::Parser;
use cli::Args;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use stats::Stats;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let (tx, mut rx) = mpsc::unbounded_channel();

    let duration = Duration::from_secs(args.duration);
    let url = args.url.clone();
    let concurrency = args.concurrency;

    let engine_handle = tokio::spawn(async move {
        engine::run_load_test(url, concurrency, duration, tx).await;
    });

    let mut terminal = ratatui::init();
    let mut stats = Stats::default();
    let start_time = Instant::now();

    loop {
        while let Ok(m) = rx.try_recv() {
            stats.record(m);
        }

        let elapsed = start_time.elapsed().as_secs_f64();
        let progress = ((elapsed / args.duration as f64) * 100.0).min(100.0) as u16;

        terminal.draw(|f| ui::render(f, &args, &stats, elapsed, progress))?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q')
                    || (key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL))
                {
                    break;
                }
            }
        }

        if engine_handle.is_finished() {
            while let Ok(m) = rx.try_recv() {
                stats.record(m);
            }
            break;
        }
    }

    ratatui::restore();

    let total_secs = start_time.elapsed().as_secs_f64().max(0.001);
    println!("\n=== LAPORAN AKHIR ZWLOAD ===");
    println!("Target        : {}", args.url);
    println!("Time         : {:.2}s", total_secs);
    println!("Total Request : {}", stats.total_requests);
    println!("Purata RPS     : {:.2} req/s", stats.total_requests as f64 / total_secs);
    println!("Avg Latency    : {:.2} ms", stats.avg_latency());
    println!(
        "Percentiles    : p50={}ms | p95={}ms | p99={}ms",
        stats.percentile(50.0),
        stats.percentile(95.0),
        stats.percentile(99.0)
    );
    println!(
        "Status         : 2xx={} | 3xx={} | 4xx={} | 5xx={} | Ralat={}",
        stats.status_2xx, stats.status_3xx, stats.status_4xx, stats.status_5xx, stats.errors
    );

    Ok(())
}
