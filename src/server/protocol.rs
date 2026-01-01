// ================================
// protocol.rs
// ================================
//! JSON message protocol.

use serde::{Serialize, Deserialize};

/// Messages sent **from client to server**
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "UPPERCASE")]
pub enum ClientMessage {
    /// First message: authenticate using a token or password.
    AUTH { token: String },
    /// Join a chat room.
    JOIN { room: String },
    /// Leave a chat room.
    LEAVE { room: String },
    /// Broadcast a message to a room.
    SAY { room: String, message: String },
    /// Update username.
    UPDATE { username: String },
    /// Request list of users.
    LIST,
}

/// Messages sent **from server to client**.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "UPPERCASE")]
pub enum ServerMessage {
    SYSTEM { message: String },
    CHAT { room: String, from: String, message: String },
    USERS { users: Vec<String> },
    ERROR { message: String },
}



