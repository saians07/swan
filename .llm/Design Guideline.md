# Desain tampilan SWAN

24 Desember 2026

> Ringkasan tertulis dari dua sumber. Jika isinya berbeda, sumber di bawah yang berlaku.
>
> - Layar (27 gambar, tema terang dan gelap): https://claude.ai/artifact/KbD5ZQxhtka1pAUFkDts46
> - Brand guideline (warna, huruf, komponen, aturan logo): https://claude.ai/artifact/Nnqq1SZA8upb8ox2VWq4ex

Desain ini mengikuti [BRD](BRD-SWAN.md), [PRD](PRD-SWAN.md), dan [TDD](TDD-SWAN.md). Semua angka di layar adalah data contoh.

## Arah desain

Semboyan: **Tenang di permukaan, sigap di bawahnya.** Putih badan angsa adalah warna dasar. Layar tenang setiap hari, dan hanya Halt dan Flatten yang menonjol.

- **Oranye hanya untuk Halt dan Flatten.** Tidak ada tombol, ikon, atau grafik lain yang berwarna oranye, kecuali paruh di logo.
- **Naik biru, turun merah tua,** selalu dengan tanda ▲ atau ▼. Tidak ada hijau dan merah, karena sulit dibedakan orang yang buta warna merah-hijau.
- **Jarak, bukan kotak.** Bagian dipisah dengan ruang dan garis tipis, tanpa kartu, bayangan, atau gradasi.
- **Dua tema, terang dan gelap,** dengan susunan layar yang sama. Pengguna memilih Terang, Gelap, atau Ikut perangkat di Pengaturan. Kode memakai nama token, bukan kode warna.
- **Satu angka besar per layar.**
- **Ciri khas: ukuran kedalaman.** Drawdown digambar sebagai kedalaman air: puncak di atas, batas rugi di dasar. Tinggi bagian terang = drawdown ÷ batas.

## Logo

File logo ada di `assets/logo/` di project ini.

| File | Pakai untuk |
| --- | --- |
| `swan-logo-horizontal.svg` | Logo utama di tema terang |
| `swan-logo-horizontal-dark.svg` | Logo utama di tema gelap |
| `swan-logo.svg` | Angsa saja di tema terang |
| `swan-logo-dark.svg` | Angsa saja di tema gelap |
| `swan-app-icon.svg` | Ikon aplikasi, favicon, bot Telegram, dan ukuran kecil |
| `swan-app-icon-android-background.svg` | Latar biru untuk ikon adaptif Android |
| `swan-mono.svg` | Satu warna di latar terang, misalnya untuk cetak |
| `swan-mono-dark.svg` | Satu warna putih di latar gelap |

## Warna

| Token | Terang | Gelap | Pakai untuk |
| --- | --- | --- | --- |
| `feather` | `#ffffff` | `#0a1238` | Putih badan angsa. Warna dasar dan latar semua layar. Paling sedikit tiga perempat dari setiap layar. |
| `feather-shade` | `#f1f4fb` | `#16204f` | Bayangan bulu. Menu samping, baris terpilih, latar pesan bot. |
| `line` | `#d9dfee` | `#2b376c` | Garis pemisah tabel dan bagian. Hiasan saja, jangan jadi satu-satunya batas tombol. |
| `line-strong` | `#76809f` | `#7e8abb` | Tepi kolom isian dan tombol sekunder. Kontras 3:1 atau lebih di `feather` dan `feather-shade`. |
| `ink` | `#12205e` | `#f6f8ff` | Biru tua garis tepi angsa dan tulisan SWAN di logo. Teks utama, tombol utama, menu aktif, cincin fokus. |
| `on-ink` | `#ffffff` | `#0a1238` | Teks dan ikon di atas isian `ink`. |
| `ink-muted` | `#505a7c` | `#b4bee2` | Keterangan, tanggal, judul kolom. Lolos 4.5:1 di `feather` dan `feather-shade`. |
| `beak` | `#ff8a1f` | `#ff9a3d` | Oranye paruh dari logo. Di layar hanya untuk Halt dan Flatten. Kontrasnya di `feather` hanya 2.4:1, jadi tombolnya selalu punya tepi `ink` dan warna ini tidak dipakai untuk teks. |
| `on-beak` | `#12205e` | `#0a1238` | Teks di atas isian `beak`. Selalu biru tua, juga di tema gelap. |
| `water` | `#0b63a8` | `#6cc5ff` | Biru riak air di logo, digelapkan supaya terbaca sebagai teks. Angka naik, garis grafik, tautan, dan status aktif. Selalu disertai tanda naik atau kata. |
| `water-light` | `#dcf0fb` | `#12406e` | Cahaya air di bawah angsa. Isi di bawah garis grafik dan latar pesan berhasil. |
| `ebb` | `#a3214a` | `#ff9db6` | Angka turun, order gagal, dan pesan kesalahan. Selalu disertai tanda turun atau kata. |
| `ebb-light` | `#fbe4ea` | `#57203f` | Latar pesan kesalahan dan baris CSV yang bermasalah. |
| `wing-blue` | `#1c8fe3` | `#4db5ff` | Sayap bawah di logo. Hanya untuk bagian kedua di grafik komposisi. Jangan dipakai untuk teks. |
| `wing-teal` | `#19bfd3` | `#3fe0e8` | Sayap atas di logo. Hanya untuk bagian ketiga di grafik komposisi. Jangan dipakai untuk teks. |

