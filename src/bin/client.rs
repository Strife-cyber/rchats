use tokio_tungstenite::connect_async;
use futures_util::{SinkExt, StreamExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = "ws://127.0.0.1:8080"; // use &str instead of Url

    let (mut ws_stream, _) = connect_async(url).await?;
    println!("Connected to server");

    // Send auth message
    ws_stream
        .send(tungstenite::Message::Text(
            r#"{"type":"AUTH","token":"secret"}"#.into(),
        ))
        .await?;

    // Receive messages
    while let Some(msg) = ws_stream.next().await {
        let msg = msg?;
        println!("Received: {}", msg);
    }

    Ok(())
}
