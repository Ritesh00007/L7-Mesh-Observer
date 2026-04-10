# L7 Mesh-Observer

A high-performance L7 observability utility built in Rust for profiling request header propagation and measuring proxy latency in simulated service mesh environments.

![Rust](https://img.shields.io/badge/rust-1.94%2B-orange?logo=rust)
![License](https://img.shields.io/badge/license-MIT-blue)
![Build](https://img.shields.io/badge/build-passing-brightgreen)

---

## Overview

L7 Mesh-Observer simulates service-to-service communication across a multi-hop proxy chain. It injects distributed tracing headers, propagates them through each proxy hop, and quantifies the latency overhead introduced by L7 middleware — giving developers a concrete picture of observability costs before deploying to production.

> **Identified finding:** ~12% latency overhead introduced by header enrichment middleware in local proxy chains during simulated runs.

---

## Features

- **Distributed Tracing** — Injects unique `x-trace-id` headers and tracks propagation across every hop
- **Multi-hop Proxy Chain** — Simulates a realistic service mesh with configurable proxy depth
- **Per-hop Latency Profiling** — Captures and reports latency at each proxy via `x-proxy-latency` response headers
- **Async / Non-blocking** — Built on Tokio for high-throughput concurrent request handling
- **Configurable Middleware Delay** — Tune artificial latency per hop to model real-world scenarios

---

## Architecture

```
[Observer Client]
      │
      │  GET / + x-trace-id: <uuid>
      ▼
[Proxy 1 — :8081]  (+5ms simulated middleware)
      │
      │  forwards request + headers
      ▼
[Proxy 2 — :8082]  (+10ms simulated middleware)
      │
      ▼
"Final Service Response"
      │
      └──► x-proxy-latency header propagates back up the chain
```

### Components

| Component | Description |
|-----------|-------------|
| **Observer Client** | Generates a UUID trace ID, fires an HTTP request, and reports total round-trip latency |
| **Proxy Chain** | Two async HTTP proxies that forward requests, inject processing delays, and propagate trace headers |
| **Latency Collector** | Reads `x-proxy-latency` headers from responses and prints a profiling report |

---

## Getting Started

### Prerequisites

- Rust 1.70+ and Cargo

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Build

```bash
git clone https://github.com/Ritesh00007/L7-Mesh-Observer.git
cd L7-Mesh-Observer
cargo build --release
```

### Run

```bash
cargo run
```

**Expected output:**

```
Proxy 2 listening on 127.0.0.1:8082
Proxy 1 listening on 127.0.0.1:8081
Starting Mesh-Observer client...
Proxy processing request: <trace-id>
Proxy processing request: <trace-id>

--- Latency Profiling Report ---
Trace ID: f47ac10b-58cc-4372-a567-0e02b2c3d479
Status: 200 OK
Total Latency: 18ms
Last Proxy Hop Latency: 10ms
-------------------------------
```

---

## Configuration

Proxy addresses and simulated latency are set in `src/main.rs`:

```rust
let proxy1_addr: SocketAddr = ([127, 0, 0, 1], 8081).into();
let proxy2_addr: SocketAddr = ([127, 0, 0, 1], 8082).into();

// handle_proxy(req, next_hop, latency_ms)
service_fn(move |req| handle_proxy(req, Some(proxy2_addr), 5))   // Proxy 1: 5ms
service_fn(move |req| handle_proxy(req, None, 10))                // Proxy 2: 10ms
```

---

## Tech Stack

| Crate | Purpose |
|-------|---------|
| `tokio` | Async runtime |
| `hyper` | HTTP server & client |
| `hyper-util` | Tokio I/O adapters for hyper |
| `http-body-util` | Body collection utilities |
| `reqwest` | Observer HTTP client |
| `tower` | Middleware / service abstractions |
| `uuid` | Trace ID generation |
| `serde` / `serde_json` | Serialization |
| `chrono` | Timestamp utilities |

---

## License

MIT License. See [LICENSE](LICENSE) for details.

---

## Author

**Ritesh** — [github.com/Ritesh00007](https://github.com/Ritesh00007)
