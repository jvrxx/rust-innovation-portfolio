# Rust Innovation Portfolio

Portofolio ini berisi lima demo/prototipe untuk mengeksplorasi Rust di area
CLI, backend HTTP, WebAssembly, invoice lokal, dan embedded. Setiap demo adalah
aplikasi Cargo terpisah; repo ini belum berupa satu workspace dan tidak
menyediakan sistem pembayaran atau firmware produksi.

## Isi repo

| Demo | Lokasi | Status dan batasan |
|---|---|---|
| Enkripsi file CLI | `demos/cli-automation` | ChaCha20-Poly1305 dengan nonce acak; file dibaca seluruhnya ke memori. Demo, bukan format backup produksi. |
| Payment API | `demos/microservice-backend` | Axum, API lokal dan penyimpanan in-memory; transaksi selalu simulasi, bukan pembayaran sungguhan. |
| Dashboard WASM | `demos/wasm-dashboard` | Aplikasi Yew sederhana dengan tombol penghitung; belum ada WebSocket atau analitik real-time. |
| Nota Lokal | `demos/nota-lokal` | Prototipe invoice IDR local-first; cetak/Simpan PDF dari browser, bukan e-Faktur atau sistem akuntansi. |
| Sensor embedded | `demos/embedded-sensor` | `no_std` dengan ADC dan LED placeholder; belum terhubung ke perangkat atau driver sensor. |

Dokumen `jobdesk-*.md` menggambarkan visi/jobdesk, bukan bukti hasil benchmark
atau operasi produksi. Lihat [spesifikasi dan batasan](docs/PROJECT_SPECIFICATION.md)
untuk detail teknis per demo.

Ikuti [tutorial demo langkah demi langkah](docs/DEMO_TUTORIAL.md) untuk
menjalankan CLI, API, dashboard WASM, dan pemeriksaan firmware embedded.
Tutorial Nota Lokal juga ada di sana; hipotesis produk dan cara menguji peluang
usahanya dijelaskan di [dokumen peluang produk](docs/PRODUCT_HYPOTHESIS.md).

## Mulai cepat

Pasang Rust stable melalui rustup, lalu dari direktori repo jalankan demo yang
diinginkan:

```sh
cargo run --manifest-path demos/cli-automation/Cargo.toml -- --help
cargo run --manifest-path demos/microservice-backend/Cargo.toml
cargo test --manifest-path demos/wasm-dashboard/Cargo.toml
```

Server API lokal tersedia di `http://127.0.0.1:3000`. Perintah build, target
embedded/WASM, pengujian, dan ekstensi editor dijelaskan di
[panduan pengembangan](docs/DEVELOPMENT.md).

## Kontribusi dan fork

Ikuti [panduan fork](docs/FORKING.md) untuk menyiapkan fork. Repo ini belum
menyertakan lisensi; izin penggunaan ulang dan redistribusi harus diklarifikasi
sebelum menerbitkan atau memakai ulang materi.

## Bahasa

Penjelasan Rust umum tersedia di [`about-rust-language.md`](about-rust-language.md).
