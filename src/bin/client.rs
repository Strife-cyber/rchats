use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::error::Error;
use std::io::{self, BufRead};
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let stream = TcpStream::connect("127.0.0.1:8080").await?;
    println!("Connected to server as {:?}", stream);

    let (mut reader, mut writer) = stream.into_split();

    // Task 1: read from server
    tokio::spawn(async move {
        let mut buf = [0u8; 1024];
        loop {
            match reader.read(&mut buf).await {
                Ok(0) => {
                    println!("Server closed connection");
                    return;
                }
                Ok(n) => {
                    print!("{}", String::from_utf8_lossy(&buf[..n]));
                }
                Err(e) => {
                    eprintln!("Read error: {}", e);
                    return;
                }
            }
        }
    });

    // Task 2: send stdin to server
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        writer.write_all(line.as_bytes()).await?;
        writer.write_all(b"\n").await?;
    }

    Ok(())
}