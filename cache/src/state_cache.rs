use std::{net::SocketAddr, sync::LazyLock};

use crate::cache::Cache;

#[derive(Debug)]
pub struct StateCache {
    state_cache: &'static LazyLock<Cache<SocketAddr, SocketAddr>>,
}

impl StateCache {
    pub fn get_instance() -> Self {
        static STATECACHE: LazyLock<Cache<SocketAddr, SocketAddr>> = LazyLock::new(|| {
            Cache::<SocketAddr, SocketAddr>::new()
        });
        StateCache { state_cache: &STATECACHE }
    }

    pub fn is_exist_key(&self, key: &SocketAddr) -> bool {
        self.state_cache.is_exist_key(key)
    }

    pub fn push(&self, key: SocketAddr, data: SocketAddr) {
        self.state_cache.push(key, data);
    }

    pub async fn pop(&self, key: SocketAddr) -> SocketAddr {
        self.state_cache.pop(key).await
    }

    pub fn remove(&self, key: SocketAddr) {
        self.state_cache.remove(key);
    }
}

impl ToString for StateCache {
    fn to_string(&self) -> String {
        self.state_cache.to_string()
    }
}