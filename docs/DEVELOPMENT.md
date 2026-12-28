# Panduan Pengembangan

## Persiapan

1. Pasang Rust stable menggunakan rustup, termasuk komponen `rustfmt` dan
   `clippy`.
2. Buka root repo di VS Code. Workspace ini menautkan lima manifest Cargo
   melalui `.vscode/settings.json`.
3. Instal ekstensi rekomendasi VS Code. `rust-analyzer` memberikan navigasi,
   pemeriksaan dan format Rust; `Even Better TOML` memvalidasi manifest;
   `Crates` membantu melihat versi dependency; `CodeLLDB` berguna untuk debug
   lokal/native. Debug di target embedded memerlukan debugger/probe yang cocok.
4. Pasang target tambahan hanya untuk demo yang akan dibangun:

   ```sh
   rustup target add wasm32-unknown-unknown
   rustup target add thumbv7em-none-eabihf
   ```

   Untuk demo WASM, pasang `wasm-pack` dan Node.js. Embedded memerlukan toolchain
   linker dan board yang sesuai jika ingin dijalankan di perangkat. Pada WSL,
   Node Windows dapat dipanggil sebagai `node.exe`.

## Build dan test

Jalankan dari root repo. Semua manifest dikelola terpisah:

```sh
cargo fmt --manifest-path demos/cli-automation/Cargo.toml -- --check
cargo fmt --manifest-path demos/microservice-backend/Cargo.toml -- --check
cargo fmt --manifest-path demos/nota-lokal/Cargo.toml -- --check
cargo fmt --manifest-path demos/wasm-dashboard/Cargo.toml -- --check
cargo fmt --manifest-path demos/embedded-sensor/Cargo.toml -- --check

cargo test --manifest-path demos/cli-automation/Cargo.toml
cargo test --manifest-path demos/microservice-backend/Cargo.toml
cargo test --manifest-path demos/nota-lokal/Cargo.toml
cargo test --manifest-path demos/wasm-dashboard/Cargo.toml
cargo check --manifest-path demos/embedded-sensor/Cargo.toml \
  --target thumbv7em-none-eabihf
```

WASM browser build dan smoke test:

```sh
cd demos/wasm-dashboard
wasm-pack build --target web --out-dir . --out-name wasm_dashboard
node smoke_test.mjs
python3 -m http.server 8000
```

Buka `http://127.0.0.1:8000` di browser. Generated JS/WASM dikecualikan dari
Git. `cargo test` untuk embedded sengaja tidak digunakan sebagai tes host;
gunakan target Cortex-M di atas.

Build prototipe invoice secara terpisah:

```sh
cd demos/nota-lokal
wasm-pack build --target web --out-dir pkg --out-name nota_lokal
node.exe smoke_test.mjs
python3 -m http.server 8001
```

Buka `http://127.0.0.1:8001`. Jika Node terpasang di Linux/WSL, gunakan
`node smoke_test.mjs`; jika memakai Node Windows dari WSL, gunakan
`node.exe smoke_test.mjs`.

## Perubahan yang diharapkan

- Tambahkan tes regresi untuk perilaku yang berubah.
- Perbarui dokumentasi spesifikasi jika endpoint, format data, target, atau
  batasan demo berubah.
- Jangan menambahkan kredensial, file data pengguna, artefak build, atau klaim
  benchmark tanpa metode dan hasil yang dapat diulang.
- Jaga setiap demo tetap dapat dibangun dengan manifestnya sendiri. Root
  workspace baru boleh ditambahkan jika semua target embedded/WASM dan default
  command diverifikasi.

## VS Code

Workspace merekomendasikan:

- `rust-lang.rust-analyzer` — language server, diagnostics, formatting Rust.
- `tamasfe.even-better-toml` — dukungan TOML dan Cargo manifest.
- `serayuzgur.crates` — informasi dependency/version Cargo.
- `vadimcn.vscode-lldb` — debugger CodeLLDB untuk target native yang didukung.
- `ms-vscode-remote.remote-wsl` — membuka workspace ini di distro Ubuntu WSL,
  sehingga terminal/editor memakai toolchain Rust Linux yang sama.

`rust-analyzer.linkedProjects` sudah menunjuk semua Cargo manifest demo.
Ekstensi rekomendasi dapat diinstal dari panel Extensions dengan memilih
"Install Workspace Recommended Extensions".

Tutorial untuk mencoba tiap demo tersedia di
[DEMO_TUTORIAL.md](DEMO_TUTORIAL.md).
