# Hipotesis Peluang Produk: Nota Lokal

## Ringkasan

**Nota Lokal** adalah prototipe pembuat invoice IDR satu halaman untuk
freelancer dan penyedia jasa kecil. Pengguna mengisi pihak, item, jumlah, harga,
dan catatan; nilai dihitung di browser lalu dicetak/disimpan ke PDF. Tidak perlu
akun atau server; satu draft otomatis tersimpan di browser dan dapat dihapus.
Belum ada arsip banyak invoice atau sinkronisasi.

Ini adalah **hipotesis untuk diuji**, bukan klaim bahwa peluang pasar atau
pendapatan sudah terbukti.

## Sinyal tren yang relevan

- Rust merilis versi stable secara rutin. Rust 1.101 (24 Desember 2026)
  memperkenalkan konfigurasi default build/install profile di Cargo. Ini
  menunjukkan ekosistem toolchain terus berkembang, tetapi bukan bukti bahwa
  pengguna bisnis ingin produk invoice berbasis Rust.
- Dokumentasi resmi Rust memposisikan WebAssembly sebagai pelengkap JavaScript
  untuk komputasi tertentu, bukan pengganti semua frontend. Yew mendukung
  client-side rendering pada target `wasm32-unknown-unknown`; ini membuat demo
  browser berbasis Rust layak secara teknis.
- MCP juga berkembang sebagai jalur integrasi aplikasi dengan assistant:
  halaman repositori SDK Rust resmi menunjukkan aktivitas komunitas yang berarti
  (sekitar 4,3 ribu stars saat diperiksa). Stars adalah sinyal perhatian
  developer, **bukan** ukuran permintaan pembayar.

## Masalah dan persaingan

Hipotesis masalah: freelancer yang hanya perlu sesekali mengirim invoice ingin
hasil yang tampak profesional tanpa harus mendaftar ke platform pembukuan.
Keunggulan yang perlu diuji adalah waktu mulai yang singkat, data lokal, dan
template Bahasa Indonesia yang dapat dicetak.

Pasarnya sudah memiliki pemain kuat. Halaman Paper.id mempromosikan invoicing
digital, payment links, dan fitur transaksi; halaman Mekari Jurnal
mempromosikan invoicing, reminder pembayaran, akuntansi, inventaris, dan pajak.
Angka pelanggan yang mereka tampilkan adalah klaim pemasaran masing-masing,
bukan riset independen. Nota Lokal tidak seharusnya bersaing sebagai sistem
akuntansi lengkap; pembeda yang mungkin adalah **tanpa akun, satu tugas,
langsung cetak**.

## Model pendapatan yang layak diuji

1. **Gratis:** buat satu invoice, draft lokal tersimpan otomatis, dan cetak PDF
   tanpa registrasi.
2. **Pembelian satu kali:** template/branding profesional, logo, dan layout
   tambahan. Ini lebih cocok diuji daripada langsung memungut langganan untuk
   tugas yang mungkin jarang dilakukan.
3. **Langganan hanya jika ada kebutuhan berulang:** profil usaha tersimpan,
   daftar pelanggan/item, arsip invoice, pencarian, dan pengingat pembayaran.
   Fitur cloud memerlukan kebijakan privasi, keamanan, backup, serta biaya
   operasional yang belum dibangun.
4. **Eksperimen masa depan:** MCP dapat membantu membuat *draft* dari instruksi
   assistant, tetapi preview dan konfirmasi pengguna tetap perlu sebelum
   mencetak/mengirim invoice. Belum menjadi bagian MVP.

Belum ada harga yang ditetapkan. Uji willingness-to-pay dengan calon pengguna
sebelum menentukan harga atau mengembangkan tier berbayar.

## Rencana validasi sebelum investasi fitur

1. Wawancarai 10 freelancer/penyedia jasa Indonesia. Tanyakan bagaimana mereka
   membuat invoice terakhir, seberapa sering, berapa lama, kesalahan apa yang
   terjadi, serta alat apa yang sudah dipakai.
2. Amati 5 orang menyelesaikan tugas invoice nyata dengan prototipe ini.
   Ukur waktu, bagian yang membingungkan, kebutuhan logo/template, dan apakah
   mereka berhasil menyimpan PDF.
