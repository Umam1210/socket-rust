// src/main.rs

mod application;
mod domain;

use application::{ClientCommand, DirectMessage, GroupMessage, ServerResponse};
use domain::{RoomId, UserId};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
    routing::get,
    Router,
};
use dashmap::DashMap;
use futures_util::{sink::SinkExt, stream::StreamExt};
use std::{collections::HashSet, sync::Arc};
use tokio::sync::mpsc;
use tower_http::cors::{Any, CorsLayer};
use uuid::Uuid;

// Sender untuk mengirim pesan ke satu klien
type ClientTx = mpsc::UnboundedSender<Message>;

// State aplikasi yang akan di-share
#[derive(Debug, Default)]
struct AppState {
    clients: DashMap<UserId, ClientTx>,
    rooms: DashMap<RoomId, HashSet<UserId>>,
}

#[tokio::main]
async fn main() {
    let app_state = Arc::new(AppState::default());
    let cors = CorsLayer::new().allow_origin(Any);

    let app = Router::new()
        .route("/ws", get(websocket_handler))
        .with_state(app_state)
        .layer(cors);

    println!("✅ Server canggih berjalan di ws://127.0.0.1:8080/ws");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut socket_sender, mut socket_receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();

    // Task untuk meneruskan pesan dari channel internal ke WebSocket client
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if socket_sender.send(msg).await.is_err() {
                break;
            }
        }
    });

    // --- Langkah 1: Proses Registrasi ---
    let user_id = match socket_receiver.next().await {
        Some(Ok(Message::Text(text))) => {
            if let Ok(ClientCommand::Register { username }) = serde_json::from_str(&text) {
                // Cek jika username sudah dipakai
                if state.clients.contains_key(&username) {
                    let _ = tx.send(Message::Text(serde_json::to_string(&ServerResponse::Registered {
                        success: false,
                        message: "Username sudah dipakai.".to_string(),
                    }).unwrap()));
                    return; // Tutup koneksi
                }

                // Simpan user dan kirim konfirmasi
                state.clients.insert(username.clone(), tx.clone());
                println!("User '{}' terdaftar.", username);
                let _ = tx.send(Message::Text(serde_json::to_string(&ServerResponse::Registered {
                    success: true,
                    message: "Registrasi berhasil.".to_string(),
                }).unwrap()));
                username
            } else {
                // Pesan pertama bukan registrasi, tolak koneksi
                let _ = tx.send(Message::Text(serde_json::to_string(&ServerResponse::Error(
                    "Pesan pertama harus registrasi.".to_string(),
                )).unwrap()));
                return;
            }
        }
        _ => return, // Klien terputus sebelum registrasi
    };

    // --- Langkah 2: Loop Utama untuk Memproses Perintah ---
    while let Some(Ok(Message::Text(text))) = socket_receiver.next().await {
        match serde_json::from_str::<ClientCommand>(&text) {
            Ok(cmd) => process_command(cmd, &user_id, &state, &tx).await,
            Err(_) => {
                let resp = ServerResponse::Error("Format perintah tidak valid.".to_string());
                if let Ok(json_resp) = serde_json::to_string(&resp) {
                    // Kirim error ke klien yang bersangkutan
                    tx.send(Message::Text(json_resp)).ok();
                }
            }
        }
    }

    // --- Langkah 3: Cleanup Saat Koneksi Terputus ---
    println!("User '{}' terputus.", user_id);
    state.clients.remove(&user_id);
    state.rooms.iter_mut().for_each(|mut room| {
        room.value_mut().remove(&user_id);
    });
}

async fn process_command(cmd: ClientCommand, from_user: &UserId, state: &Arc<AppState>, tx: &ClientTx) {
    match cmd {
        ClientCommand::SendDirect { to, content } => {
            let msg = DirectMessage {
                id: Uuid::new_v4().to_string(), from: from_user.clone(), to: to.clone(), content,
            };
            if let Some(recipient_tx) = state.clients.get(&to) {
                let resp = ServerResponse::MessageDirect(msg);
                if let Ok(json_resp) = serde_json::to_string(&resp) {
                    recipient_tx.send(Message::Text(json_resp)).ok();
                }
            }
        }
        ClientCommand::JoinGroup { group_id } => {
            state.rooms.entry(group_id.clone()).or_default().insert(from_user.clone());
            println!("User '{}' bergabung ke grup '{}'", from_user, group_id);
            // Kirim konfirmasi ke user yang baru bergabung
            let resp = ServerResponse::Error(format!("Anda berhasil bergabung ke grup '{}'", group_id));
            if let Ok(json_resp) = serde_json::to_string(&resp) {
                tx.send(Message::Text(json_resp)).ok();
            }
        }
        ClientCommand::SendToGroup { group_id, content } => {
            let msg = GroupMessage {
                id: Uuid::new_v4().to_string(), from: from_user.clone(), group_id: group_id.clone(), content,
            };
            if let Some(group) = state.rooms.get(&group_id) {
                let resp = ServerResponse::MessageGroup(msg);
                if let Ok(json_resp) = serde_json::to_string(&resp) {
                    for member_id in group.value().iter() {
                        if let Some(member_tx) = state.clients.get(member_id) {
                            // Jangan kirim ke diri sendiri jika tidak perlu, tapi untuk chat grup biasanya perlu
                            member_tx.send(Message::Text(json_resp.clone())).ok();
                        }
                    }
                }
            }
        }
        ClientCommand::Register { .. } => {
            // User mencoba registrasi dua kali, kirim error
            let resp = ServerResponse::Error("Anda sudah terdaftar.".to_string());
            if let Ok(json_resp) = serde_json::to_string(&resp) {
                 tx.send(Message::Text(json_resp)).ok();
            }
        }
    }
}