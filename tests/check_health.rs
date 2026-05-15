//tokio::test is testing the equivalent of tokio::main
// it also spares you to having to specify the test attribute 
//
//You can also inspect what code gets generated 
// 'cargo expand --test check_health'(<- name of the testfile)

use std::net::TcpListener;


#[tokio::test]

async fn health_check_works() {
    //arrange
    // We need to bring in 'reqwest'
    // to perform against our application.

    let address = spawn_app();
    let client = reqwest::Client::new();

    // Act
    let response = client
        .get(&format!("{}/health", &address))
        .send()
        .await
        .expect("Failed to send request");

    // Assert    
    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());

}


// Launch your application the your background ~somehoe~
fn spawn_app() -> String {
    let listener = TcpListener::bind("127.0.0.1:0")
        .expect("Failed to bind random port");
    let port = listener.local_addr().unwrap().port();   
    let server = lets_get_rusty::run(listener)
        .expect("Failed to bind address");
    let _ = tokio::spawn(server);

    format!("http://127.0.0.1:{}", port)
}