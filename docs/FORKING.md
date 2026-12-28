# Panduan Pengguna dan Fork

## Untuk pengguna demo

1. Clone repo atau unduh fork yang ingin dicoba.
2. Pastikan Rust stable tersedia (`rustc --version`, `cargo --version`).
3. Baca [spesifikasi dan batasan](PROJECT_SPECIFICATION.md) sebelum menjalankan
   demo. Kode enkripsi dan payment hanya untuk eksperimen lokal.
4. Jalankan command demo yang tercantum di README atau panduan pengembangan.
5. Untuk API, gunakan hanya `127.0.0.1:3000`; data akan hilang saat server
   berhenti. Untuk CLI, gunakan file uji dan kunci uji sementara.

## Membuat fork di GitHub

1. Gunakan tombol **Fork** pada halaman repo dan pilih akun/organisasi tujuan.
2. Clone fork milik sendiri, bukan repo asal:

   ```sh
   git clone https://github.com/<akun-anda>/rust-innovation-portfolio.git
   cd rust-innovation-portfolio
   git remote add upstream https://github.com/jvrxx/rust-innovation-portfolio.git
   git remote -v
   ```

3. Buat branch untuk satu perubahan:

   ```sh
   git switch -c feat/deskripsi-singkat
   ```

4. Ubah demo/dokumen, jalankan format dan tes yang relevan, lalu commit di fork.
5. Push branch ke fork dan ajukan pull request jika ingin berkontribusi balik.
   Jelaskan perubahan, batasan, perintah verifikasi, dan apakah ada dampak
   format API/berkas.

Untuk menyelaraskan fork dengan repo asal:

```sh
git fetch upstream
git switch main
git merge upstream/main
```

## Catatan lisensi dan atribusi

Repo ini belum menyatakan lisensi. Fork GitHub membuat salinan repo untuk
pengembangan, tetapi tidak dengan sendirinya memberi izin umum untuk
mendistribusikan ulang, memodifikasi, atau memakai konten di luar hak yang
berlaku. Sebelum publikasi/penggunaan ulang, minta pemilik repo memilih dan
menambahkan lisensi yang sesuai; jangan menambahkan lisensi atas nama pemilik.

## Checklist sebelum publikasi fork

- Pastikan lisensi dan atribusi komponen/dependency jelas.
- Ganti placeholder, nama, URL, dan deskripsi contoh dengan konteks fork.
- Jangan menyatakan hasil performa/produksi sebelum mengukurnya dengan metode
  yang dapat diulang.
- Jangan deploy payment mock atau CLI demo untuk menangani transaksi/berkas
  rahasia; lihat batasan teknis dalam spesifikasi.
- Tambahkan CI dan tes lintas platform bila fork akan dipelihara bersama tim.
