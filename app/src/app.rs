use std::net::IpAddr;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(version)]
pub struct Args {
    #[arg(short, long)]
    port: Option<u16>,

    #[arg(short, long)]
    listen: Option<IpAddr>
}

impl Args  {
    pub fn listen(&self) -> Option<IpAddr> {
        self.listen
    }
    
    pub fn port(&self) -> Option<u16> {
        self.port
    }
}