3. Tampilkan landing page sederhana yang menyatakan fitur dan batasannya.
   Ukur klik CTA/waitlist dari audiens yang sesuai; jangan menghitung kunjungan
   GitHub sebagai bukti pembeli.
4. Tawarkan pembelian template/mockup berbayar hanya setelah ada wawancara dan
   pengguna memahami bahwa produk belum mengarsipkan banyak invoice atau
   menjamin kepatuhan pajak.
5. Uji apakah autosave satu draft membantu atau justru membuat kekhawatiran
   privasi di perangkat bersama. Arsip banyak invoice/sync server tetap
   memerlukan bukti kebutuhan dan rencana perlindungan data.

## Skrip uji pengguna (15 menit)

- Rekrut freelancer/penyedia jasa yang pernah mengirim invoice baru-baru ini.
  Minta mereka memakai data contoh; jangan meminta invoice asli atau identitas
  klien.
- Sebelum demo, tanyakan: “Ceritakan terakhir kali kamu membuat dan mengirim
  invoice.” Gali frekuensi, alat yang dipakai, waktu, biaya, dan bagian yang
  benar-benar merepotkan. Tanyakan perilaku masa lalu, bukan hanya “mau pakai
  produk ini?”
- Berikan tugas dengan data fiktif dan amati tanpa memberi petunjuk: isi detail,
  ubah item, simpan PDF, reload halaman, lalu temukan draft kembali. Catat waktu,
  kesalahan, dan kapan peserta meminta bantuan.
- Setelah tugas, tanyakan apakah penyimpanan di browser terasa aman untuk
  perangkat mereka, apa yang masih hilang dibanding alur saat ini, serta apa
  yang pernah mereka bayar untuk menyelesaikan masalah tersebut.
- Catat kode peserta, frekuensi invoice, alat/biaya saat ini, waktu tugas,
  hambatan, dan bukti tindakan berbayar yang nyata. Jangan catat nama, email,
  detail klien, atau isi invoice.

## Undangan pilot (kirim manual)

> Halo, aku sedang menguji prototipe sederhana untuk membuat invoice freelancer.
> Aku mencari beberapa orang yang pernah membuat invoice baru-baru ini untuk
> mencoba demo sekitar 15 menit. Tidak perlu membawa invoice asli atau data
> klien; tidak ada biaya dan aku ingin belajar dari alur yang sekarang kamu
> pakai, bukan menjual layanan. Bersedia ikut?

Kirim hanya ke orang/komunitas yang memang relevan dan sesuai aturan kanalnya.
Jangan menjanjikan insentif, kepatuhan pajak, atau penghasilan yang belum ada.

## Risiko dan batasan MVP

- Prototype hanya menyimpan satu draft di localStorage browser; data dapat
  hilang saat data situs dibersihkan dan tidak tersedia di perangkat lain.
  Prototype belum mengarsipkan invoice berulang, mengirim email, menerima
  pembayaran, atau memeriksa nomor invoice duplikat.
- Pajak hanya angka masukan pengguna; tidak ada saran/kalkulasi kewajiban pajak
  atau dukungan e-Faktur.
- Print-to-PDF bergantung pada browser dan dapat memerlukan penyesuaian kertas
  atau margin.
- Tanpa riset pengguna dan eksperimen pembayaran, potensi pendapatan tidak
  diketahui. Jangan mengklaim revenue, product-market fit, atau compliance.

## Sumber diperiksa (29 Desember 2026)

- [Rust 1.101 release](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/) -
  release tooling resmi.
- [Rust and WebAssembly](https://rust-lang.org/what/wasm/) - overview resmi;
  sebagian isinya materi pengenalan/pemasaran, bukan benchmark independen.
- [Yew API documentation](https://docs.rs/yew/latest/yew/) - dukungan CSR dan
  target WASM.
- [Official MCP Rust SDK](https://github.com/modelcontextprotocol/rust-sdk) -
  repositori SDK; jumlah stars/forks berubah dan bukan bukti kemauan membayar.
- [Paper.id](https://www.paper.id/) dan [Mekari Jurnal](https://www.jurnal.id/id/)
  - halaman produk kompetitor; klaim pelanggan berasal dari masing-masing
  penyedia.
