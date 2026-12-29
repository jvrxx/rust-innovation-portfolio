# Nota Lokal

Prototipe invoice IDR berbasis Rust/Yew yang berjalan di browser. Buat draft,
lihat total, simpan otomatis di browser yang sama, lalu cetak atau simpan PDF.
Tidak ada akun, backend, atau pengiriman isi invoice ke server.

Ini belum e-Faktur atau software akuntansi dan belum membuktikan permintaan
pasar. Draft lokal bukan backup terjamin. Lihat [spesifikasi dan batasan](docs/PROJECT_SPECIFICATION.md)
serta [hipotesis dan rencana uji pasar](docs/PRODUCT_HYPOTHESIS.md).

## Jalankan demo

Pasang Rust stable, target WASM, dan `wasm-pack`, lalu dari root repo:

```sh
rustup target add wasm32-unknown-unknown
cd demos/nota-lokal
wasm-pack build --target web --out-dir pkg --out-name nota_lokal
python3 -m http.server 8001
```

Buka `http://127.0.0.1:8001`. Untuk smoke test, jalankan `node smoke_test.mjs`
atau `node.exe smoke_test.mjs` bila Node hanya tersedia dari Windows/WSL.
Tutorial lengkap ada di [docs/DEMO_TUTORIAL.md](docs/DEMO_TUTORIAL.md).

## Pengembangan

Perintah format, test, Clippy, rekomendasi ekstensi VS Code, dan panduan fork
ada di [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) dan
[docs/FORKING.md](docs/FORKING.md). Dua kekurangan yang sudah direproduksi
dicatat sebagai [issue #4](https://github.com/jvrxx/rust-innovation-portfolio/issues/4)
dan [issue #5](https://github.com/jvrxx/rust-innovation-portfolio/issues/5).

Repo ini belum menyertakan lisensi. Klarifikasi izin penggunaan ulang dan
redistribusi sebelum memublikasikan fork.
