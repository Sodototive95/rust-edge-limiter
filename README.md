# rust-edge-limiter

Zero-dependency concurrent HTTP health-check and token-bucket rate-limiter in Rust.

## Features
- Thread-safe per-client IP token-bucket rate limiting (`RateLimiter`)
- Concurrent connection handling via `std::thread::spawn`
- `GET /health` JSON endpoint reporting uptime and tracked client count
- `429 Too Many Requests` JSON responses when capacity is exceeded

## Run
```bash
BIND_ADDR=127.0.0.1:8080 cargo run --release
```

## Test
```bash
cargo test
```
