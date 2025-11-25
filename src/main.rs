use std::convert::Infallible;
use std::net::SocketAddr;

use http_body_util::Full;
use hyper::body::Bytes;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

mod server;
mod connections;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1").await.unwrap();
    let currently_active = connections::GracefulTracker::new();
    
    loop{
        let (stream, _) = listener.accept().await.unwrap();
        let io = TokioIo::new(stream);

        let conn = tokio::task::spawn(
            async move{
                if let Err(e) = http1::Builder::new().serve_connection(io, service_fn(server::serve_conn)).await{
                    return Err(e);
                }
                return Ok(())
            }
        );

    }
}
