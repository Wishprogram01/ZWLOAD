use crate::cli::Args;
use crate::stats::Stats;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Gauge, Paragraph, Sparkline},
    Frame,
};

pub fn render(f: &mut Frame, args: &Args, stats: &Stats, elapsed_secs: f64, progress: u16) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Progress bar
            Constraint::Length(7), // Ringkasan metrik
            Constraint::Min(5),    // Graf latency
        ])
        .split(f.area());

    let gauge = Gauge::default()
        .block(
            Block::default()
                .title(format!(" KENCANG | Sasaran: {} (Tekan 'q' untuk henti) ", args.url))
                .borders(Borders::ALL),
        )
        .gauge_style(Style::default().fg(Color::Cyan))
        .percent(progress);
    f.render_widget(gauge, chunks[0]);

    let rps = if elapsed_secs > 0.0 {
        stats.total_requests as f64 / elapsed_secs
    } else {
        0.0
    };

    let info = format!(
        "Jumlah Request : {}   |   RPS Semasa : {:.1} req/s   |   Workers : {}\n\
         Purata Latency : {:.1} ms   |   p95 : {} ms   |   p99 : {} ms\n\
         Status Codes   : 2xx: {}  |  3xx: {}  |  4xx: {}  |  5xx: {}  |  Ralat: {}",
        stats.total_requests,
        rps,
        args.concurrency,
        stats.avg_latency(),
        stats.percentile(95.0),
        stats.percentile(99.0),
        stats.status_2xx,
        stats.status_3xx,
        stats.status_4xx,
        stats.status_5xx,
        stats.errors
    );

    let summary = Paragraph::new(info)
        .block(Block::default().title(" Statistik Langsung ").borders(Borders::ALL));
    f.render_widget(summary, chunks[1]);

    let spark_data: Vec<u64> = stats.recent_latencies.iter().copied().collect();
    let sparkline = Sparkline::default()
        .block(Block::default().title(" Graf Latency Terkini (ms) ").borders(Borders::ALL))
        .data(&spark_data)
        .style(Style::default().fg(Color::Green));
    f.render_widget(sparkline, chunks[2]);
}
