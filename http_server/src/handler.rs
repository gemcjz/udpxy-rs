use std::collections::HashMap;
use cache::state_cache;
use http::{httpresponse::HttpResponse};

use crate::router::Path;

pub trait Handler {
    fn handle(path: &Path) ->  impl Future<Output = HttpResponse<'_>>; 
}

pub struct VideoHandler;
pub struct StateHandler;
pub struct PageNotFoundHandler;


impl Handler for PageNotFoundHandler {
    async fn handle(_path: &'_ Path) -> HttpResponse<'_> {
        HttpResponse::new("404", None, Some("Page Not Found".into()))
    }
}

impl Handler for VideoHandler {
    async fn handle(_path: &'_ Path) -> HttpResponse<'_> {
        // Handle static page request
        let mut header = HashMap::new();
        header.insert("Server", "udpxy-rs");
        header.insert("Content-Type", "applicant/octet-stream");
        HttpResponse::new("200", Some(header), None)
    }
}

impl Handler for StateHandler {
    async fn handle(_path: &'_ Path) -> HttpResponse<'_> {
        let state_cache = state_cache::StateCache::get_instance();
        let body = state_cache.to_string();
        // Handle web service request
        HttpResponse::new("200", None, Some(body.into()))
    }
}