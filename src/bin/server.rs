use std::error::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, TcpListener};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Server listening on port 127.0.0.1:8080");

    loop {
        let (mut socket, addr) = listener.accept().await?;
        println!("New connection from {:?}", addr);
        reply("Hello client!", &mut socket).await?;

        tokio::spawn(async move {
            let mut buf = [0u8; 1024];

            loop {
                let n = match socket.read(&mut buf).await {
                    Ok(0) => {
                        println!("Client {} disconnected", addr);
                        return;
                    }
                    Ok(n) => n,
                    Err(e) => {
                        eprintln!("Error reading from {}: {:?}", addr, e);
                        return;
                    }
                };

                let msg = String::from_utf8_lossy(&buf[..n]);
                println!("Received from {}: {}", addr, msg);
            }
        });
    }
}

async fn reply(msg: &str, socket: &mut TcpStream) -> Result<(), Box<dyn Error>> {
    socket.write_all(format!("{}\n", msg).as_bytes()).await?;
    Ok(())
}
