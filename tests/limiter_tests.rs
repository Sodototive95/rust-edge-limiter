use std::time::{Duration, Instant};

use rust_edge_limiter::{RateLimiter, health_payload, http_response};

#[test]
fn token_bucket_enforces_capacity_and_refills() {
    let limiter = RateLimiter::new(2, 1.0);
    let t0 = Instant::now();

    assert!(limiter.allow_at("10.0.0.1", t0));
    assert!(limiter.allow_at("10.0.0.1", t0));
    assert!(!limiter.allow_at("10.0.0.1", t0));

    // After 1 second at 1 token/sec, 1 token should be available
    let t1 = t0 + Duration::from_secs(1);
    assert!(limiter.allow_at("10.0.0.1", t1));
    assert!(!limiter.allow_at("10.0.0.1", t1));
}

#[test]
fn isolates_buckets_per_client_key() {
    let limiter = RateLimiter::new(1, 0.0);
    let t0 = Instant::now();

    assert!(limiter.allow_at("client-a", t0));
    assert!(!limiter.allow_at("client-a", t0));
    assert!(limiter.allow_at("client-b", t0));
    assert_eq!(limiter.tracked_keys(), 2);
}

#[test]
fn formats_health_and_http_responses() {
    let body = health_payload(Duration::from_secs(42), 3);
    assert_eq!(body, "{\"status\":\"ok\",\"uptime_secs\":42,\"tracked_clients\":3}");

    let resp = http_response("200 OK", &body);
    assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp.ends_with(&body));
}
