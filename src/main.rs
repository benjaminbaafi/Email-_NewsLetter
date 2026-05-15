use lets_get_rusty::run;
use std::net::TcpListener;

// #[tokio::main]
// async fn main() -> Result<(), std::io::Error> {
//     run()?.await
// }

#[tokio::main]
async fn main()-> Result<(), std::io::Error> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
// Bubbleup theio::Errorif wefailed tobindthe address
// Otherwisecall .awaitonour Server
    run(listener)?.await
}