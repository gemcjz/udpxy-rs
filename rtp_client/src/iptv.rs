use cache::state_cache::StateCache;
use cache::video_cache::VideoCache;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use ractor::{ Actor, ActorRef, ActorProcessingErr};
use tokio::net::UdpSocket;
use socket2::{Domain, Socket, Type, Protocol};

#[derive(Debug)]
pub struct Iptv{
    udp_socket: Arc<UdpSocket>,
}

impl Iptv {
    pub async fn bind(multi_socket: SocketAddr) -> Self {
        //使用socket2设置socket重用地址
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).unwrap();
        socket.set_reuse_address(true).unwrap();
        socket.set_nonblocking(true).unwrap();
        let addr = "0.0.0.0".parse().unwrap();
        let socket_addr = SocketAddr::new(addr, multi_socket.port());
        socket.bind(&socket_addr.into()).unwrap();
        match UdpSocket::from_std(socket.into()) {
            Ok(udp_socket) => {
                println!("iptv client bind");
                Iptv{ udp_socket: Arc::new(udp_socket) }
            }
            Err(e) => {
                eprint!("Iptv bind error is {:?}", e);
                panic!("udp_socket bind error{}", e);
            }
        }
    }

    async fn recv(&self, multi_socket: SocketAddr, actor: ActorRef<IptvMsg> ) {
        let udp_socket = Arc::clone(&self.udp_socket);
        tokio::task::spawn(async move {
            loop {
                //判断是否读取超时，如果超时就退出循环
                let mut buf = [0; 1500];
                match tokio::time::timeout(std::time::Duration::from_secs(2), udp_socket.recv(&mut buf)).await {
                    Ok(timeout) => {
                        match timeout {
                            Ok(size) => {
                                let video_cache = VideoCache::get_instance();
                                video_cache.push(multi_socket, buf[..size].to_vec());
                            }
                            Err(e) => {
                                eprintln!("udp_socket recv error {}", e);
                                if e.kind() == std::io::ErrorKind::WouldBlock {
                                    continue;
                                } else {
                                    eprintln!("udp_socket recv error {}", e);
                                    actor.stop(None);
                                    break;
                                }
                            }
                        }                        
                    }
                    Err(e) => {
                        eprintln!("udp_socket read timeout error {}", e);
                        actor.stop(None);
                        break;
                    }
                }

            }
        });
    }
}

pub enum IptvMsg {
    Join(SocketAddr),
    Leave(SocketAddr),
}

pub struct IptvState {
    multi_socket: Option<SocketAddr>,
}

impl IptvState {
    fn new() -> Self {
        IptvState { multi_socket: None }
    }

    fn set_multi_socket(&mut self, multi_socket: Option<SocketAddr>) {
        self.multi_socket = multi_socket;
    }

    fn multi_socket(&mut self ) -> Option<SocketAddr> {
        self.multi_socket
    }
}

impl Actor for Iptv {
    type Arguments = ();
    type Msg = IptvMsg;
    type State = IptvState;

    async fn pre_start(
            &self,
            _myself: ActorRef<Self::Msg>,
            _args: Self::Arguments,
        ) -> Result<Self::State, ActorProcessingErr> {
        println!("Iptv pre start");
        Ok(IptvState::new())
    }

    async fn post_stop(
            &self,
            _myself: ActorRef<Self::Msg>,
            state: &mut Self::State,
        ) -> Result<(), ActorProcessingErr> {
        println!("Iptv post stop");
        
        if let Some(multi_socket) =  state.multi_socket() {
            let state_cache = StateCache::get_instance();
            state_cache.remove(multi_socket);
        }
        Ok(())
    }

    async fn handle(
            &self,
            myself: ActorRef<Self::Msg>,
            message: Self::Msg,
            state: &mut Self::State,
        ) -> Result<(), ActorProcessingErr> {
        match message {
            IptvMsg::Join(multi_socket) => {
              match multi_socket {
                    SocketAddr::V4(multi_socket_v4) => {
                        state.set_multi_socket(Some(multi_socket));
                        self.udp_socket.join_multicast_v4(*multi_socket_v4.ip(), Ipv4Addr::UNSPECIFIED).unwrap();
                        println!("Join multicast address {}", multi_socket);
                        self.recv(multi_socket, myself).await;
                    }
                    SocketAddr::V6(_multi_socket_v6) => {
                        //self.udp_socket.join_multicast_v6(&multiaddr_v6, &Ipv6Addr::UNSPECIFIED).unwrap();
                    }
                }
            }
            IptvMsg::Leave(multi_socket) => {
                match multi_socket {
                    SocketAddr::V4(multi_socket_v4) => {
                        self.udp_socket.leave_multicast_v4(*multi_socket_v4.ip(), Ipv4Addr::UNSPECIFIED).unwrap();
                        println!("Leave multicast address {}", multi_socket);
                    }
                    SocketAddr::V6(_multi_socket_v6) => {
                        //self.udp_socket.leave_multicast_v6(&multiaddr_v6, &Ipv6Addr::UNSPECIFIED).unwrap();
                    }
                }
                myself.stop(None);
            }
        }
        Ok(())
    }
}