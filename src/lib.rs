
use actix_web::{web, App, HttpResponse, HttpServer};

async fn health_check()-> HttpResponse {
    HttpResponse::Ok().finish()
}
//We need to mark `run` aspublic.
//It is no longer a binaryentrypoint, thereforewe can markit asasync
//without having touseany proc-macroincantation.
pub async fn run()-> Result<(), std::io::Error> {
    HttpServer::new(|| {
            App::new()
                .route("/health_check", web::get().to(health_check))
        })
        .bind("127.0.0.1:8000")?
        .run()
        .await
}


