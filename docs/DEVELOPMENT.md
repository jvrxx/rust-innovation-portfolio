# Panduan Pengembangan Nota Lokal

## Persiapan

- Rust stable dengan komponen `rustfmt` dan `clippy`.
- Target `wasm32-unknown-unknown` dan `wasm-pack` untuk build browser.
- Node.js opsional untuk smoke test. Pada setup WSL laptop ini, gunakan
  `node.exe` bila Node Linux belum dipasang.
- VS Code direkomendasikan dengan `rust-analyzer`, `Even Better TOML`, `Crates`,
  `CodeLLDB`, dan `Remote - WSL`. Manifest Nota Lokal sudah tertaut di
  `.vscode/settings.json`.

## Format, test, lint

Jalankan dari root repo:

```sh
cargo fmt --manifest-path demos/nota-lokal/Cargo.toml -- --check
cargo test --manifest-path demos/nota-lokal/Cargo.toml
cargo clippy --manifest-path demos/nota-lokal/Cargo.toml --all-targets -- -D warnings
```

## Build dan jalankan di browser

```sh
cd demos/nota-lokal
wasm-pack build --target web --out-dir pkg --out-name nota_lokal
node.exe smoke_test.mjs
python3 -m http.server 8001
```

Gunakan `node smoke_test.mjs` bila Node berjalan di Linux/WSL. Buka
`http://127.0.0.1:8001`; hentikan server static dengan Ctrl+C. Berkas WASM
hasil build di `pkg/` diabaikan Git dan bisa dibuat ulang.

## Batasan dan kontribusi

Draft hanya tersimpan di browser yang sama; jangan masukkan data klien sensitif.
Tarif pajak bukan saran pajak. Nota Lokal belum e-Faktur, bukan sistem
akuntansi, dan belum punya arsip banyak invoice. Baca
[spesifikasi](PROJECT_SPECIFICATION.md) dan
[tutorial](DEMO_TUTORIAL.md) sebelum mengubah alur.

Tambahkan tes untuk perilaku baru, perbarui spesifikasi/tutorial, dan jangan
commit data pengguna, kredensial, atau artefak build.
