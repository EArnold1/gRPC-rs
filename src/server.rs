use greeter::{
    GreeterResponse,
    greeter_server::{Greeter, GreeterServer},
};
use tonic::transport::Server;

mod greeter {
    tonic::include_proto!("greeter");
}

#[derive(Debug, Default)]
pub struct MyGreeter {}

#[tonic::async_trait]
impl Greeter for MyGreeter {
    async fn say_name(
        &self,
        request: tonic::Request<greeter::GreeterRequest>,
    ) -> Result<tonic::Response<greeter::GreeterResponse>, tonic::Status> {
        let message = GreeterResponse {
            message: format!("Hello {} from the server", { request.into_inner().name }),
        };

        Ok(tonic::Response::new(message))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "127.0.0.1:5002".parse()?;

    let greeter_service = MyGreeter::default();

    Server::builder()
        .add_service(GreeterServer::new(greeter_service))
        .serve(addr)
        .await?;

    println!("[Info]: gRPC server running");

    Ok(())
}
