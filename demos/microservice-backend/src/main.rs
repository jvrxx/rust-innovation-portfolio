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
    amount_minor_units: i64,
    currency: String,
    status: String,
}

// Request dari client: tidak perlu kirim id
#[derive(Deserialize)]
struct CreatePaymentRequest {
    amount_minor_units: i64,
    currency: String,
}

fn is_valid_payment(payload: &CreatePaymentRequest) -> bool {
    payload.amount_minor_units > 0
        && payload.currency.len() == 3
        && payload
            .currency
            .bytes()
            .all(|byte| byte.is_ascii_uppercase())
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
  const status = document.getElementById('health');
  try {
    const r = await fetch('/health');
    if (!r.ok) throw new Error('HTTP ' + r.status);
    status.textContent = await r.text();
    status.classList.add('ok');
  } catch (error) {
    status.textContent = 'Layanan tidak tersedia: ' + String(error);
  }
}
async function createPayment() {
  const output = document.getElementById('out');
  try {
    const r = await fetch('/payments', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ amount_minor_units: 10000, currency: 'USD' })
    });
    const result = await r.json();
    if (!r.ok) throw new Error(JSON.stringify(result));
    output.textContent = JSON.stringify(result, null, 2);
    await loadPayments();
  } catch (error) {
    output.textContent = 'Gagal membuat transaksi: ' + String(error);
  }
}
async function loadPayments() {
  const container = document.getElementById('tx');
  try {
    const r = await fetch('/payments');
    if (!r.ok) throw new Error('HTTP ' + r.status);
    const txs = await r.json();
    if (!Array.isArray(txs)) throw new Error('Respons API tidak valid');
    container.replaceChildren();
    if (!txs.length) {
      container.textContent = 'belum ada transaksi';
      return;
    }

    const headers = ['id', 'amount_minor_units', 'currency', 'status'];
    const table = document.createElement('table');
    const head = table.createTHead().insertRow();
    for (const label of headers) {
      const cell = document.createElement('th');
      cell.textContent = label;
      head.appendChild(cell);
    }
    const body = table.createTBody();
    for (const transaction of txs) {
      const row = body.insertRow();
      for (const field of headers) {
        row.insertCell().textContent = String(transaction[field] ?? '');
      }
    }
    container.appendChild(table);
  } catch (error) {
    container.textContent = 'Gagal memuat transaksi: ' + String(error);
  }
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
) -> Result<Json<Transaction>, (StatusCode, &'static str)> {
    if !is_valid_payment(&payload) {
        return Err((
            StatusCode::BAD_REQUEST,
            "amount_minor_units harus positif dan currency harus 3 huruf ASCII kapital",
        ));
    }

    let mut txs = state.transactions.lock().await;
    let mut next_id = state.next_id.lock().await;

    let new_tx = Transaction {
        id: *next_id,
        amount_minor_units: payload.amount_minor_units,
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

fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/payments", post(create_payment))
        .route("/payments", get(list_transactions))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let app = app(AppState::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("🚀 Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::{app, is_valid_payment, AppState, CreatePaymentRequest};
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    async fn post_payment(body: &str) -> StatusCode {
        let response = app(AppState::default())
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/payments")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_owned()))
                    .unwrap(),
            )
            .await
            .unwrap();

        response.status()
    }

    #[test]
    fn accepts_positive_minor_units_and_uppercase_currency() {
        let payload = CreatePaymentRequest {
            amount_minor_units: 10_000,
            currency: "USD".to_string(),
        };

        assert!(is_valid_payment(&payload));
    }

    #[test]
    fn rejects_nonpositive_amounts_and_invalid_currency_codes() {
        for amount_minor_units in [0, -1] {
            assert!(!is_valid_payment(&CreatePaymentRequest {
                amount_minor_units,
                currency: "USD".to_string(),
            }));
        }

        for currency in ["usd", "US", "US1", "EURO"] {
            assert!(!is_valid_payment(&CreatePaymentRequest {
                amount_minor_units: 1,
                currency: currency.to_string(),
            }));
        }
    }

    #[tokio::test]
    async fn payment_endpoint_accepts_valid_requests_and_rejects_invalid_values() {
        assert_eq!(
            post_payment(r#"{"amount_minor_units":10000,"currency":"USD"}"#).await,
            StatusCode::OK
        );
        assert_eq!(
            post_payment(r#"{"amount_minor_units":-1,"currency":"USD"}"#).await,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            post_payment(r#"{"amount_minor_units":10000,"currency":"usd"}"#).await,
            StatusCode::BAD_REQUEST
        );
    }
}
