# Jobdesk: IoT Environmental Sensor Firmware

## 📋 Deskripsi Proyek
Membangun firmware untuk sensor lingkungan IoT (suhu, kelembaban, kualitas udara) yang terpasang di pusat kota. Firmware harus berjalan berjam-jam tanpa restart, hemat baterai, dan aman dari gangguan eksternal.

## 🎯 Tujuan Inovasi
- Firmware yang deterministik: perilaku yang sama setiap kali dijalankan
- Penggunaan memori yang minimal dan terkontrol
- Aman dari overflow atau penggunaan memori yang tidak valid pada perangkat dengan sumber daya terbatas

## 🛠️ Teknologi yang Digunakan
- **Rust** (no_std) — tanpa standard library besar, cocok untuk embedded
- **embedded-hal** — abstraksi hardware untuk mikrocontroller
- **rtic** (Real-Time Interrupt-driven Concurrency) — manajemen tugas real-time
- **ARM Cortex-M** — target arsitektur mikrocontroller

## 🚀 Inovasi Khusus Rust
| Aspek | Implementasi Rust |
|-------|-------------------|
| no_std | Rust bisa berjalan tanpa sistem operasi, cocok untuk mikrokontroler kecil |
| Memory Safety | Sensor embedded rentan terhadap overflow; Rust mencegahnya saat kompilasi |
| Deterministik | Tidak ada garbage collector, sehingga waktu respons sensor konsisten |
| Interrupt Aman | RTIC + Rust memastikan penanganan interupsi hardware tanpa race condition |

## 📊 Hasil yang Dicapai
- Firmware berjalan stabil selama 30 hari tanpa reboot
- Penggunaan RAM < 32KB pada perangkat target
- Deteksi kesalahan kalibrasi sensor secara otomatis dan aman

## 👤 Tanggung Jawab Saya
- Penulisan firmware berbasis Rust no_std
- Integrasi driver sensor I2C/SPI
- Manajemen daya (sleep mode dan wake-up)
- Pengujian di hardware riil dan simulator

---
*Jobdesk ini adalah contoh inovasi embedded systems dengan Rust.*