use crate::stats::RequestMetric;
use reqwest::Client;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

pub async fn run_load_test(
    url: String,
    concurrency: usize,
    duration: Duration,
    tx: mpsc::UnboundedSender<RequestMetric>,
) {
    let client = Client::builder()
        .pool_max_idle_per_host(concurrency)
        .timeout(Duration::from_secs(10))
        .build()
        .expect("Gagal bina HTTP client");

    let end_time = Instant::now() + duration;
    let mut handles = Vec::with_capacity(concurrency);

    for _ in 0..concurrency {
        let client = client.clone();
        let url = url.clone();
        let tx = tx.clone();

        handles.push(tokio::spawn(async move {
            while Instant::now() < end_time {
                let start = Instant::now();
                let metric = match client.get(&url).send().await {
                    Ok(resp) => {
                        let status = resp.status().as_u16();
                        let _ = resp.bytes().await; // pastikan connection keep-alive dikitar semula
                        RequestMetric {
                            status,
                            latency_ms: start.elapsed().as_millis() as u64,
                            is_error: false,
                        }
                    }
                    Err(_) => RequestMetric {
                        status: 0,
                        latency_ms: start.elapsed().as_millis() as u64,
                        is_error: true,
                    },
                };
                if tx.send(metric).is_err() {
                    break;
                }
            }
        }));
    }

    for handle in handles {
        let _ = handle.await;
    }
}
