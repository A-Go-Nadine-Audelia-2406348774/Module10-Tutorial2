use futures_util::{SinkExt, StreamExt};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, Mutex};
use tokio_websockets::{Message, ServerBuilder};

struct AppState {
    tx: broadcast::Sender<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("listening on port 8080");

    let (tx, _) = broadcast::channel(100);
    let state = Arc::new(Mutex::new(AppState { tx }));

    loop {
        let (stream, addr) = listener.accept().await?;
        let state = state.clone();
        tokio::spawn(async move {
            if let Err(e) = process(state, stream, addr).await {
                eprintln!("an error occurred; error = {:?}", e);
            }
        });
    }
}

async fn process(
    state: Arc<Mutex<AppState>>,
    stream: TcpStream,
    addr: SocketAddr,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut ws_stream = ServerBuilder::new().accept(stream).await?;

    let tx = {
        let state = state.lock().await;
        state.tx.clone()
    };
    let mut rx = tx.subscribe();

    ws_stream
        .send(Message::text("Welcome to chat! Type a message".to_string()))
        .await?;

    loop {
        tokio::select! {
            msg = ws_stream.next() => {
                match msg {
                    Some(Ok(msg)) => {
                        if msg.is_text() {
                            if let Some(text) = msg.as_text() {
                                println!("From client {} {:?}", addr, text);
                                let broadcast_msg = format!("{}: {}", addr, text);
                                let _ = tx.send(broadcast_msg);
                            }
                        }
                    }
                    Some(Err(e)) => return Err(e.into()),
                    None => break,
                }
            }
            msg = rx.recv() => {
                let msg = msg?;
                ws_stream.send(Message::text(msg)).await?;
            }
        }
    }
    Ok(())
}