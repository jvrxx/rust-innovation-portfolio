# Panduan Pengguna dan Fork Nota Lokal

## Mencoba aplikasi

Ikuti [tutorial demo](DEMO_TUTORIAL.md). Aplikasi berjalan di browser dan
menyimpan satu draft lokal. Baca [batasan teknis](PROJECT_SPECIFICATION.md);
ini bukan e-Faktur atau sistem akuntansi.

## Membuat fork di GitHub

1. Gunakan tombol **Fork** di halaman repo.
2. Clone fork sendiri dan daftarkan repo asal sebagai `upstream`:

   ```sh
   git clone https://github.com/<akun-anda>/rust-innovation-portfolio.git
   cd rust-innovation-portfolio
   git remote add upstream https://github.com/jvrxx/rust-innovation-portfolio.git
   ```

3. Buat branch untuk perubahan:

   ```sh
   git switch -c feat/deskripsi-singkat
   ```

4. Ubah Nota Lokal atau dokumentasinya; jalankan format, test, dan Clippy
   seperti di [panduan pengembangan](DEVELOPMENT.md).
5. Push branch ke fork dan ajukan pull request bila ingin berkontribusi balik.

Untuk menyelaraskan fork:

```sh
git fetch upstream
git switch main
git merge upstream/main
```

## Lisensi dan publikasi

Repo belum menyatakan lisensi. Fork GitHub tidak otomatis memberi izin umum
untuk mendistribusikan ulang atau memakai konten. Minta pemilik repo memilih
dan menambahkan lisensi sebelum publikasi; jangan menambahkan lisensi atas nama
pemilik. Jangan mengklaim pendapatan, kepatuhan pajak, atau kesiapan produksi
tanpa bukti.
