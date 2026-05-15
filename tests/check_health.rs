//tokio::test is testing the equivalent of tokio::main
// it also spares you to having to specify the test attribute 
//
//You can also inspect what code gets generated 
// 'cargo expand --test check_health'(<- name of the testfile)


#[tokio::test]

async fn health_check_works() {
    //arrange
    spawn_app().await.expect("Failed to spawn app");
    // We need to bring in 'reqwest'
    // to perform against our application.

    let client = reqwest::Client::new();

    // Act
    let response = client
        .get("http://127.0.0.1:8000/health")
        .send()
        .await
        .expect("Failed to send request");

    // Assert    
    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length())

}



async fn spawn_app() -> Result<(), std::io::Error> {
    todo!()
}