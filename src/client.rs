use greeter::{GreeterRequest, greeter_client::GreeterClient};
use tonic::Request;

mod greeter {
    tonic::include_proto!("greeter");
}

#[tokio::main]
pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "http://127.0.0.1:5002";

    let mut client = GreeterClient::connect(addr).await?;

    // unary call
    {
        let request = tonic::Request::new(GreeterRequest {
            name: "David".to_owned(),
        });

        let response = client.say_name(request).await?.into_inner();

        println!("[Response]: {}", response.message);
    }

    // streaming server response
    {
        let request = tonic::Request::new(GreeterRequest {
            name: "Kano".to_owned(),
        });

        let mut response = client.stream_output(request).await?.into_inner();

        while let Some(res) = response.message().await? {
            println!("[Response]: {}", res.message);
        }
    }

    // streaming client request
    {
        let names = "Arnold"
            .chars()
            .map(|ch| GreeterRequest {
                name: ch.to_string(),
            })
            .collect::<Vec<GreeterRequest>>();

        let request = Request::new(tokio_stream::iter(names));

        let response = client.stream_input(request).await?.into_inner();

        println!("[Response]: {:?}", response.message)
    }

    Ok(())
}
