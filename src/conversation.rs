use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use poise::serenity_prelude::UserId;
use tokio::sync::RwLock;
use tracing::debug;

use crate::gemini::types::Content;

/// Thread-safe store for per-user conversation histories.
#[derive(Clone)]
pub struct ConversationStore {
    inner: Arc<RwLock<HashMap<UserId, Conversation>>>,
    max_history: usize,
    timeout: std::time::Duration,
}

/// A single user's conversation state.
struct Conversation {
    messages: Vec<Content>,
    last_active: Instant,
}

impl ConversationStore {
    /// Create a new conversation store.
    pub fn new(max_history: usize, timeout_minutes: u64) -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            max_history,
            timeout: std::time::Duration::from_secs(timeout_minutes * 60),
        }
    }

    /// Add a user message and return the full history for this user.
    /// Automatically trims old messages if the history exceeds `max_history`.
    pub async fn push_and_get(&self, user_id: UserId, user_msg: &str) -> Vec<Content> {
        let mut store = self.inner.write().await;

        let conv = store.entry(user_id).or_insert_with(|| Conversation {
            messages: Vec::new(),
            last_active: Instant::now(),
        });

        // Check timeout — if expired, reset the conversation
        if conv.last_active.elapsed() > self.timeout {
            debug!(%user_id, "Conversation timed out, resetting");
            conv.messages.clear();
        }

        conv.last_active = Instant::now();
        conv.messages.push(Content::user(user_msg));

        // Trim oldest messages if history is too long
        while conv.messages.len() > self.max_history {
            conv.messages.remove(0);
        }

        conv.messages.clone()
    }

    /// Append the model's response to the user's conversation history.
    pub async fn push_model_response(&self, user_id: UserId, response: &str) {
        let mut store = self.inner.write().await;
        if let Some(conv) = store.get_mut(&user_id) {
            conv.messages.push(Content::model(response));
            conv.last_active = Instant::now();
        }
    }

    /// Clear the conversation history for a specific user.
    pub async fn clear(&self, user_id: UserId) -> bool {
        let mut store = self.inner.write().await;
        store.remove(&user_id).is_some()
    }

    /// Get the number of messages in a user's history.
    pub async fn history_len(&self, user_id: UserId) -> usize {
        let store = self.inner.read().await;
        store.get(&user_id).map_or(0, |c| c.messages.len())
    }

    /// Remove all expired conversations. Call this periodically.
    pub async fn cleanup_expired(&self) {
        let mut store = self.inner.write().await;
        let before = store.len();
        store.retain(|_, conv| conv.last_active.elapsed() < self.timeout);
        let removed = before - store.len();
        if removed > 0 {
            debug!(removed, "Cleaned up expired conversations");
        }
    }
}
