# Chats

A Rust-based chat application featuring real-time messaging, room support, authentication, and rate limiting.

Oh and hey i am online human so this is not some high grade server you can use how you want i was just writing in rust for fun.

## Key Features

- **Real-time Communication**: Built with `tungstenite` for WebSocket support.
- **Chat Rooms**: Organize conversations into separate rooms.
- **Authentication**: Secure user access.
- **Rate Limiting**: Protected by `governor` to prevent abuse.
- **Async Core**: Powered by `tokio` for high performance.

## Usage

### Server

To start the chat server:

```bash
cargo run --bin server
```

The server will start on `127.0.0.1:8080` by default.

### Client

To connect a client to the server:

```bash
cargo run --bin client
```
