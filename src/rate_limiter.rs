use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;
use tokio::time;

const MAX_REQUESTS: usize = 5;
const WINDOW: Duration = Duration::from_secs(10);
const CLEANUP_INTERVAL: Duration = Duration::from_secs(30);

type Store = Arc<Mutex<HashMap<IpAddr, VecDeque<Instant>>>>;

#[derive(Clone, Default)]
pub struct RateLimiter {
    store: Store,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn is_allowed(&self, ip: IpAddr) -> bool {
        let mut store = self.store.lock().await;
        let now = Instant::now();
        let window = store.entry(ip).or_default();
        evict_expired(window, now);

        if window.len() < MAX_REQUESTS {
            window.push_back(now);
            true
        } else {
            false
        }
    }

    pub fn spawn_cleanup_task(&self) {
        let store = Arc::clone(&self.store);
        tokio::spawn(async move {
            let mut interval = time::interval(CLEANUP_INTERVAL);
            loop {
                interval.tick().await;
                let mut guard = store.lock().await;
                let now = Instant::now();
                guard.retain(|_, window| {
                    evict_expired(window, now);
                    !window.is_empty()
                });
            }
        });
    }
}

fn evict_expired(window: &mut VecDeque<Instant>, now: Instant) {
    while matches!(window.front(), Some(&t) if now.duration_since(t) >= WINDOW) {
        window.pop_front();
    }
}
