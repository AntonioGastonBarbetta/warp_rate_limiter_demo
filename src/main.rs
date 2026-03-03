mod rate_limiter;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use rate_limiter::RateLimiter;
use serde_json::{json, Value};
use warp::http::StatusCode;
use warp::reply::{self, Response};
use warp::{Filter, Reply};

const HOST: [u8; 4] = [127, 0, 0, 1];
const PORT: u16 = 3030;
const FALLBACK_IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

fn json_reply(body: Value, status: StatusCode) -> Response {
    reply::with_status(reply::json(&body), status).into_response()
}

async fn handle_request(
    addr: Option<SocketAddr>,
    limiter: RateLimiter,
) -> Result<Response, warp::Rejection> {
    let ip = addr.map_or(FALLBACK_IP, |a| a.ip());

    let (body, status) = if limiter.is_allowed(ip).await {
        (json!({"status": "ok"}), StatusCode::OK)
    } else {
        (json!({"error": "too many requests"}), StatusCode::TOO_MANY_REQUESTS)
    };

    Ok(json_reply(body, status))
}

#[tokio::main]
async fn main() {
    let limiter = RateLimiter::new();
    limiter.spawn_cleanup_task();

    let route = warp::any()
        .and(warp::addr::remote())
        .and(warp::any().map(move || limiter.clone()))
        .and_then(handle_request);

    let addr: SocketAddr = (HOST, PORT).into();
    println!("Server running on http://{addr}");
    warp::serve(route).run(addr).await;
}
