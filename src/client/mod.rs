mod types;
mod ws_client;

use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::io::{self, AsyncBufReadExt, BufReader};

pub async fn start() -> anyhow::Result<()> {
    // Channel for sending user input to the command processor
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    // Spawn stdin reader task
    let stdin_tx = tx.clone();
    tokio::spawn(async move {
        let stdin = io::stdin();
        let reader = BufReader::new(stdin);
        let mut lines = reader.lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if stdin_tx.send(line).is_err() {
                break;
            }
        }
    });

    // Shared optional client (starts as None)
    let mut client: Option<Arc<ws_client::WsClient>> = None;

    println!("Interactive chat client. Type /help for commands.");

    // Main command processor
    while let Some(cmd) = rx.recv().await {
        let cmd = cmd.trim();
        if cmd.is_empty() { continue; }

        if cmd.starts_with('/') {
            let parts: Vec<&str> = cmd.splitn(3, ' ').collect();
            match parts[0] {
                "/connect" if parts.len() > 2 => {
                    let url = parts[1];
                    let token = parts[2];
                    match ws_client::WsClient::connect(url, token).await {
                        Ok(c) => {
                            println!("Connected to server at {}!", url);
                            let arc_client = Arc::new(c);

                            // Spawn listener task
                            let listener_client = Arc::clone(&arc_client);
                            tokio::spawn(async move {
                                listener_client.listen(|msg| {
                                    match msg {
                                        types::ServerMessage::SYSTEM { message } => println!("[SYSTEM] {}", message),
                                        types::ServerMessage::CHAT { room, from, message } => println!("[{}][{}] {}", room, from, message),
                                        types::ServerMessage::USERS { users } => println!("[USERS] {:?}", users),
                                        types::ServerMessage::ERROR { message } => eprintln!("[ERROR] {}", message),
                                    }
                                }).await;
                            });

                            client = Some(arc_client);
                        }
                        Err(e) => {
                            eprintln!("Failed to connect: {}", e);
                        }
                    }
                }

                "/join" if parts.len() > 1 => {
                    if let Some(c) = &client {
                        c.join(parts[1]).await?;
                    } else {
                        println!("Not connected. Use /connect first.");
                    }
                }

                "/leave" if parts.len() > 1 => {
                    if let Some(c) = &client {
                        c.leave(parts[1]).await?;
                    } else {
                        println!("Not connected. Use /connect first.");
                    }
                }

                "/say" if parts.len() > 2 => {
                    if let Some(c) = &client {
                        c.say(parts[1], parts[2]).await?;
                    } else {
                        println!("Not connected. Use /connect first.");
                    }
                }

                "/update" if parts.len() > 1 => {
                    if let Some(c) = &client {
                        c.update_username(parts[1]).await?;
                    } else {
                        println!("Not connected. Use /connect first.");
                    }
                }

                "/list" => {
                    if let Some(c) = &client {
                        c.list_users().await?;
                    } else {
                        println!("Not connected. Use /connect first.");
                    }
                }

                "/help" => {
                    println!("/connect <url> <token> - Connect to server");
                    println!("/join <room>          - Join a room");
                    println!("/leave <room>         - Leave a room");
                    println!("/say <room> <message> - Send message");
                    println!("/update <username>    - Update username");
                    println!("/list                 - List users");
                    println!("/help                 - Show this help");
                }

                unknown => {
                    println!("Unknown command: {}. Type /help for commands.", unknown);
                }
            }
        } else {
            println!("Commands must start with '/'. Type /help for commands.");
        }
    }

    Ok(())
}
