use std::sync::LazyLock;
use std::net::SocketAddr;

use rtp_rs::RtpReader;

use crate::cache::Cache;

pub struct VideoCache {
    video_cache: &'static LazyLock<Cache<SocketAddr, Vec<u8>>>,
}

impl VideoCache {
    pub fn get_instance() -> Self {
        static VIDEOCACHE: LazyLock<Cache<SocketAddr, Vec<u8>>> = LazyLock::new(|| {
            Cache::<SocketAddr, Vec<u8>>::new()
        });
        VideoCache { video_cache: &VIDEOCACHE }
    }

    pub fn push(&self, key: SocketAddr, data: Vec<u8>) {
        self.video_cache.push(key, data);
    }

    pub async fn pop(&self, key: SocketAddr) -> Vec<u8> {
        self.video_cache.pop(key).await
    }

    pub fn remove(&self, key: SocketAddr) {
        self.video_cache.remove(key);
    }

    pub async fn pop_payload(&self, key: SocketAddr) -> Vec<u8> {
        let buf = self.video_cache.pop(key).await;
        RtpReader::new(&buf).unwrap().payload().to_vec()
    }
}