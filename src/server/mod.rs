mod auth;
mod rooms;
mod protocol;
mod rate_limit;
pub(super) mod types;

use uuid::Uuid;
use std::sync::Arc;
use serde_json::json;
use tokio::sync::mpsc;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use futures_util::{SinkExt, StreamExt};

/// Run the WebSocket chat server.
pub async fn run(addr: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(addr).await?;

    let clients: types::Clients = Arc::new(dashmap::DashMap::new());
    let rooms = rooms::Rooms::default();
    let auth = auth::AuthService::new();

    // Demo token
    auth.register("secret", "admin").await;

    while let Ok ((stream, _)) = listener.accept().await {
        let clients = clients.clone();
        let rooms = rooms.clone();
        let auth = auth.clone();

        tokio::spawn(async move {
            let ws = accept_async(stream).await.unwrap();
            let (mut ws_tx, mut ws_rx) = ws.split();

            let client_id = Uuid::new_v4();
            let (tx, mut rx) = mpsc::channel::<String>(32);
            let limiter: rate_limit::ClientRateLimiter = rate_limit::new_limiter(5);

            // Writer task
            tokio::spawn(async move {
                while let Some(msg) = rx.recv().await {
                    let _ = ws_tx.send(msg.into()).await;
                }
            });

            // Expect AUTH first
            let auth_msg = match ws_rx.next().await {
                Some(Ok(msg)) => msg,
                _ => return,
            };

            let username = match serde_json::from_str::<protocol::ClientMessage>(auth_msg.to_text().unwrap()) {
                Ok(protocol::ClientMessage::AUTH { token }) => match auth.authenticate(&token).await {
                    Some(user) => user,
                    None => return,
                },
                _ => return,
            };

            clients.insert(
                client_id,
                types::ClientHandle {
                    username: username.clone(),
                    tx: tx.clone(),
                }
            );

            let _ = tx
                .send(json!(protocol::ServerMessage::SYSTEM {
                    message: format!("Welcome {}", username)
                })
                    .to_string())
                .await;

            while let Some(Ok(msg)) = ws_rx.next().await {
                if limiter.check().is_err() {
                    let _ = tx
                        .send(json!(protocol::ServerMessage::ERROR {
                            message: "Rate limit exceeded".into()
                        })
                            .to_string())
                        .await;
                    continue;
                }

                let Ok(parsed) = serde_json::from_str::<protocol::ClientMessage>(msg.to_text().unwrap()) else {
                    continue;
                };

                match parsed {
                    protocol::ClientMessage::JOIN { room } => rooms.join(&room, client_id),
                    protocol::ClientMessage::LEAVE { room } => rooms.leave(&room, client_id),
                    protocol::ClientMessage::SAY { room, message } => {
                        for member in rooms.members(&room) {
                            if let Some(client) = clients.get(&member) {
                                let _ = client.tx.send(
                                    json!(protocol::ServerMessage::CHAT {
                                        room: room.clone(),
                                        from: username.clone(),
                                        message: message.clone()
                                    })
                                        .to_string()
                                ).await;
                            }
                        }
                    }
                    protocol::ClientMessage::LIST => {
                        let users = clients.iter()
                            .map(|c| c.username.clone())
                            .collect();

                        let _ = tx
                            .send(json!(protocol::ServerMessage::USERS { users }).to_string())
                            .await;
                    }
                    protocol::ClientMessage::UPDATE { username: new } => {
                        if let Some(mut client) = clients.get_mut(&client_id) {
                            client.username = new;
                        }
                    }
                    _ => {}
                }
            }

            clients.remove(&client_id);
        });
    }

    Ok(())
}
