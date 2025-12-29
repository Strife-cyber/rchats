use std::collections::{HashMap};
use std::error::Error;
use std::sync::Arc;
use tokio::sync::{Mutex};
use tokio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener};

type Clients = Arc<Mutex<HashMap<std::net::SocketAddr, Arc<Mutex<tokio::net::tcp::OwnedWriteHalf>>>>>;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    let clients: Clients = Arc::new(Mutex::new(HashMap::new()));

    println!("Server listening on port 127.0.0.1:8080");

    loop {
        let (mut socket, addr) = listener.accept().await?;

        println!("New connection from {:?}", addr);
        reply("Hello client!", &mut socket).await?;

        let (mut reader, writer) = socket.into_split();

        // Register client
        clients.lock().await.insert(addr, Arc::new(Mutex::new(writer))); //unwrap not good

        let clients_clone = Arc::clone(&clients);

        tokio::spawn(async move {
            let mut buf = [0u8; 1024];

            loop {
                let n = match reader.read(&mut buf).await {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(_) => break
                };

                let msg = format!("<{}>: <{}>", addr, String::from_utf8_lossy(&buf[..n]));

                // Broadcast
                let writers: Vec<_> = {
                    let clients = clients_clone.lock().await;
                    clients
                        .iter()
                        .filter(|(other_addr, _)| **other_addr != addr)
                        .map(|(_, writer)| Arc::clone(writer))
                        .collect()
                };

                for writer in writers {
                    let mut w = writer.lock().await;
                    let _ = reply(&msg, &mut *w).await;
                }
            }

            println!("{} disconnected", addr);
            clients_clone.lock().await.remove(&addr);
        });
    }
}

async fn reply<W>(msg: &str, socket: &mut W) -> Result<(), Box<dyn Error>>
where
    W: AsyncWrite + Unpin,
{
    socket.write_all(format!("{}\n", msg).as_bytes()).await?;
    Ok(())
}
