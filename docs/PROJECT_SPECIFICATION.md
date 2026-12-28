# Spesifikasi Proyek dan Batasan

## Gambaran umum

Repo berisi lima demo/prototipe independen. Tiap direktori `demos/*` memiliki
`Cargo.toml` sendiri; tidak ada `Cargo.toml` di root. Build dan test harus
dijalankan dengan manifest demo yang sesuai.

| Komponen | Stack | Status saat ini |
|---|---|---|
| Enkripsi CLI | Rust 2021, Clap, ChaCha20-Poly1305, `rand`, `zeroize` | Enkripsi/dekripsi satu file di memori |
| Payment API | Rust 2021, Axum 0.7, Tokio, Serde, Tower HTTP | REST API demo di loopback dengan data proses |
| Dashboard browser | Rust 2021, Yew 0.21, wasm-bindgen, web-sys | Render UI dan tombol penghitung; tidak mengambil data |
| Nota Lokal | Rust 2021, Yew 0.21, wasm-bindgen, web-sys | Draft invoice satu halaman yang dihitung di browser dan dicetak ke PDF |
| Sensor firmware | Rust 2021, `no_std`, Cortex-M runtime, `panic-halt` | Mock sensor/LED, belum firmware perangkat |

Angka performa, uptime, stabilitas, dan hasil produksi di dokumen jobdesk adalah
target/contoh naratif; repo tidak menyertakan hasil benchmark atau bukti
pengujian yang membuktikannya.

## 1. Enkripsi dan backup CLI

- Perintah: `enkripsi` dan `dekripsi`; opsi masing-masing `--input`, `--output`,
  dan `--key`.
- Cipher: ChaCha20-Poly1305; berkas keluaran memuat nonce 12 byte di awal,
  diikuti ciphertext dan tag autentikasi.
- Kunci harus tepat 32 byte UTF-8. Kunci yang salah panjang ditolak sebagai
  error, bukan menyebabkan panic. Kunci salah atau data termodifikasi gagal
  didekripsi.
- Input dan hasil dibaca/ditulis sebagai satu buffer penuh (`fs::read` /
  `fs::write`). Penggunaan memori tumbuh bersama ukuran file; klaim streaming
  atau dukungan aman untuk file arbitrer besar tidak berlaku.
- Kunci dikirim sebagai argumen CLI; shell history atau daftar proses dapat
  mengeksposnya. Jangan gunakan kunci/berkas penting atau lingkungan produksi.
- Belum ada KDF untuk passphrase, manajemen kunci, format versi, penghapusan
  aman, atomic output, overwrite protection, atau format backup direktori.

Contoh (gunakan kunci uji tepat 32 byte; jangan gunakan contoh ini untuk rahasia):

```sh
cargo run --manifest-path demos/cli-automation/Cargo.toml -- enkripsi \
  --input ./sample.txt --output ./sample.enc --key 0123456789abcdef0123456789abcdef
cargo run --manifest-path demos/cli-automation/Cargo.toml -- dekripsi \
  --input ./sample.enc --output ./sample.out --key 0123456789abcdef0123456789abcdef
```

## 2. Payment microservice demo

- `GET /health`: status proses.
- `POST /payments`: menerima JSON `{"amount_minor_units":10000,"currency":"USD"}`.
- `GET /payments`: mengembalikan transaksi yang dibuat selama proses hidup.
- Nilai transaksi harus positif dalam satuan minor integer. Currency harus
  tepat tiga huruf ASCII kapital; ini hanya pemeriksaan format, bukan validasi
  ISO 4217 atau konversi kurs.
- Server bind ke `127.0.0.1:3000`; data tersimpan di memori dan hilang saat
  proses berhenti. Status `completed` hanya simulasi.
- Tidak ada autentikasi, idempotency, gateway/acquirer, ledger, database,
  rate-limit, atau perlindungan operasional. Jangan sambungkan ke uang atau
  data pengguna sungguhan.

Contoh permintaan:

```sh
curl -X POST http://127.0.0.1:3000/payments \
  -H "Content-Type: application/json" \
  -d '{"amount_minor_units":10000,"currency":"USD"}'
curl http://127.0.0.1:3000/payments
```

## 3. Dashboard WebAssembly

- Frontend memakai Yew client-side rendering. `index.html` menginisialisasi
  modul WASM, lalu memanggil `run_app()` untuk memasang komponen pada elemen
  `#app`.
- Tombol demo menaikkan penghitung lokal. Belum ada feed, WebSocket, server
  analitik, chart, atau pengukuran kinerja.
- Build web memerlukan target `wasm32-unknown-unknown` dan `wasm-pack`.
- `smoke_test.mjs` memeriksa inisialisasi glue/binary dengan Node.js setelah
  artefak WASM dibangun.

## 4. Nota Lokal

- Prototipe pembuat invoice berbahasa Indonesia untuk freelancer/penyedia jasa:
  nama usaha/pelanggan, nomor dan tanggal invoice, beberapa item, kuantitas,
  harga satuan IDR, tarif opsional, serta catatan.
- Menghitung subtotal, pajak berdasarkan angka yang dimasukkan pengguna, dan
  total dengan bilangan integer; nilai IDR ditampilkan dengan pemisah ribuan.
- Preview dapat dicetak atau disimpan ke PDF memakai dialog print browser.
- UI Rust/Yew berjalan sebagai WASM client-side. Tidak ada akun, API, database,
  analytics, atau request jaringan yang mengirim isi invoice. Satu draft
  disimpan otomatis di `localStorage` browser, dipulihkan saat dibuka lagi, dan
  dapat dihapus dari UI; ini bukan arsip/backup yang terjamin.
- Draft lokal tetap berada di perangkat/browser tersebut dan dapat hilang jika
  data situs dihapus. Hindari perangkat bersama atau hapus draft setelah
  digunakan; fitur ini tidak menyinkronkan data ke perangkat lain.
- Tarif pajak adalah input manual, bukan saran pajak. Produk ini bukan
  e-Faktur, bukan dokumen pajak resmi, tidak menentukan kepatuhan pajak, dan
  belum memiliki arsip banyak invoice, penomoran otomatis, pembayaran, atau
  pengingat.
- Validasi masalah/willingness-to-pay belum dilakukan. Lihat
  [hipotesis produk](PRODUCT_HYPOTHESIS.md); jangan menganggap prototipe ini
  telah membuktikan permintaan pasar atau potensi pendapatan.

## 5. Embedded sensor

- Target contoh: `thumbv7em-none-eabihf` (ARM Cortex-M dengan FPU).
- ADC selalu mengembalikan `0`; suhu, kelembapan, dan CO2 merupakan konstanta.
- LED tidak mengontrol pin; loop tidak memiliki timer, sleep, atau WFI.
- Kode hanya kerangka untuk diskusi. Integrasi hardware memerlukan board,
  target yang cocok, HAL/driver, konfigurasi linker, dan uji perangkat.

## Di luar cakupan

Tidak ada jaminan keamanan/produksi, benchmark reproduktif, CI, deployment,
skema migrasi, atau lisensi yang dinyatakan di repo. Nilai-nilai tersebut perlu
ditentukan dan diverifikasi sebelum mengklaim kesiapan produksi.
