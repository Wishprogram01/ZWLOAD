use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct RequestMetric {
    pub status: u16,
    pub latency_ms: u64,
    pub is_error: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub total_requests: u64,
    pub status_2xx: u64,
    pub status_3xx: u64,
    pub status_4xx: u64,
    pub status_5xx: u64,
    pub errors: u64,
    pub latencies: Vec<u64>,
    pub recent_latencies: VecDeque<u64>,
}

impl Stats {
    pub fn record(&mut self, m: RequestMetric) {
        self.total_requests += 1;
        if m.is_error {
            self.errors += 1;
        } else {
            match m.status {
                200..=299 => self.status_2xx += 1,
                300..=399 => self.status_3xx += 1,
                400..=499 => self.status_4xx += 1,
                500..=599 => self.status_5xx += 1,
                _ => {}
            }
        }
        self.latencies.push(m.latency_ms);
        if self.recent_latencies.len() >= 60 {
            self.recent_latencies.pop_front();
        }
        self.recent_latencies.push_back(m.latency_ms);
    }

    pub fn percentile(&self, p: f64) -> u64 {
        if self.latencies.is_empty() {
            return 0;
        }
        let mut sorted = self.latencies.clone();
        sorted.sort_unstable();
        let idx = ((p / 100.0) * (sorted.len() as f64 - 1.0)).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    pub fn avg_latency(&self) -> f64 {
        if self.latencies.is_empty() {
            return 0.0;
        }
        let sum: u64 = self.latencies.iter().sum();
        sum as f64 / self.latencies.len() as f64
    }
}
