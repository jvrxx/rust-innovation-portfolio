# Spesifikasi Nota Lokal

## Tujuan dan arsitektur

Nota Lokal adalah prototipe satu halaman untuk membuat draft invoice IDR.
Frontend Rust 2021/Yew dikompilasi ke WebAssembly; `index.html` memuat modul
client-side. Tidak ada server aplikasi, akun, database, analytics, atau
pengiriman isi invoice melalui jaringan.

## Fitur saat ini

- Field usaha/pelanggan, nomor/tanggal invoice, item, jumlah, harga IDR, tarif
  pajak manual, dan catatan.
- Perhitungan integer untuk subtotal, pajak, dan total; format IDR memakai
  pemisah ribuan.
- Preview di browser dan cetak/simpan PDF lewat dialog print.
- Satu draft autosave di `localStorage`, dipulihkan pada browser/origin yang
  sama. Pengguna dapat menghapus draft dengan konfirmasi.

## Batasan dan risiko

- Penyimpanan lokal bukan backup; data dapat hilang saat data situs dibersihkan
  dan tidak tersinkron ke perangkat lain. Hindari perangkat bersama.
- Input pajak manual bukan saran pajak. Aplikasi bukan e-Faktur, dokumen pajak
  resmi, atau software akuntansi.
- Belum ada arsip banyak invoice, penomoran otomatis, pembayaran, email,
  pengingat, login, atau backup.
- Validasi angka yang tidak valid dan validasi sebelum cetak belum memadai;
  reproduksi ada di issue [#4](https://github.com/jvrxx/rust-innovation-portfolio/issues/4)
  dan [#5](https://github.com/jvrxx/rust-innovation-portfolio/issues/5).
- Belum ada riset pengguna atau bukti willingness-to-pay. Baca
  [hipotesis produk](PRODUCT_HYPOTHESIS.md); jangan mengklaim pendapatan,
  product-market fit, atau compliance.
- Repo belum menyatakan lisensi, deployment, atau jaminan kesiapan produksi.

## Build dan verifikasi

Repo memuat satu manifest Cargo:

```sh
cargo fmt --manifest-path demos/nota-lokal/Cargo.toml -- --check
cargo test --manifest-path demos/nota-lokal/Cargo.toml
cargo clippy --manifest-path demos/nota-lokal/Cargo.toml --all-targets -- -D warnings
```

Untuk build browser, lihat [panduan pengembangan](DEVELOPMENT.md).
