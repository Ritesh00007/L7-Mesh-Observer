use std::net::SocketAddr;
use std::time::{Duration, Instant};

use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use serde::{Deserialize, Serialize};
use tokio::net::{TcpListener, TcpStream};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct TraceContext {
    trace_id: String,
    span_id: String,
    start_time: u128,
}

async fn handle_proxy(
    req: Request<Incoming>,
    next_hop: Option<SocketAddr>,
    latency_ms: u64,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    let start = Instant::now();
    
    // Simulate middleware processing/enrichment
    tokio::time::sleep(Duration::from_millis(latency_ms)).await;

    let trace_id = req
        .headers()
        .get("x-trace-id")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("unknown")
        .to_string();

    println!("Proxy processing request: {}", trace_id);

    if let Some(addr) = next_hop {
        // Forward to next hop
        let stream = TcpStream::connect(addr).await.unwrap();
        let io = TokioIo::new(stream);

        let (mut sender, conn) = hyper::client::conn::http1::handshake(io).await?;
        tokio::task::spawn(async move {
            if let Err(err) = conn.await {
                println!("Connection failed: {:?}", err);
            }
        });

        let mut forwarded_req = Request::builder()
            .uri(req.uri())
            .method(req.method())
            .body(Full::new(Bytes::new()))
            .unwrap();
        
        // Propagate headers
        for (name, value) in req.headers() {
            forwarded_req.headers_mut().insert(name.clone(), value.clone());
        }

        let res = sender.send_request(forwarded_req).await?;
        let (parts, body) = res.into_parts();
        let body_bytes = body.collect().await?.to_bytes();
        
        let mut response = Response::from_parts(parts, Full::new(body_bytes));
        
        let duration = start.elapsed().as_millis();
        response.headers_mut().insert("x-proxy-latency", duration.to_string().parse().unwrap());
        
        Ok(response)
    } else {
        // Last hop, return response
        let body = Full::new(Bytes::from("Final Service Response"));
        let mut response = Response::new(body);
        let duration = start.elapsed().as_millis();
        response.headers_mut().insert("x-proxy-latency", duration.to_string().parse().unwrap());
        Ok(response)
    }
}

#[tokio::main]
async fn main() {
    // Port configuration
    let proxy1_addr: SocketAddr = ([127, 0, 0, 1], 8081).into();
    let proxy2_addr: SocketAddr = ([127, 0, 0, 1], 8082).into();

    // Start Proxy 2 (Last Hop)
    tokio::spawn(async move {
        let listener = TcpListener::bind(proxy2_addr).await.unwrap();
        println!("Proxy 2 listening on {}", proxy2_addr);
        loop {
            let (stream, _) = listener.accept().await.unwrap();
            let io = TokioIo::new(stream);
            tokio::task::spawn(async move {
                if let Err(err) = http1::Builder::new()
                    .serve_connection(io, service_fn(move |req| handle_proxy(req, None, 10)))
                    .await
                {
                    println!("Error serving connection: {:?}", err);
                }
            });
        }
    });

    // Start Proxy 1 (First Hop)
    tokio::spawn(async move {
        let listener = TcpListener::bind(proxy1_addr).await.unwrap();
        println!("Proxy 1 listening on {}", proxy1_addr);
        loop {
            let (stream, _) = listener.accept().await.unwrap();
            let io = TokioIo::new(stream);
            tokio::task::spawn(async move {
                if let Err(err) = http1::Builder::new()
                    .serve_connection(io, service_fn(move |req| handle_proxy(req, Some(proxy2_addr), 5)))
                    .await
                {
                    println!("Error serving connection: {:?}", err);
                }
            });
        }
    });

    // Wait for proxies to start
    tokio::time::sleep(Duration::from_secs(1)).await;

    // Run Observer Client
    println!("Starting Mesh-Observer client...");
    let client = reqwest::Client::new();
    let trace_id = Uuid::new_v4().to_string();
    
    let start = Instant::now();
    let res = client
        .get("http://127.0.0.1:8081")
        .header("x-trace-id", &trace_id)
        .send()
        .await
        .unwrap();

    let total_duration = start.elapsed();
    let status = res.status();
    let headers = res.headers().clone();

    println!("\n--- Latency Profiling Report ---");
    println!("Trace ID: {}", trace_id);
    println!("Status: {}", status);
    println!("Total Latency: {:?}ms", total_duration.as_millis());
    
    if let Some(latency) = headers.get("x-proxy-latency") {
        println!("Last Proxy Hop Latency: {}ms", latency.to_str().unwrap());
    }
    
    println!("-------------------------------\n");
}
