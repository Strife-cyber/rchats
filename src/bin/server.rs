use chats::run;

#[tokio::main]
async fn main() {
    let _ = run("127.0.0.1:8080").await;
}
