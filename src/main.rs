mod client;
mod server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // tokio::spawn(async {
    //     if let Err(e) = server().await {
    //         eprintln!("Server error: {}", e);
    //     }
    // });

    // if let Err(e) = client().await {
    //     eprintln!("client error: {}", e);
    // }

    Ok(())
}
