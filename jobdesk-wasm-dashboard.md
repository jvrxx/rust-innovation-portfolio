# Jobdesk: Real-time Analytics Dashboard (WebAssembly)

## 📋 Deskripsi Proyek
Membangun dashboard analitik real-time yang berjalan sepenuhnya di browser klien menggunakan Rust dikompilasi ke **WebAssembly (WASM)**. Dashboard menampilkan visualisasi data langsung dari server melalui WebSocket tanpa memuat ulang halaman.

## 🎯 Tujuan Inovasi
- Mengurangi ketergantungan pada JavaScript berat untuk rendering data besar
- Mencapai performa render yang mendekati aplikasi native desktop
- Memastikan aman dari crash terkait memori saat memproses ribuan baris data di sisi klien

## 🛠️ Teknologi yang Digunakan
- **Rust** + **Yew** (framework frontend ala React tapi dalam Rust)
- **WebAssembly** untuk kompilasi Rust ke browser
- **wasm-bindgen** untuk jembatan Rust ↔ JavaScript
- **WebSocket** untuk komunikasi real-time
- **Tailwind CSS** untuk styling

## 🚀 Inovasi Khusus Rust
| Aspek | Implementasi Rust |
|-------|-------------------|
| Memory Safety | Data besar diproses di sisi klien tanpa takut memory leak karena sistem ownership Rust |
| Performa | WASM memberikan kecepatan eksekusi lebih cepat dibanding JavaScript murni untuk perhitungan analitik |
| Type Safety | Kesalahan tipe data ditangkap saat kompilasi, bukan saat pengguna membuka dashboard |
| Ukuran Binary | Rust menghasilkan modul WASM yang relatif kecil dan dapat dioptimasi |

## 📊 Hasil yang Dicapai
- Render 10.000 titik data dalam waktu < 100ms di browser
- Nol crash terkait memori selama pengujian beban tinggi
- Pengalaman pengguna lebih mulus dibanding versi JavaScript sebelumnya

## 👤 Tanggung Jawab Saya
- Desain arsitektur frontend berbasis Rust/WASM
- Integrasi WebSocket untuk stream data real-time
- Optimasi ukuran WASM agar cepat dimuat di jaringan moyennya
- Pengujian performa dan debugging memory

---
*Jobdesk ini adalah contoh inovasi frontend modern dengan Rust.*