use greeter::{GreeterRequest, greeter_client::GreeterClient};

mod greeter {
    tonic::include_proto!("greeter");
}

#[tokio::main]
pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "http://127.0.0.1:5002";

    let mut client = GreeterClient::connect(addr).await?;

    let request = tonic::Request::new(GreeterRequest {
        name: "David".to_owned(),
    });

    let response = client.say_name(request).await?;

    println!("[Response]: {}", response.into_inner().message);

    Ok(())
}
