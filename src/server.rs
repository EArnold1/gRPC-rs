use greeter::{
    GreeterResponse,
    greeter_server::{Greeter, GreeterServer},
};
use tokio::sync::mpsc;
use tokio_stream::{StreamExt, wrappers::ReceiverStream};
use tonic::{Request, Response, Status, Streaming, transport::Server};

pub mod greeter {
    tonic::include_proto!("greeter");
}

#[derive(Debug, Default)]
pub struct MyGreeter {}

#[tonic::async_trait]
impl Greeter for MyGreeter {
    async fn say_name(
        &self,
        request: Request<greeter::GreeterRequest>,
    ) -> Result<Response<greeter::GreeterResponse>, Status> {
        let value = request.into_inner().name;

        if value.is_empty() {
            return Err(Status::invalid_argument("field name is required"));
        }

        let message = GreeterResponse {
            message: format!("Hello {} from the server", &value),
        };

        Ok(Response::new(message))
    }

    type StreamOutputStream = ReceiverStream<Result<greeter::GreeterResponse, Status>>;

    async fn stream_output(
        &self,
        request: Request<greeter::GreeterRequest>,
    ) -> Result<Response<Self::StreamOutputStream>, Status> {
        let (tx, rx) = mpsc::channel(4);

        let name = request.into_inner().name;

        if name.is_empty() {
            return Err(Status::invalid_argument("field name is required"));
        }

        tokio::spawn(async move {
            for str in name.chars() {
                println!("  => send {str}");

                tx.send(Ok(GreeterResponse {
                    message: str.to_string().to_uppercase(),
                }))
                .await
                .expect("tx should send");
            }
        });

        Ok(Response::new(ReceiverStream::new(rx)))
    }

    async fn stream_input(
        &self,
        request: Request<Streaming<greeter::GreeterRequest>>,
    ) -> Result<Response<greeter::GreeterResponse>, Status> {
        let mut message = Vec::new();
        let mut stream = request.into_inner();

        while let Some(req) = stream.next().await {
            let name = req?.name;
            message.push(name);
        }

        Ok(Response::new(GreeterResponse {
            message: message.join(""),
        }))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "127.0.0.1:5002".parse()?;

    let greeter_service = MyGreeter::default();

    println!("[Info]: gRPC server running");

    Server::builder()
        .add_service(GreeterServer::new(greeter_service))
        .serve(addr)
        .await?;

    Ok(())
}
