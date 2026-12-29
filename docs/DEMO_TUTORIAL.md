# Tutorial Demo Nota Lokal

Tutorial ini memakai Bash di Ubuntu/WSL dari root repo. Nota Lokal menyusun
invoice contoh dalam browser; bukan e-Faktur atau sistem akuntansi.

## Persiapan dan build

```sh
rustc --version
cargo --version
rustup target add wasm32-unknown-unknown
```

Pasang `wasm-pack` jika belum tersedia. Buka terminal di root repo, lalu:

```sh
cd demos/nota-lokal
wasm-pack build --target web --out-dir pkg --out-name nota_lokal
node.exe smoke_test.mjs
python3 -m http.server 8001
```

Jika Node berjalan di Linux/WSL, gunakan `node smoke_test.mjs`. Buka
`http://127.0.0.1:8001`; gunakan HTTP lokal, bukan membuka `index.html` sebagai
`file://`.

## Buat dan uji draft

1. Masukkan nama usaha, pelanggan, nomor invoice, dan tanggal.
2. Edit deskripsi, jumlah, dan harga; **Tambah item** membuat baris baru.
3. Pajak opsional dihitung dari angka yang dimasukkan pengguna; aplikasi tidak
   menentukan tarif yang berlaku.
4. Periksa preview, lalu pilih **Cetak / Simpan PDF** dan **Save to PDF** pada
   dialog browser.
5. Reload halaman: draft harus pulih. **Hapus draft tersimpan** meminta
   konfirmasi sebelum menghapus data lokal.

Draft disimpan otomatis di `localStorage` browser yang sama dan tidak dikirim
ke server. Data bisa hilang saat data situs dibersihkan; hindari perangkat
bersama atau hapus draft sesudah digunakan. Build/test lengkap ada di
[panduan pengembangan](DEVELOPMENT.md).
