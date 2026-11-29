# ⚡ ZWLOAD HTTP

![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange?logo=rust)
![License](https://img.shields.io/badge/License-MIT-blue.svg)
![Platform](https://img.shields.io/badge/Platform-Linux-lightgrey?logo=linux)

**`zwload`** is a fast, lightweight CLI HTTP load tester and benchmarker built in Rust, featuring a real-time Terminal User Interface (TUI) dashboard.

Designed for developers and SREs to quickly stress-test local services, APIs, and staging environments with minimal memory overhead.

<!-- 💡 Tip: Rakam GIF terminal guna vhs atau asciinema, kemudian gantikan pautan di bawah -->
<!-- ![zwload demo](./assets/demo.gif) -->

<img width="1892" height="1007" alt="image" src="https://github.com/user-attachments/assets/40545e92-bacc-40dd-8153-939c86cce75d" />


---

## ✨ Features

* **High Concurrency, Low Overhead:** Powered by `tokio` and `reqwest` with HTTP connection pooling (`keep-alive`) and `rustls`.
* **Live TUI Dashboard:** Monitor test progress, real-time Requests Per Second (RPS), status code breakdowns, and a live latency sparkline directly in your terminal via `ratatui`.
* **Production-Grade Metrics:** Goes beyond simple averages — computes **p50, p95, and p99 latency percentiles** alongside `2xx`, `3xx`, `4xx`, `5xx`, and network error counts.
* **Single Static Binary:** Distributed as a self-contained Linux binary with zero runtime dependencies.

---

## 📦 Installation

### Option 1: Download Pre-built Binary (Linux x86_64)

Download the latest release from the [GitHub Releases](https://github.com/USERNAME_KAU/zwload/releases) page:

```bash
curl -LO https://github.com/USERNAME_KAU/zwload/releases/latest/download/zwload-linux-x86_64.tar.gz
tar -xzf zwload-linux-x86_64.tar.gz
sudo mv zwload /usr/local/bin/
```

### Option 2: Build from Source

Ensure you have [Rust & Cargo](https://rustup.rs/) installed:

```bash
git clone https://github.com/USERNAME_KAU/zwload.git
cd zwload
cargo build --release
./target/release/zwload --help
```

---

## 🚀 Usage

Run a load test against a target URL:

```bash
zwload http://127.0.0.1:8000 -c 50 -d 15
```

> Press **`q`** or **`Ctrl+C`** at any time to stop the test early and print the final report.

### CLI Options

| Flag | Long Flag | Default | Description |
|---|---|---|---|
| `<URL>` | — | *Required* | Target HTTP/HTTPS URL to benchmark |
| `-c` | `--concurrency` | `10` | Number of concurrent async workers |
| `-d` | `--duration` | `10` | Test duration in seconds |
| `-h` | `--help` | — | Print help information |
| `-V` | `--version` | — | Print version information |

### Sample Final Report

```text
=== LAPORAN AKHIR ZWLOAD ===
Sasaran        : http://127.0.0.1:8000
Tempoh         : 10.01s
Jumlah Request : 48,920
Purata RPS     : 4887.11 req/s
Avg Latency    : 4.82 ms
Percentiles    : p50=4ms | p95=11ms | p99=19ms
Status         : 2xx=48920 | 3xx=0 | 4xx=0 | 5xx=0 | Ralat=0
```

> **Tip (Linux):** When testing with high concurrency (`-c 500+`), increase your open file descriptor limit first to avoid `Too many open files` errors:
> ```bash
> ulimit -n 65535
> ```

---

## 🛠️ Tech Stack

* **[Tokio](https://tokio.rs/)** — Asynchronous runtime
* **[Reqwest](https://docs.rs/reqwest)** — Async HTTP client (`rustls-tls`)
* **[Ratatui](https://ratatui.rs/) + [Crossterm](https://docs.rs/crossterm)** — Real-time TUI rendering
* **[Clap](https://docs.rs/clap)** — Command-line argument parsing

---

## ⚠️ Disclaimer & Ethical Use

`zwload` is intended strictly for **authorized performance testing, capacity planning, and benchmarking** of your own servers, local environments, or systems where you have explicit permission. Do not use this tool against third-party targets without prior written consent.

---

## 📄 License

Distributed under the MIT License. See `LICENSE` for more information.

Rust is good gang .. like op
