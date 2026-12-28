# Jobdesk: CLI Tool Enkripsi & Backup File

## 📋 Deskripsi Proyek
Membuat aplikasi baris perintah (CLI) untuk mengenkripsi dan mencadangkan file penting secara otomatis. Cocok untuk individu atau tim kecil yang butuh solusi backup ringan dan aman.

## 🎯 Tujuan Inovasi
- Enkripsi file yang cepat dan aman sebelum disimpan ke cloud atau drive eksternal
- Aplikasi tunggal (single binary) yang bisa dijalankan di Windows, macOS, dan Linux tanpa instalasi tambahan
- Aman dari kesalahan memori saat menangani file berukuran besar

## 🛠️ Teknologi yang Digunakan
- **Rust** + **clap** (pembuat antarmuka baris perintah)
- **chacha20poly1305** atau **AES-GCM** untuk enkripsi simetris
- **walkdir** untuk rekursi direktori
- **progressbar** untuk indikator proses backup

## 🚀 Inovasi Khusus Rust
| Aspek | Implementasi Rust |
|-------|-------------------|
| Single Binary | Hasil kompilasi Rust adalah satu file executable, tidak butuh runtime terpisah |
| Zero-Cost Abstractions | Proses enkripsi file besar cepat tanpa overhead berlebih |
| Memory Safety | Membuka dan menutup file dengan aman, tidak ada risiko file handle bocor |
| Error Handling | `Result` dan `Option` memaksa penanganan kesalahan (file tidak ada, izin ditolak, dll.) |

## 📊 Hasil yang Dicakai
- Enkripsi 1 GB file dalam waktu < 30 detik pada laptop menengah
- Berjalan di tiga sistem operasi utama dengan satu file executable
- Nol error "file tidak ditutup" atau memory leak selama pengujian

## 👤 Tanggung Jawab Saya
- Desain antarmuka CLI yang user-friendly
- Implementasi logika enkripsi dan dekripsi
- Pengujian lintas platform (Windows, macOS, Linux)
- Dokumentasi penggunaan untuk pengguna akhir

---
*Jobdesk ini menunjukkan Rust untuk aplikasi sistem dan utilitas baris perintah.*