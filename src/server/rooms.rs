// ================================
// rooms.rs
// ================================
//! Room / channel management.


use std::sync::Arc;
use dashmap::DashMap;
use super::types::ClientId;


/// Thread-safe room registry.
#[derive(Default, Clone)]
pub struct Rooms {
    rooms: Arc<DashMap<String, Vec<ClientId>>>,
}

impl Rooms {
    /// Add a client to a room.
    pub fn join(&self, room: &str, client: ClientId) {
        self.rooms
            .entry(room.to_string())
            .or_default()
            .push(client);
    }


    /// Remove a client from a room.
    pub fn leave(&self, room: &str, client: ClientId) {
        if let Some(mut entry) = self.rooms.get_mut(room) {
            entry.retain(|id| id != &client);
        }
    }


    /// Get all clients in a room.
    pub fn members(&self, room: &str) -> Vec<ClientId> {
        self.rooms
            .get(room)
            .map(|r| r.clone())
            .unwrap_or_default()
    }
}
