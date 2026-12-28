# Tutorial Menjalankan Demo

Tutorial ini memakai Bash di Ubuntu/WSL dari root repo. Tiap demo berdiri
sendiri; tidak perlu menjalankan semuanya sekaligus. Batasan dan kontrak lengkap
ada di [spesifikasi proyek](PROJECT_SPECIFICATION.md).

## 0. Persiapan

Pastikan toolchain tersedia:

```sh
rustc --version
cargo --version
```

Jika repo dibuka dari Windows, gunakan ekstensi **WSL** untuk membuka folder
repo di distro Ubuntu, lalu buka terminal terintegrasi di workspace itu.

## 1. CLI enkripsi file

Demo ini mengenkripsi satu file uji, lalu mendekripsinya kembali.

```sh
printf 'contoh file untuk demo Rust\n' > /tmp/portfolio-sample.txt
KEY='0123456789abcdef0123456789abcdef'

cargo run --manifest-path demos/cli-automation/Cargo.toml -- enkripsi \
  --input /tmp/portfolio-sample.txt \
  --output /tmp/portfolio-sample.enc \
  --key "$KEY"

cargo run --manifest-path demos/cli-automation/Cargo.toml -- dekripsi \
  --input /tmp/portfolio-sample.enc \
  --output /tmp/portfolio-restored.txt \
  --key "$KEY"

cmp /tmp/portfolio-sample.txt /tmp/portfolio-restored.txt
```

`cmp` tidak mencetak apa pun bila isi cocok. File terenkripsi memuat nonce
acak, jadi hasilnya berbeda setiap kali dijalankan. Untuk melihat opsi:

```sh
cargo run --manifest-path demos/cli-automation/Cargo.toml -- --help
```

Kunci contoh harus tepat 32 byte UTF-8. Ini hanya kunci uji: program menerima
kunci lewat argumen command line, yang bisa tersimpan di shell history/daftar
proses. Jangan gunakan kunci atau file rahasia. File juga dibaca seluruhnya ke
memori, sehingga bukan solusi streaming untuk backup besar.

## 2. Payment API dan playground browser

Jalankan server di terminal pertama:

```sh
cargo run --manifest-path demos/microservice-backend/Cargo.toml
```

Server bind ke `127.0.0.1:3000`. Coba endpoint dari terminal kedua:

```sh
curl http://127.0.0.1:3000/health

curl -i -X POST http://127.0.0.1:3000/payments \
  -H 'Content-Type: application/json' \
  -d '{"amount_minor_units":10000,"currency":"USD"}'

curl http://127.0.0.1:3000/payments
```

Permintaan valid memberi HTTP 200; nilai `amount_minor_units` harus positif
dan `currency` harus tiga huruf ASCII kapital. Uji penolakan:

```sh
curl -i -X POST http://127.0.0.1:3000/payments \
  -H 'Content-Type: application/json' \
  -d '{"amount_minor_units":-1,"currency":"USD"}'
```

Permintaan itu diharapkan memberi HTTP 400. Buka
`http://127.0.0.1:3000/` untuk playground sederhana. Tombolnya membuat simulasi
transaksi USD 100. Tekan Ctrl+C di terminal server untuk berhenti.

Ini bukan gateway pembayaran: transaksi tidak sungguhan, tidak tersimpan
setelah proses berhenti, dan tidak ada autentikasi/database. Bila port 3000
sudah digunakan, periksa proses yang memilikinya sebelum menghentikannya; jangan
menghentikan proses yang tidak dikenal.

## 3. Dashboard WebAssembly

Pasang target WASM dan `wasm-pack` sekali:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

Build artefak browser, jalankan smoke test bila Node.js tersedia, lalu sajikan
folder melalui HTTP:

```sh
cd demos/wasm-dashboard
wasm-pack build --target web --out-dir . --out-name wasm_dashboard
node smoke_test.mjs
python3 -m http.server 8000
```

