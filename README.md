# K3Guard Android Cleaner

Aplikasi desktop Ubuntu untuk memeriksa paket Android dan pemakaian RAM melalui kabel USB. Versi 0.2.0 menjalankan **audit dan simulasi baca saja** untuk Redmi A2 (23028RN4DG), pengguna utama Android 0.

Tujuan awalnya membantu pemilik HP mengenali aplikasi bawaan yang layak ditinjau, mengukur pemakaian memori, dan menjaga aplikasi penting tetap berfungsi. Versi ini tidak mengubah paket, izin, DNS, kanal notifikasi, atau pesan di HP.

## Yang bisa diperiksa

| Halaman | Kegunaan |
| --- | --- |
| Ringkasan | Lihat status USB, Android, RAM tersedia, jumlah paket, dan proses dengan pemakaian RAM tertinggi. |
| Aplikasi | Cari nama atau ID paket. Pisahkan sistem, pengguna, nonaktif, dan paket yang dilindungi. |
| Simulasi | Lihat risiko, keadaan awal, dampak dan rencana pemulihan satu paket. Coba contoh sintetis jika tidak ada paket yang memenuhi syarat. |
| Iklan & SMS | Telusuri asal promosi, catat kejadian, periksa panduan spam dan coba delapan SMS buatan. |
| Pemantau RAM | Mulai pengukuran lima sampel dengan interval sasaran 30 detik. Lihat median, rentang, dan grafik. |
| Riwayat | Periksa hingga 100 ringkasan terbaru untuk perangkat yang terhubung. |

**Baca angka RAM dengan hati-hati.** MemAvailable menunjukkan perkiraan memori yang tersedia. PSS membagi penggunaan halaman memori bersama secara proporsional. Pemetaan proses ke aplikasi mengandalkan nama proses. Aplikasi dengan UID bersama dan proses yang tidak teramati ditampilkan dengan tanda —. Penurunan pemakaian sesaat belum membuktikan penghematan.

## Phase 2 · Tinjau sebelum bertindak

### Aplikasi dan notifikasi

Di **Aplikasi**, buka detail paket lalu pilih penanda pribadi. **Wajib berfungsi** menghalangi simulasi, termasuk untuk paket katalog. **Diduga rekomendasi** memudahkan peninjauan dan tidak membuka perlindungan. Android dapat menggolongkan aplikasi yang ditawarkan saat penyiapan awal sebagai aplikasi pengguna. Asal pemasangan saja belum cukup untuk mengetahui pilihan pemilik.

Aplikasi pengguna dan komponen penting dilindungi secara default. Versi katalog ini hanya meninjau profil Redmi A2 pada Android 13, API 33. Simulasi memerlukan keadaan paket yang bisa diverifikasi, persetujuan bahwa fiturnya tidak digunakan, dan konfirmasi sekali pakai. Paket yang tidak dikenal, berperan penting, nonaktif, berbagi UID, terkunci, atau belum jelas ketergantungannya ditahan. Jumlah yang dapat disimulasikan bisa nol.

**Iklan & SMS → Sumber iklan** memisahkan status izin notifikasi dari bukti asal iklan. Tekan lama notifikasi di HP untuk memeriksa aplikasi dan kanalnya. Catat hanya kejadian yang teramati. Penanda sumber terkonfirmasi harus dipilih sendiri. Daftar izin menampilkan paket katalog, bukan isi notifikasi. Aplikasi tidak menonaktifkan seluruh notifikasi.

### Perlindungan SMS

**Uji 8 contoh** bekerja dengan teks sintetis. **Tinjau izin** menampilkan perangkat dan rentang 1, 7 atau 30 hari. Pilihan awal adalah Batal. Hanya **Izinkan sekali** yang memulai analisis SMS masuk melalui ADB. Permintaan berlaku selama 90 detik dan tidak dapat digunakan ulang. Tidak ada pemindaian SMS berkala. Jika Android menolak akses, gunakan panduan manual tanpa mengubah izin. Batas per analisis adalah 200 pesan dan 90 detik.

