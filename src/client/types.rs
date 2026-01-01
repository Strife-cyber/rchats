// ================================
// types.rs
// ================================
use serde::{Deserialize, Serialize};

/// Messages client sends to the server
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "UPPERCASE")]
pub enum ClientMessage {
    AUTH { token: String },
    JOIN { room: String },
    LEAVE { room: String },
    SAY { room: String, message: String },
    UPDATE { username: String },
    LIST,
}

/// Messages server sends to the client
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "UPPERCASE")]
pub enum ServerMessage {
    SYSTEM { message: String },
    CHAT { room: String, from: String, message: String },
    USERS { users: Vec<String> },
    ERROR { message: String },
}
