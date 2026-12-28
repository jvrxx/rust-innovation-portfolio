use axum::{
    routing::{get, post},
    Router,
    Json,
    extract::State,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_http::trace::TraceLayer;

#[derive(Clone, Default)]
struct AppState {
    transactions: Arc<Mutex<Vec<Transaction>>>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Transaction {
    id: usize,
    amount: f64,
    currency: String,
    status: String,
}

async fn health() -> &'static str {
    "OK - Payment Microservice running"
}

async fn create_payment(
    State(state): State<AppState>,
    Json(payload): Json<Transaction>,
) -> Json<Transaction> {
    let mut tx = state.transactions.lock().await;
    let new_tx = Transaction {
        id: tx.len() + 1,
        amount: payload.amount,
        currency: payload.currency,
        status: "completed".to_string(),
    };
    tx.push(new_tx.clone());
    Json(new_tx)
}

async fn list_transactions(State(state): State<AppState>) -> Json<Vec<Transaction>> {
    let tx = state.transactions.lock().await;
    Json(tx.clone())
}

#[tokio::main]
async fn main() {
    let state = AppState::default();

    let app = Router::new()
        .route("/health", get(health))
        .route("/payments", post(create_payment))
        .route("/payments", get(list_transactions))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("🚀 Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}