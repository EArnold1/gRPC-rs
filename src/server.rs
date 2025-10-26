use greeter::{
    GreeterResponse,
    greeter_server::{Greeter, GreeterServer},
};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status, transport::Server};

mod greeter {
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

        tokio::spawn(async move {
            for str in request.into_inner().name.chars() {
                println!("  => send {str}");

                tx.send(Ok(GreeterResponse {
                    message: str.to_string(),
                }))
                .await
                .expect("tx should send");
            }
        });

        Ok(Response::new(ReceiverStream::new(rx)))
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
