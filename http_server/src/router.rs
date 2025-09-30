use std::net::SocketAddr;
use http::{httprequest, httprequest::HttpRequest};

#[derive(Debug)]
pub enum Path {
    Rtp(SocketAddr),
    State,
    NotFound,
}
pub struct Router;

impl Router {
 pub async fn route(req: HttpRequest) -> Path{
        match req.method {
            httprequest::Method::Get => match &req.resource {
                httprequest::Resource::Path(s) => {
                    print!("Path is {}\n", s);
                    let router: Vec<&str> = s.split('/').collect();
                    match router[1] {
                        "rtp" => {
                            if router.len() == 3 {
                                let multisocket = router[2];
                                //print!("udp addr is {}\n", udp_addr);
                                let multisocket = multisocket.parse().unwrap();
                                Path::Rtp(multisocket)
                            } else {
                                Path::NotFound
                            }
                        }
                        "state" => {
                            Path::State
                        }
                        _ => {
                            Path::NotFound
                        }
                    }
                }
                
            },
            _ => {
                Path::NotFound
            }
        }
    }
}