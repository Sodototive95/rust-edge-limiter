use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Instant;

use rust_edge_limiter::{RateLimiter, health_payload, http_response};

fn handle_client(mut stream: TcpStream, limiter: &RateLimiter, start: Instant) {
    let mut buf = [0u8; 1024];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };

    let req = String::from_utf8_lossy(&buf[..n]);
    let peer_ip = stream
        .peer_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "unknown".to_string());

    let first_line = req.lines().next().unwrap_or("");
    let resp = if first_line.starts_with("GET /health ") {
        http_response("200 OK", &health_payload(start.elapsed(), limiter.tracked_keys()))
    } else if limiter.allow(&peer_ip) {
        http_response("200 OK", "{\"allowed\":true}")
    } else {
        http_response("429 Too Many Requests", "{\"allowed\":false,\"error\":\"rate_limited\"}")
    };

    let _ = stream.write_all(resp.as_bytes());
}

fn main() {
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let listener = TcpListener::bind(&addr).expect("failed to bind");
    let limiter = RateLimiter::new(10, 2.0);
    let start = Instant::now();

    println!("rust-edge-limiter listening on http://{addr}");
    for stream in listener.incoming().flatten() {
        let limiter = limiter.clone();
        thread::spawn(move || handle_client(stream, &limiter, start));
    }
}
