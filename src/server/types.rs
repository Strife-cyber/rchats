// ================================
// types.rs
// ================================
//! Shared core types.

use std::sync::Arc;
use dashmap::DashMap;
use tokio::sync::mpsc;

/// Unique identifier for a connected client
pub type ClientId = uuid::Uuid;

/// Thread-safe global client registry
pub type Clients = Arc<DashMap<ClientId, ClientHandle>>;

/// Handle used by the server to communicate with a client
#[derive(Clone)]
pub struct ClientHandle {
    /// Authenticated username
    pub username: String,
    /// Sender to the client's writer task
    pub tx: mpsc::Sender<String>
}
