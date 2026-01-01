use super::types;
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Mutex;
use tungstenite::Utf8Bytes;
use tokio::net::TcpStream;
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream};

type WsStream = tokio_tungstenite::WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Represents a connected WebSocket client
pub struct WsClient {
    /// WebSocket sender (thread-safe)
    sender: Arc<Mutex<WsStream>>,
}


impl WsClient {
    /// Connect to the server and authenticate
    pub async fn connect(url: &str, token: &str) -> Result<Self> {
        // connect_async returns WebSocketStream<MaybeTlsStream<TcpStream>>
        let (ws_stream, _) = connect_async(url).await?;
        let ws_stream = Arc::new(Mutex::new(ws_stream));

        let client = Self { sender: ws_stream.clone() };
        client.send(types::ClientMessage::AUTH { token: token.to_string() }).await?;

        Ok(client)
    }

    /// Send a JSON message to the server
    pub async fn send(&self, msg: types::ClientMessage) -> Result<()> {
        let text = serde_json::to_string(&msg)?;
        let msg_utf8: Utf8Bytes = Utf8Bytes::from(text);
        self.sender.lock().await.send(Message::Text(msg_utf8)).await?;
        Ok(())
    }

    /// Listen for incoming server messages
    pub async fn listen<F>(&self, mut callback: F)
    where
        F: FnMut(types::ServerMessage) + Send + 'static,
    {
        let mut ws = self.sender.lock().await;
        while let Some(msg) = ws.next().await {
            if let Ok(Message::Text(txt)) = msg {
                if let Ok(parsed) = serde_json::from_str::<types::ServerMessage>(&txt) {
                    callback(parsed);
                }
            }
        }
    }

    /// Join a room
    pub async fn join(&self, room: &str) -> Result<()> {
        self.send(types::ClientMessage::JOIN { room: room.to_string() }).await
    }

    /// Leave a room
    pub async fn leave(&self, room: &str) -> Result<()> {
        self.send(types::ClientMessage::LEAVE { room: room.to_string() }).await
    }

    /// Send a chat message to a room
    pub async fn say(&self, room: &str, message: &str) -> Result<()> {
        self.send(types::ClientMessage::SAY { room: room.to_string(), message: message.to_string() }).await
    }

    /// Update username
    pub async fn update_username(&self, username: &str) -> Result<()> {
        self.send(types::ClientMessage::UPDATE { username: username.to_string() }).await
    }

    /// Request user list
    pub async fn list_users(&self) -> Result<()> {
        self.send(types::ClientMessage::LIST).await
    }
}