Jika Node.js hanya terpasang di Windows (seperti setup WSL laptop ini), jalankan
smoke test dengan `node.exe smoke_test.mjs`. Pada distro Linux/WSL dengan Node
Linux terpasang, gunakan `node smoke_test.mjs`.

Buka `http://127.0.0.1:8000` di browser. Halaman akan menampilkan dashboard
dengan penghitung; klik **Refresh Data** untuk menaikkan nilainya. Hentikan
server static dengan Ctrl+C.

Gunakan web server lokal, bukan membuka `index.html` sebagai `file://`, karena
browser membutuhkan HTTP untuk mengunduh modul WASM. Dashboard ini belum
menerima stream atau memvisualisasikan data analitik real-time. Output
`wasm-pack` diabaikan Git dan bisa dibuat ulang.

## 4. Nota Lokal: buat invoice dan simpan PDF

Prototipe ini menyusun draft invoice IDR di browser. Build dan jalankan server
static dari repo:

```sh
cd demos/nota-lokal
wasm-pack build --target web --out-dir pkg --out-name nota_lokal
node.exe smoke_test.mjs
python3 -m http.server 8001
```

Jika Node terpasang di Linux/WSL, gunakan `node smoke_test.mjs`; bila memakai
Node Windows dari WSL, gunakan `node.exe smoke_test.mjs`. Buka
`http://127.0.0.1:8001`, lalu:

1. Isi nama usaha, pelanggan, nomor invoice, dan tanggal.
2. Ubah deskripsi, jumlah, dan harga item. **Tambah item** menambah baris baru;
   **Hapus** menghapus baris yang dipilih.
3. Isi tarif pajak opsional hanya jika Anda sudah tahu angka yang sesuai.
   Prototipe tidak menentukan pajak yang harus dibayar.
4. Periksa preview dan tekan **Cetak / Simpan PDF**. Di dialog browser, pilih
   **Save to PDF** untuk menyimpan salinan.
5. Reload halaman untuk memastikan draft dipulihkan. Gunakan **Hapus draft
   tersimpan**, lalu **Ya, hapus draft** untuk mencoba penghapusan setelah
   konfirmasi.

Draft tersimpan otomatis di browser dan dipulihkan setelah reload pada browser
yang sama. Tekan **Hapus draft tersimpan** bila memakai perangkat bersama atau
ingin menghapus data lokal; browser juga dapat menghapusnya saat data situs
dibersihkan. Data tidak dikirim ke server, tetapi penyimpanan lokal bukan
backup/arsip terjamin. Ini bukan e-Faktur atau dokumen pajak resmi.

## 5. Sensor embedded

Pasang target contoh dan periksa kompilasinya:

```sh
rustup target add thumbv7em-none-eabihf
cargo check \
  --manifest-path demos/embedded-sensor/Cargo.toml \
  --target thumbv7em-none-eabihf
```

Perintah ini hanya memastikan kerangka `no_std` terkompilasi untuk Cortex-M.
ADC, suhu, kelembapan, dan LED masih placeholder; kode tidak dapat membaca
sensor atau dijalankan di board sungguhan. Menjalankannya di hardware perlu
board/target, driver HAL, linker script, dan debugger yang cocok. Dua warning
unused pada mock saat ini bukan bukti kegagalan hardware atau pengujian.

## 6. Menjalankan tes demo

Dari root repo, jalankan test yang tersedia:

```sh
cargo test --manifest-path demos/cli-automation/Cargo.toml
cargo test --manifest-path demos/microservice-backend/Cargo.toml
cargo test --manifest-path demos/nota-lokal/Cargo.toml
cargo test --manifest-path demos/wasm-dashboard/Cargo.toml
```

Untuk embedded, gunakan `cargo check` dengan target Cortex-M di atas. Perintah
format, Clippy, dan detail ekstensi ada di [panduan pengembangan](DEVELOPMENT.md).
