# Berkontribusi

Buka issue untuk menjelaskan masalah, buat branch dari main, lalu ajukan pull request berisi perubahan yang terfokus beserta hasil pengujiannya. Kirim contoh sintetis yang dapat direproduksi. Jangan mengunggah dump ADB, serial USB, cadangan database, SMS, tangkapan layar pribadi, atau daftar aplikasi dari HP asli.

## Peta kode

| Lokasi | Tanggung jawab |
| --- | --- |
| `src/App.svelte` | Navigasi, status USB, filter, dan siklus pengambilan sampel |
| `src/data.ts` dan `src/Chart.svelte` | Label paket, statistik dan grafik |
| `src-tauri/src/phone.rs` | Validasi profil, perintah ADB tetap, penguraian paket dan PSS |
| `src-tauri/src/policy.rs` | Katalog risiko v2 dan persyaratan simulasi |
| `src-tauri/src/session.rs` | Sesi terikat perangkat, penanda, persetujuan sekali pakai |
| `src-tauri/src/sms.rs` | Pengelompokan lokal dan keluaran agregat |
| `src-tauri/src/report.rs` | Statistik berpasangan dan ekspor terbatas |
| `src-tauri/src/main.rs` | Perintah Tauri, pencegahan pemindaian bersamaan, dan riwayat |
| `src-tauri/migrations/` | Skema dan izin database lokal |
| `scripts/` | Build, instalasi, peluncur desktop, layanan PostgreSQL, dan integrasi kunci |

## Menguji tanpa HP

Gunakan Node.js 24, pnpm 11.25.0, Rust dan dependensi build Linux pada README. Pengujian tidak memerlukan ADB, akun GitHub, layanan PostgreSQL aktif, atau data pribadi.

```sh
pnpm install --frozen-lockfile
pnpm run check
pnpm test
pnpm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo build --manifest-path src-tauri/Cargo.toml --locked
```

Bangun frontend sebelum mengompilasi Rust agar aset dapat disematkan. Untuk merapikan perubahan gunakan `pnpm run format` dan `cargo fmt --manifest-path src-tauri/Cargo.toml`.

## Kriteria penerimaan

- Uji penolakan untuk USB tidak aktif, offline, belum diizinkan, pengguna sekunder, model berbeda, dan beberapa perangkat. Jangan hilangkan pemeriksaan ketika profil baru ditambahkan.
- Uji UID bersama, PID berulang, proses anak dan pembacaan memori yang tidak lengkap. Nilai tidak diketahui harus tetap berbeda dari nol.
- Jaga agar antarmuka hanya bisa meminta operasi yang telah ditentukan di Rust. Setiap usulan perubahan perangkat memerlukan desain persetujuan dan pemulihan tersendiri.
- Jika menguji ponsel pilot, bandingkan hitungan dengan `adb -d shell pm list packages --user 0 | grep -c '^package:'`. Periksa kategori sistem dengan opsi `-s` dan paket nonaktif dengan `-d` pada perintah pm. Laporkan selisihnya tanpa menyertakan keluaran mentah.
- Uji integrasi opsional setelah instalasi dengan `(source scripts/env.sh && .local/bin/k3guard-android-cleaner --diagnose)`. Perintah ini menambahkan satu ringkasan ke riwayat lokal jika HP didukung dan penyimpanan tersedia.
- Sebelum push, periksa `git diff --cached --check`, `git diff --cached --stat`, dan isi berkas yang berubah. Gunakan hanya contoh uji buatan.

## Uji penerimaan Phase 2

- **U-03** menguji penolakan paket di luar katalog, perubahan versi dan kondisi, perangkat berganti, dua klik serta persetujuan kedaluwarsa. Jalur simulasi hanya menghasilkan ringkasan.
- **U-07** menguji dua kelompok pengukuran, nilai negatif, sampel kurang, versi berubah, penyamaran data, serta hak akses berkas hasil ekspor.
- **U-08** menguji SMS sintetis. Dalam build tes, fungsi ADB diganti dengan data tiruan di memori. Penghitung kueri kotak masuk harus tetap nol ketika izin ditolak atau target berganti.
- Jangan pakai pesan pribadi, dump perangkat, atau data hasil pengguna sebagai fixture. Jangan mengurangi perlindungan demi menaikkan jumlah paket yang lolos.
