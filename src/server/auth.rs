// ================================
// auth.rs
// ================================
//! Authentication module.
//!
//! Replace this with DB / OAuth / JWT later.

use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;

/// Simple in-memory token store.
#[derive(Clone, Default)]
pub struct AuthService {
    tokens: Arc<RwLock<HashMap<String, String>>>, // token -> username
}

impl AuthService {
    /// Create a new auth service
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Register a token (demo purpose).
    pub async fn register(&self, token: &str, username: &str) {
        self.tokens
            .write()
            .await
            .insert(token.to_string(), username.to_string());
    }
    
    /// Validate token and return username.
    pub async fn authenticate(&self, token: &str) -> Option<String> {
        self.tokens.read().await.get(token).cloned()
    }
}