Aturan memprioritaskan dugaan OTP, pengingat tagihan, pesan kerja dan peringatan. Indikasi kuat memerlukan istilah spesifik dan petunjuk kedua. Kategori bisa keliru dan tidak mengukur akurasi. Aplikasi tidak membuka tautan, membalas, memblokir atau melaporkan pesan. Panduan resmi tersedia untuk [perlindungan spam](https://support.google.com/messages/answer/9327903?hl=id), [pelaporan dan koreksi](https://support.google.com/messages/answer/9061432?hl=id) serta [pesan bisnis RCS](https://support.google.com/messages/answer/7513219?hl=id).

### Laporan RAM

Di **Pemantau RAM**, jalankan dua sesi lima sampel dengan kondisi serupa, lalu pilih satu paket dan tekan **Lihat laporan**. Satu pemindaian saja dapat dilihat sebelum ada sesi. Paket dengan versi berubah atau UID bersama tidak diberi PSS nol. Selisih memerlukan lima pengukuran sah di kedua sisi. RAM tersedia dihitung B − A dan penurunan PSS dihitung A − B. Angka negatif dipertahankan.

**Ekspor MD + CSV** menyimpan waktu pengukuran UTC, jumlah sampel, median, rentang dan selisih dalam KiB di `~/.local/share/k3guard-android-cleaner/laporan`. Tidak ada nama paket, serial, ID perangkat atau hasil SMS. Data rinci kedua sesi hanya tersedia dalam memori selama sambungan yang sama.

## Mulai dari kode sumber

Gunakan sesi desktop Ubuntu dengan systemd pengguna, Secret Service yang terbuka, Git, Node.js 24, pnpm 11.25.0, Rust stabil mulai 1.93 beserta Cargo, dan dependensi Linux untuk Tauri 2. Gunakan direktori proyek tanpa spasi dan jalankan skrip sebagai pengguna biasa.

Contoh dependensi untuk Ubuntu 24.04 atau yang lebih baru

```sh
sudo apt update
sudo apt install build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev libpq-dev \
  postgresql postgresql-client python3-gi gir1.2-secret-1 gnome-keyring \
  adb xdg-user-dirs libglib2.0-bin
```

Jika adb bawaan tidak melaporkan atribut `usb:` dan `transport_id:`, gunakan [Android SDK Platform-Tools](https://developer.android.com/tools/releases/platform-tools) di `$ANDROID_HOME/platform-tools`. Periksa versi dengan `node -v`, `pnpm -v`, `rustc --version`, dan `pg_config --version`.

```sh
git clone https://github.com/hadhyhermawan/K3Guard-Android-Cleaner.git
cd K3Guard-Android-Cleaner
scripts/build.sh
scripts/install.sh --desktop
scripts/start.sh
```

Perintah build menjalankan tes sintetis tanpa HP dan menghasilkan biner pengembangan lokal. Instalasi mendaftarkan peluncur desktop, memasang unit PostgreSQL untuk pengguna saat ini, dan menyiapkan klaster tersendiri. Lokasi proyek tetap dipakai oleh peluncur. Jalankan ulang instalasi jika lokasinya berubah.

1. Aktifkan Debugging USB pada perangkat milik Anda. Hubungkan hanya satu HP dengan kabel data dan setujui komputer yang Anda kenal.
2. Jalankan K3Guard Android Cleaner. Pemindaian pertama berjalan otomatis. Jika HP baru disambungkan, pilih **Coba lagi**.
3. Buka **Pemantau RAM** lalu pilih **Ukur 5 sampel**. Untuk perbandingan yang lebih adil, pertahankan kondisi HP selama pengukuran.
4. Matikan Debugging USB saat selesai jika tidak diperlukan lagi.

## Data dan batas akses

- Rust membatasi operasi Tauri pada fungsi yang telah ditentukan. Antarmuka tidak dapat mengirim perintah shell bebas.
- ADB memeriksa pengguna, model dan koneksi USB. Pemindaian ditolak jika ada beberapa perangkat, profil tidak sesuai, atau sambungan berubah selama pembacaan.
- Pemindaian standar hanya mengenali aplikasi pengelola SMS. Analisis opsional memproses ID sementara dan isi SMS masuk di memori setelah persetujuan. Nomor pengirim dan kontak tidak diminta. Hanya hitungan dikirim ke tampilan. Menutup hasil atau berpindah halaman menghapus ringkasan dari tampilan.
- Daftar paket dan proses dipakai di memori. PostgreSQL menyimpan waktu, model, versi Android, jumlah paket dan ringkasan RAM. Nomor seri diproses menjadi ID lokal dengan HMAC dan kunci di Secret Service. Nomor seri mentah tidak disimpan di tabel.
- Klaster lokal menggunakan soket Unix tanpa pendengar TCP. Lokasi standarnya `~/.local/share/k3guard-android-cleaner/postgres`. Riwayat pemindaian hanya dapat dibaca dan ditambah oleh akun aplikasi. Penanda pribadi menyimpan ID paket yang dipilih dan dapat diperbarui atau dihapus. Catatan gangguan menyimpan tanggal, lokasi tampilan dan konfirmasi, tanpa teks notifikasi. Tampilan membatasi jumlah baris yang dibaca, tanpa menghapus riwayat lama.
- Jika kunci atau database tidak tersedia, lihat pemberitahuan pada layar. Pengukuran yang tidak tersimpan hanya tersedia selama sesi.
- Layanan riwayat dapat dihentikan setelah menutup aplikasi dengan `scripts/postgres.sh stop`. Peluncur akan menjalankannya kembali saat dibuka.

## Pengembangan

Lihat [panduan kontribusi](CONTRIBUTING.md) untuk struktur kode, cara menguji tanpa HP dan aturan privasi. Phase 3 direncanakan untuk memvalidasi pemulihan dengan paket uji nonkritis yang telah disetujui secara terpisah.

## Lisensi

Kode proyek ini tersedia dengan [Lisensi MIT](LICENSE). Lisensi masing-masing dependensi tetap berlaku.
