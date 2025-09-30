use super::handler::{Handler, PageNotFoundHandler, StateHandler, VideoHandler};
use super::router::{Router, Path};
use cache::state_cache::StateCache;
use cache::video_cache::VideoCache;
use rtp_client::iptv::{Iptv, IptvMsg };
use http::{httprequest::HttpRequest, httpresponse::HttpResponse};
use ractor::{Actor, ActorProcessingErr, ActorRef};
use std::{net::SocketAddr, sync::Arc};
use tokio::net::{TcpListener, TcpStream};
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;

#[derive(Debug)]
pub struct Server {
    listener: TcpListener,
}

impl Server {

    pub async fn bind(addr: SocketAddr) -> Result<Self, std::io::Error> {
        let listener = TcpListener::bind(addr).await?;
        println!("Server Started");
        Ok(Server { listener })
    }

    pub async fn start(&self) {
        while let Ok((stream, from_socket)) = self.listener.accept().await {
            println!("Recv new connect form {}", from_socket);
            let stream = Stream::new(stream);
            let (actio, _handle) = Actor::spawn(None, stream, ()).await.unwrap();
            actio.cast(StreamMsg::Read).unwrap();
        }
    }
}

pub struct Stream {
    stream: Arc<Mutex<TcpStream>>,
}

impl Stream {
    pub fn new(stream: TcpStream) -> Self{
        let stream = Arc::new(Mutex::new(stream));
        Stream { stream }
    }

    async fn write_video(&self, multi_socket:SocketAddr, actor: ActorRef<StreamMsg>) {
        let stream = Arc::clone(&self.stream);
        
        tokio::task::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            let mut stream = stream.lock().await;
            loop {
                let video_cache = VideoCache::get_instance();
                //等待3秒获取视频数据，如果3秒内没有获取到数据就退出循环
                if let Ok(payload) = tokio::time::timeout(std::time::Duration::from_secs(3), video_cache.pop_payload(multi_socket.clone())).await {
                    //判断是否写入超时，如果超时就退出循环
                    if let Ok(timeout) = tokio::time::timeout(std::time::Duration::from_secs(3), stream.write_all(&payload)).await {
                        match timeout {
                            Ok(_) => {
                                //使用 flush 将缓存中的内容发送到客户端
                                stream.flush().await.unwrap();
                                //println!("stream write data size {}", size);
                            }
                            Err(e) => {
                                if e.kind() == std::io::ErrorKind::WouldBlock {
                                    continue;
                                } else {
                                    actor.stop(None);
                                    break;
                                }
                            }                                    
                        }
                    } else {
                        eprintln!("stream write data error");
                        actor.stop(None);
                        break;
                    }
                } else {
                    eprintln!("wait video data timeout");
                    actor.stop(None);
                    break;
                }
            }
        });        
    }
}

#[derive(Debug)]
pub enum StreamMsg {
    Read,
    Write(Path),
}

#[derive(Debug)]
pub struct StreamState {
    multi_socket: Option<SocketAddr>,
    from_socket: SocketAddr,
    iptv_actor: Option<ActorRef<IptvMsg>>,
}

impl StreamState {
    fn new(from_socket: SocketAddr) -> Self {
        StreamState { multi_socket: None, from_socket, iptv_actor: None }
    }

    fn set_multi_socket(&mut self, multi_socket: Option<SocketAddr>) {
        self.multi_socket = multi_socket;
    }

    fn set_iptv_actor(&mut self, iptv_actor: Option<ActorRef<IptvMsg>>) {
        self.iptv_actor = iptv_actor;
    }

    fn multi_socket(&mut self) -> Option<SocketAddr> {
        self.multi_socket
    }

    fn from_socket(&self) -> SocketAddr {
        self.from_socket
    }

    fn iptv_actor (&self) -> Option<ActorRef<IptvMsg>> {
        self.iptv_actor.clone()
    }
}

impl Actor for Stream {
    type Arguments = ();
    type Msg = StreamMsg;
    type State = StreamState;

    async fn pre_start(&self,
            _myself: ActorRef<Self::Msg>,
            _args: Self::Arguments
        ) -> Result<Self::State, ActorProcessingErr> {
        println!("Stream pre start");
        let stream = self.stream.lock().await;
        let from_socket = stream.peer_addr().unwrap();
        let stream_state = StreamState::new(from_socket);
        Ok(stream_state)
    }

    async fn post_start(&self,
            _myself: ActorRef<Self::Msg>,
            _state: &mut Self::State
        ) -> Result<(), ActorProcessingErr> {
        println!("Stream post start");
        Ok(())
    }

    async fn post_stop(
            &self,
            _myself: ActorRef<Self::Msg>,
            state: &mut Self::State,
        ) -> Result<(), ActorProcessingErr> {
        println!("Stream post stop");
        //退出iptv actor
        if let Some(iptv_actor) =  state.iptv_actor() {
            if let Some(multi_socket) = state.multi_socket() {
                iptv_actor.cast(IptvMsg::Leave(multi_socket)).unwrap();
            }    
        }
        Ok(())
    }

    async fn handle(&self,
            myself: ActorRef<Self::Msg>,
            message: Self::Msg,
            state: &mut Self::State
        ) -> Result<(), ActorProcessingErr> {
        match message {
            StreamMsg::Read => {
                let stream = self.stream.lock().await;
                if let Ok(_) = stream.readable().await {
                    let mut buf = [0; 1500];
                    if let Ok(size) = stream.try_read(&mut buf) {
                        let req = HttpRequest::from(String::from_utf8_lossy(&buf[..size]).to_string());
                        let msg = StreamMsg::Write(Router::route(req).await);
                        myself.cast(msg).unwrap();
                    }
                }
            }
            StreamMsg::Write(path) => {
                let mut stream = self.stream.lock().await;
                match path {
                    Path::Rtp(multi_socket) => {
                        //如果iptv不存在，则启动iptv actor
                        let state_cache = StateCache::get_instance();
                        if state_cache.is_exist_key(&multi_socket) == false {
                            state_cache.push(multi_socket, state.from_socket());
                            
                            let iptv = Iptv::bind(multi_socket).await;
                            let name = multi_socket.to_string();//设置actor的name
                            let (actor, _handle) = Actor::spawn(Some(name), iptv, ()).await.unwrap();
                            actor.cast(IptvMsg::Join(multi_socket)).unwrap();
                            state.set_multi_socket(Some(multi_socket));
                            state.set_iptv_actor(Some(actor.clone()));

                            let resp: HttpResponse = VideoHandler::handle(&path).await;
                            let _ = resp.send_response(&mut stream).await;
                            self.write_video(multi_socket, myself).await;
                        } else {
                            myself.stop(None);
                        }
                    }
                    Path::State => {
                        let resp: HttpResponse = StateHandler::handle(&path).await;
                        let _ = resp.send_response(&mut stream).await;
                        myself.stop(None);
                    }
                    Path::NotFound => {
                        let resp: HttpResponse = PageNotFoundHandler::handle(&path).await;
                        let _ = resp.send_response(&mut stream).await;
                        myself.stop(None);
                    }
                }
            }
        }
        Ok(())
    }
}