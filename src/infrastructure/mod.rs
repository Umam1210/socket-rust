// src/infrastructure/mod.rs

use crate::application::ChatRepository;
use crate::domain::ChatRoom;
use std::sync::Arc;
use tokio::sync::Mutex;

// Implementasi repository menggunakan memori
#[derive(Debug, Clone)]
pub struct InMemoryChatRepository {
    chatroom: Arc<Mutex<ChatRoom>>,
}

impl InMemoryChatRepository {
    pub fn new() -> Self {
        Self {
            chatroom: Arc::new(Mutex::new(ChatRoom::default())),
        }
    }
}

impl ChatRepository for InMemoryChatRepository {
    fn get_chatroom(&self) -> Arc<Mutex<ChatRoom>> {
        self.chatroom.clone()
    }
}