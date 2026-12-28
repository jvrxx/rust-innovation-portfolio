use axum::{
    extract::State,
    http::StatusCode,
    response::Html,
    routing::{get, post},
    Json, Router,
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

/// Landing page supaya `http://localhost:3000/` tidak 404 kosong (layar putih),
/// sekaligus jadi playground kecil untuk mendemokan API-nya dari browser.
async fn root() -> Html<&'static str> {
    Html(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Payment Microservice — Axum</title>
<style>
  body { font-family: system-ui, sans-serif; max-width: 760px; margin: 2rem auto; padding: 0 1rem; background:#f7f7f9; color:#222; }
  h1 { font-size: 1.5rem; }
  .card { background:#fff; border:1px solid #ddd; border-radius:8px; padding:1.2rem; margin-bottom:1rem; box-shadow:0 1px 3px rgba(0,0,0,.08); }
  code, pre { background:#f1f1f4; padding:.15rem .4rem; border-radius:4px; }
  button { background:#4f46e5; color:#fff; border:0; padding:.5rem 1rem; border-radius:6px; cursor:pointer; font-size:.95rem; }
  button:hover { background:#4338ca; }
  table { border-collapse: collapse; width:100%; }
  th, td { border:1px solid #ddd; padding:.4rem .6rem; text-align:left; font-size:.9rem; }
  th { background:#f1f1f4; }
  .ok { color:#15803d; font-weight:600; }
  .muted { color:#666; font-size:.85rem; }
</style>
</head>
<body>
  <h1>💳 Payment Microservice <span class="muted">(Rust + Axum)</span></h1>

  <div class="card">
    <b>GET /health</b> — <span id="health" class="muted">checking…</span>
  </div>

  <div class="card">
    <b>POST /payments</b> — buat transaksi baru<br><br>
    <button onclick="createPayment()">Kirim pembayaran $100 USD</button>
    <button onclick="loadPayments()">Muat daftar transaksi</button>
    <pre id="out" style="margin-top:1rem;min-height:1.5em"></pre>
  </div>

  <div class="card">
    <b>GET /payments</b> — daftar transaksi<br>
    <div id="tx" class="muted">belum dimuat</div>
  </div>

<script>
async function checkHealth() {
  const r = await fetch('/health');
  document.getElementById('health').innerHTML = '<span class="ok">' + await r.text() + '</span>';
}
async function createPayment() {
  const r = await fetch('/payments', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ amount: 100.0, currency: 'USD' })
  });
  const j = await r.json();
  document.getElementById('out').textContent = JSON.stringify(j, null, 2);
  loadPayments();
}
async function loadPayments() {
  const r = await fetch('/payments');
  const txs = await r.json();
  if (!txs.length) { document.getElementById('tx').textContent = 'belum ada transaksi'; return; }
  let html = '<table><tr><th>id</th><th>amount</th><th>currency</th><th>status</th></tr>';
  for (const t of txs) html += `<tr><td>${t.id}</td><td>${t.amount}</td><td>${t.currency}</td><td>${t.status}</td></tr>`;
  document.getElementById('tx').innerHTML = html + '</table>';
}
checkHealth();
</script>
</body>
</html>"#,
    )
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
        .route("/", get(root))
        .route("/health", get(health))
        .route("/payments", post(create_payment))
        .route("/payments", get(list_transactions))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("🚀 Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
