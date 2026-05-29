use tokio::net::TcpListener;
use std::net::SocketAddr;
use vidi::{ Request, Result, Router, serve };

async fn index(_: Request) -> Result<&'static str> {
    Ok("Hello, Vidi!")
}

pub async fn run() -> Result<()> {
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = TcpListener::bind(addr).await?;
    println!("listening on http://{addr}");

    let app = Router::new().get("/", index);

    if let Err(e) = serve(listener, app).await {
        println!("{e}");
    }

    Ok(())
}
