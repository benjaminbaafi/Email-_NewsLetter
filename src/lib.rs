
use actix_web::{web, App, HttpResponse, HttpServer};
use actix_web::dev::Server;
use std::net::TcpListener;

async fn health_check()-> HttpResponse {
    HttpResponse::Ok().finish()
}
#[derive(serde::Deserialize)]
struct FormData {
    name: String,
    email: String,

}
async fn subscribe(_form: web::Form<FormData>)-> HttpResponse {
    HttpResponse::Ok().finish()
}
//We need to mark `run` aspublic.
//It is no longer a binaryentrypoint, thereforewe can markit asasync
//without having touseany proc-macroincantation.
pub fn run(listener: TcpListener)-> Result<Server, std::io::Error> {
    let server = HttpServer::new(|| {
                App::new()
                    .route("/health", web::get().to(health_check))
                    .route("/subscription", web::post().to(subscribe))
            })
            .listen(listener)?
            .run();
    // No await here
    Ok(server)  

}




