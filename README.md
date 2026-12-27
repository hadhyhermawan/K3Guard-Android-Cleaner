# K3Guard Android Cleaner

Aplikasi desktop Ubuntu untuk memeriksa paket Android dan pemakaian RAM melalui kabel USB. Versi 0.1.0 menjalankan **audit baca saja** untuk Redmi A2 (23028RN4DG), pengguna utama Android 0.

Tujuan awalnya membantu pemilik HP mengenali aplikasi bawaan yang layak ditinjau, mengukur pemakaian memori, dan menjaga aplikasi penting tetap berfungsi. Versi ini belum menonaktifkan paket, memblokir iklan, atau membaca isi SMS.

## Yang bisa diperiksa

| Halaman | Kegunaan |
| --- | --- |
| Ringkasan | Lihat status USB, Android, RAM tersedia, jumlah paket, dan proses dengan pemakaian RAM tertinggi. |
| Aplikasi | Cari nama atau ID paket. Pisahkan sistem, pengguna, nonaktif, dan paket yang dilindungi. |
| Pemantau RAM | Mulai pengukuran lima sampel dengan interval sasaran 30 detik. Lihat median, rentang, dan grafik. |
| Riwayat | Periksa hingga 100 ringkasan terbaru untuk perangkat yang terhubung. |

**Baca angka RAM dengan hati-hati.** MemAvailable menunjukkan perkiraan memori yang tersedia. PSS membagi penggunaan halaman memori bersama secara proporsional. Pemetaan proses ke aplikasi mengandalkan nama proses. Aplikasi dengan UID bersama dan proses yang tidak teramati ditampilkan dengan tanda —. Penurunan pemakaian sesaat belum membuktikan penghematan.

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

- Rust menyediakan dua perintah Tauri untuk memindai dan memeriksa sambungan. Antarmuka tidak dapat mengirim perintah shell bebas.
- ADB memeriksa pengguna, model dan koneksi USB. Pemindaian ditolak jika ada beberapa perangkat, profil tidak sesuai, atau sambungan berubah selama pembacaan.
- Aplikasi membaca identitas paket pengelola SMS utama saja. Isi pesan, nomor pengirim, dan kontak tidak diambil.
- Daftar paket dan proses dipakai di memori. PostgreSQL menyimpan waktu, model, versi Android, jumlah paket dan ringkasan RAM. Nomor seri diproses menjadi ID lokal dengan HMAC dan kunci di Secret Service. Nomor seri mentah tidak disimpan di tabel.
- Klaster lokal menggunakan soket Unix tanpa pendengar TCP. Lokasi standarnya `~/.local/share/k3guard-android-cleaner/postgres`. Pengguna aplikasi hanya dapat menambah dan membaca baris. Tampilan membatasi jumlah baris yang dibaca, tanpa menghapus riwayat lama.
- Jika kunci atau database tidak tersedia, lihat pemberitahuan pada layar. Pengukuran yang tidak tersimpan hanya tersedia selama sesi.
- Layanan riwayat dapat dihentikan setelah menutup aplikasi dengan `scripts/postgres.sh stop`. Peluncur akan menjalankannya kembali saat dibuka.

## Pengembangan

Lihat [panduan kontribusi](CONTRIBUTING.md) untuk struktur kode, cara menguji tanpa HP dan aturan privasi. Rencana berikutnya mencakup simulasi tindakan, evaluasi risiko aplikasi, dan pengujian pemulihan sebelum mempertimbangkan perubahan pada HP.

## Lisensi

Kode proyek ini tersedia dengan [Lisensi MIT](LICENSE). Lisensi masing-masing dependensi tetap berlaku.
