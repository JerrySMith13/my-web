use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

mod server;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1").await.unwrap();
    
    loop{
        let (stream, _) = listener.accept().await.unwrap();
        let io = TokioIo::new(stream);

        tokio::task::spawn(
            async move{
                if let Err(e) = http1::Builder::new().serve_connection(io, service_fn(server::serve_conn)).await{
                    return Err(e);
                }
                return Ok(())
            }
        );

    }
}