## Huruf

Satu keluarga huruf: Archivo, dengan angka selebar sama (`tabular-nums`).

| Gaya | Ukuran / tinggi baris | Tebal | Pakai untuk |
| --- | --- | --- | --- |
| `angka-besar` | 60px / 64px | 600 | Satu angka terpenting per layar di web. Tambahkan kelas lebar. |
| `angka-ponsel` | 38px / 44px | 600 | Satu angka terpenting per layar di ponsel. Tambahkan kelas lebar. |
| `angka-sedang` | 26px / 32px | 600 | Angka ringkasan kedua. |
| `judul` | 20px / 28px | 600 | Judul layar ponsel dan dialog. |
| `bagian` | 17px / 24px | 600 | Judul bagian. |
| `isi` | 15px / 22px | 400 | Teks biasa dan isi tabel. |
| `isi-tebal` | 15px / 22px | 600 | Label tombol, nama aset, total. |
| `kecil` | 13px / 18px | 400 | Keterangan. Ukuran terkecil yang boleh dipakai. |

## Jarak dan sudut

| Token | Nilai | Pakai untuk |
| --- | --- | --- |
| `jarak-1` | 4px | Ikon ke label. |
| `jarak-2` | 8px | Antar elemen kecil. |
| `jarak-3` | 12px | Judul ke isi. |
| `jarak-4` | 16px | Isi dalam kolom isian dan dialog. |
| `jarak-5` | 20px | Tepi kiri dan kanan layar ponsel. |
| `jarak-8` | 32px | Antar bagian. |
| `jarak-10` | 40px | Tepi isi halaman web. |
| `sentuh` | 48px | Tinggi terkecil tombol dan baris yang bisa disentuh. |
| `sentuh-darurat` | 60px | Tinggi tombol Halt dan Flatten. |
| `sudut` | 8px | Tombol dan kolom isian. |
| `sudut-lembar` | 20px | Lembar konfirmasi di ponsel dan dialog di web. |
| `sudut-ikon` | 22% | Sudut ikon aplikasi, sama dengan file logonya. |

## Layar

Menu selalu berisi empat pilihan: Portfolio, Trading, Keuangan, Pengaturan. Di web, menu ada di kiri dengan logo di atasnya. Di ponsel, menu ada di bawah. Setiap layar SWAN digambar dalam tema terang dan gelap. Pesan bot hanya satu, karena warnanya mengikuti Telegram. Ukuran gambar: web lebar 1360 piksel, ponsel 390 × 844 piksel.

