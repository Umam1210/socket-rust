// src/application/mod.rs

use crate::domain::{RoomId, UserId};
use serde::{Deserialize, Serialize};

// --- Perintah yang bisa dikirim oleh KLIEN ---
// Menambahkan `tag` akan membuat JSON lebih mudah di-parse di frontend
#[derive(Debug, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum ClientCommand {
    Register { username: UserId },
    SendDirect { to: UserId, content: String },
    JoinGroup { group_id: RoomId },
    SendToGroup { group_id: RoomId, content: String },
}

// --- Struktur data untuk jenis-jenis pesan ---
#[derive(Debug, Clone, Serialize)]
pub struct DirectMessage {
    pub id: String,
    pub from: UserId,
    pub to: UserId,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct GroupMessage {
    pub id: String,
    pub from: UserId,
    pub group_id: RoomId,
    pub content: String,
}

// --- Respons yang dikirim oleh SERVER ---
#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub enum ServerResponse {
    Registered { success: bool, message: String },
    MessageDirect(DirectMessage),
    MessageGroup(GroupMessage),
    Error(String),
}

// Catatan:
// Semua struct dan trait yang berhubungan dengan `ChatService` dan `ChatRepository`
// telah dihapus. Logika mereka telah digantikan oleh `AppState` di `main.rs`
// untuk menangani state yang lebih dinamis seperti DM dan grup.