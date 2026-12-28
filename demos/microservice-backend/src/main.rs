use axum::{
    routing::{get, post},
    Router,
    Json,
    extract::State,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_http::trace::TraceLayer;

#[derive(Clone, Default)]
struct AppState {
    transactions: Arc<Mutex<Vec<Transaction>>>,
    next_id: Arc<Mutex<usize>>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Transaction {
    id: usize,
    amount: f64,
    currency: String,
    status: String,
}

// Request dari client: tidak perlu kirim id
#[derive(Deserialize)]
struct CreatePaymentRequest {
    amount: f64,
    currency: String,
}

async fn health() -> &'static str {
    "OK - Payment Microservice running"
}

async fn create_payment(
    State(state): State<AppState>,
    Json(payload): Json<CreatePaymentRequest>,
) -> Result<Json<Transaction>, StatusCode> {
    let mut txs = state.transactions.lock().await;
    let mut next_id = state.next_id.lock().await;

    let new_tx = Transaction {
        id: *next_id,
        amount: payload.amount,
        currency: payload.currency,
        status: "completed".to_string(),
    };

    *next_id += 1;
    txs.push(new_tx.clone());

    Ok(Json(new_tx))
}

async fn list_transactions(State(state): State<AppState>) -> Json<Vec<Transaction>> {
    let txs = state.transactions.lock().await;
    Json(txs.clone())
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