| Layar | Isi, dari atas ke bawah | PRD |
| --- | --- | --- |
| Masuk (ponsel) | Logo, email, kata sandi, tombol Masuk, tautan Lupa kata sandi, tombol Masuk dengan Google | AK-1, AK-2, AK-7 |
| Portfolio (web, ponsel) | Status Garuda, nilai total, untung/rugi sejak awal bulan, grafik nilai, bagian per jenis aset, daftar aset. Web menambah pilihan IDR/USD, bagian per broker, dan ukuran kedalaman | PF-1, PF-2, TR-3, GR-1 |
| Trading (web, ponsel) | Status Garuda, ukuran kedalaman, posisi terbuka, riwayat order dengan alasan gagal, tombol Halt dan Flatten. Di ponsel kedua tombol selalu terlihat di atas menu | TR-1 sampai TR-3, GR-1, GR-2 |
| Keuangan (web, ponsel) | Pilihan laporan (Milik saya, Milik Sari), kekayaan bersih tanpa portfolio, uang masuk dan keluar bulan ini, anggaran, tagihan berikutnya, tombol Bagikan dan Tambah data. Web menambah pengeluaran per kategori serta daftar aset dan utang | FN-1 sampai FN-3, FN-9, SH-2 |
| Tambah data (ponsel) | Pilihan Satu data atau File CSV. CSV: jumlah baris siap, bermasalah, dan sudah pernah; alasan tiap baris bermasalah; pilihan tetap memasukkan duplikat; unduh contoh CSV; tombol Simpan | FN-4 sampai FN-8, FN-10 |
| Berbagi laporan (ponsel) | Email anggota, akses Melihat atau Melihat dan mengedit, Kirim undangan. Setelah terkirim: status undangan, ubah jenis akses, Cabut akses. Undangan yang diterima: Terima atau Tolak | SH-1, SH-3 |
| Pengaturan (ponsel) | Mata uang beserta waktu kurs, tema, Telegram (Kirim pesan uji, Putuskan), akun, Ubah kata sandi, Keluar | AK-4 sampai AK-6, TG-1 |
| Pesan bot Telegram | Order tereksekusi, order gagal, tagihan, anggaran terlewati, drawdown mencapai batas, Garuda mati | TG-2 sampai TG-5 |

## Alur Halt dan Flatten

1. Pengguna menekan Halt atau Flatten di layar Trading.
2. Lembar konfirmasi muncul: "Kirim Halt ke Garuda?", dengan pilihan untuk mengirim sinyal satunya juga, tombol oranye Kirim, dan Batal.
3. Hasilnya salah satu dari:
   - **Diterima:** latar `water-light`, "Halt diterima Garuda", jam penerimaan, dan keterangan bahwa trading dilanjutkan dari Garuda.
   - **Ditolak:** latar `ebb-light`, beserta alasan dari Garuda.
   - **Belum terbukti diterima:** latar `ebb-light`, "Tidak ada balasan dalam 3 detik. Periksa Garuda langsung, karena sinyal mungkin sudah sampai.", dan tombol Kirim ulang.
4. Hasil tetap di layar sampai pengguna menutupnya. Keadaan belum terbukti tidak boleh ditulis "gagal".

Di tema gelap, lembar konfirmasi memakai `feather-shade` dan layar di belakangnya digelapkan 60%.

## Bahasa di layar

- Bahasa Indonesia yang singkat. SWAN menyebut pengguna "Anda". Tanpa emoji dan tanda seru.
- Halt dan Flatten tidak diterjemahkan.
- Uang `Rp 6.240.000` dan `US$ 338,78`, persen `2,6%`, jam `09.15`, tanggal `24 Des 2026`.
- Tulis fakta lebih dulu, lalu tindakan yang bisa dilakukan.

## Belum digambar

- Versi web untuk Masuk, Tambah data, Berbagi, dan Pengaturan
- Lupa kata sandi dan menghubungkan Telegram untuk pertama kali
- Formulir aset, anggaran, tagihan, dan utang, serta pilihan mata uang di formulir satu data
- Layar saat Garuda mati, koneksi terputus, dan data masih kosong. Komponen untuk Garuda mati sudah ada di brand guideline
- Hasil "ditolak" sebagai layar. Komponennya sudah ada di brand guideline

## Sudah diputuskan pemilik

- 24 Desember 2026: SWAN punya tema terang dan gelap. Keputusan ini belum ditulis di PRD.

## Belum diputuskan pemilik

- Apakah tombol Halt dan Flatten juga ada di layar Portfolio. Sekarang hanya di Trading.
