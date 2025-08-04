// src/domain/mod.rs

pub type UserId = String;
pub type RoomId = String;

use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub username: String,
    pub content: String,
    pub timestamp: u64,
}

impl Message {
    pub fn new(username: String, content: String) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        Self { username, content, timestamp }
    }
}

// Entitas utama kita
#[derive(Debug, Default)]
pub struct ChatRoom {
    pub messages: Vec<Message>,
}

impl ChatRoom {
    // Aturan bisnis: menambahkan pesan ke ruangan
    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
    }
}