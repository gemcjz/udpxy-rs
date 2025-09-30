use std::net::{SocketAddr};
use clap::Parser;

use http_server::server::Server;
use app::app::Args;

//#[tokio::main(flavor = "multi_thread", worker_threads = 2)]//多线程模式，2个线程
#[tokio::main(flavor = "current_thread")]//单线程模式
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    let args = Args::parse();
    if let Some(addr) = args.listen() {
        if let Some(port) = args.port() {
            //创建httpserver任务
            let socket_addr = SocketAddr::new(addr, port);
            match Server::bind(socket_addr).await {
                Ok(server) => {
                    server.start().await;
                }
                Err(e) => {
                    eprintln!("iptv bind error {:?}", e);
                }
            }
        }        
    }
    Ok(())
}