# Clase

Bahasa pemrograman kompilasi native berbahasa Indonesia. Kompiler ditulis dengan Rust tanpa crate eksternal;
program `.cls` diterjemahkan ke C99 lalu dikompilasi dengan clang/gcc.

## Pasang

Termux, Linux, macOS:

```bash
curl -sSL https://raw.githubusercontent.com/bili33bili/clase/main/install.sh | bash
```

Windows (PowerShell; perlu Rust, git, dan MinGW-w64 gcc di PATH):

```powershell
irm https://raw.githubusercontent.com/bili33bili/clase/main/install.ps1 | iex
```

Di Termux, rust dan clang dipasang otomatis. Di Linux/macOS, Rust dan kompiler C harus sudah ada.
Internet hanya diperlukan saat memasang.

## Perintah

| Perintah | Fungsi |
|---|---|
| `clase` | mode interaktif `clase > ` (`keluar` untuk berhenti) |
| `clase jalan <file.cls \| folder> [argumen]` | kompilasi lalu jalankan |
| `clase bangun <file.cls \| folder> [keluaran]` | hasilkan binary native |
| `... --grafis` | jendela SDL2 untuk fungsi game |
| `... --target web` | bundel browser di `dist-web/` |
| `clase docker <file.cls \| folder>` | buat Dockerfile `FROM scratch` dan image |
| `clase periksa <file.cls>` | periksa tipe saja |
| `clase versi` | versi |

Folder dipindai rekursif: semua `.cls` digabung (`utama.cls` terakhir), semua `.html`, `.css`, `.js`
ditanam ke binary sebagai aset web. Folder tersembunyi, `target`, `node_modules`, `dist-web`, dan `docker-clase` dilewati.
Gunakan `clase jalan contoh` (server web), `clase jalan contoh game` (permainan 2D), atau `clase jalan contoh 3d` (permainan 3D).

## Aplikasi, APK, EXE, dan penerbitan

| Perintah | Fungsi |
|---|---|
| `clase jaga <folder> [--ram 500]` | jalankan; matikan bila RAM lewat batas (MB, Linux/Termux), nyalakan lagi bila mati. Berhenti setelah 5 kali mati beruntun |
| `clase apk <folder> [--nama N] [--ikon i.png] [--arg a]` | buat APK (WebView berisi versi web) |
| `clase exe <folder> [--ikon i.png]` | buat `.exe` Windows (perlu MinGW; disembunyikan di HP) |
| `clase terbit <folder> [nama]` | terbitkan ke `https://<akun>.github.io/<nama>/` |

Tanpa `--ikon`, Clase menanyakan jalur berkas PNG (Enter untuk ikon bawaan). Ikon `.exe` maksimal 256x256.

- **APK di Termux:** `pkg install aapt apksigner d8 openjdk-17`. Cara lain tanpa alat apa pun: push repo ini,
  job `apk` di Actions menghasilkan APK yang bisa diunduh (artifact `apk-clase`).
- **Terbit:** sekali saja `pkg install gh git` (atau pasang GitHub CLI) lalu `gh auth login`.
  Repo yang dibuat bersifat publik. Nama harus unik di akun Anda.
- **jaga:** bila Android mematikan seluruh Termux, penjaga ikut mati. `termux-wake-lock` mengurangi risikonya.

Contoh: `clase jalan aplikasi/kalkulator`, `clase jalan aplikasi/game` (spasi = main otomatis).

### Antarmuka (terminal menjadi menu, web/APK menjadi elemen HTML)

```
judul_aplikasi("Halo")
buat_input("nama", "Nama Anda")
buat_tombol("sapa", "Sapa", 0x43A047)
buat_teks("hasil", "")
ulang selama aplikasi_berjalan() [
    jika diklik("sapa") [ ubah_teks("hasil", "Halo " + isi("nama")) ]
]
```

Penghubung web (diabaikan di terminal): `gaya_css(css)`, `html(isi)`, `jalankan_js(kode)`.
Berkas `.html`, `.css`, `.js` di folder proyek juga ikut terbawa.

### Fungsi tambahan

- Teks: `potong(t,mulai,n) cari ganti pisah gabung huruf_besar huruf_kecil json_teks`
- Matematika: `hitung("2+3*4") pangkat lantai bulat mutlak maks minimum`
- Lain: `waktu_ms env log_merah log_hijau log_kuning jalankan_clase(kode)`
- AI: `ai_tanya(pertanyaan)`. Set `export CLASE_AI_KEY=...` (kunci API Anthropic, berbayar;
  model bisa diganti lewat `CLASE_AI_MODEL`). Tidak tersedia di web/APK.

`jalankan_clase` menjalankan kode apa pun yang diberikan. Jangan pakai pada jawaban AI atau masukan orang lain
tanpa membacanya dulu.

## AI buatan sendiri (offline)

| Jenis | Fungsi |
|---|---|
| Jaringan saraf | `jaringan_baru(masuk,tengah,keluar)`, `jaringan_latih(j,x,target,laju)`, `jaringan_tebak(j,x)`, `jaringan_ke_teks`, `jaringan_dari_teks` |
| Bot tanya-jawab | `bot_baru()`, `bot_ajar(b,tanya,jawab)`, `bot_jawab(b,tanya)`, `bot_ke_teks`, `bot_dari_teks` |

Fungsi latih dan ajar mengembalikan objek baru: `j <- jaringan_latih(j, x, t, 0.8)`.
Contoh: `clase jalan aplikasi/ai`. Ini AI kecil (pola angka dan pencocokan kata), bukan model bahasa.

Untuk model bahasa lokal, jalankan server bergaya OpenAI (Ollama atau llama.cpp), lalu:

```bash
export CLASE_AI_URL=http://127.0.0.1:11434/v1/chat/completions
export CLASE_AI_MODEL=llama3.2
```

## Kamus dan penanganan galat

```
ubah k :: Kamus = kamus_isi(kamus_baru(), "nama", "Ani")
cetak(kamus_ambil(k, "nama"))        // juga: kamus_ada, kamus_posisi

coba [
    lempar("ada masalah")
] tangkap pesan [
    log_merah(pesan)
]
```

`kembali` tidak boleh dipakai di dalam blok `coba`. Di APK/web, `baca_berkas`, `tulis_berkas`, dan `hapus_berkas`
memakai penyimpanan lokal aplikasi. Di Termux dengan Termux:API, ikon APK bisa dipilih dari galeri.

## Method, ruang, latar, tekstur

```
ruang Utama
pakai "toko.cls"            // berisi: ruang Toko ... fungsi total() -> Angka

cetak(nama.huruf_besar())   // x.f(a) sama dengan f(x, a)
cetak(Toko.total())         // fungsi milik ruang Toko
latar kerja(3)              // jalan di proses terpisah
latar kerja(4)
tunggu_semua()
```

- Di dalam suatu ruang, fungsi ruang itu didahulukan. Nama yang ada di beberapa ruang lain harus ditulis `Ruang.nama()`.
- `latar` tidak berbagi memori: tukar hasil lewat berkas. Di Windows dan REPL dijalankan bergantian.
- Tekstur: `kubus3d_tekstur(pusat,ukuran,sudut,aset)`, `segiempat3d_tekstur`, `segitiga3d_tekstur`, memakai BMP 24/32-bit tanpa kompresi.

## Khusus APK

- **Nyala ulang otomatis:** bila proses halaman dimatikan Android, aplikasi dibuat ulang. Perlu `android.jar` API 26+
  (tersedia di GitHub Actions); dengan jar lama fitur ini dilewati.
- **Batas RAM:** halaman dimuat ulang bila memori JavaScript melewati 500 MB. Data yang belum disimpan hilang.
- **Perintah sistem:** `clase apk <folder> --izinkan-perintah` mengaktifkan `perintah_sistem` dan `perintah_keluaran`
  di dalam sandbox aplikasi (tanpa root). Jangan gabungkan dengan `jalankan_js`/`html` berisi teks dari orang lain.

## Bahasa

```
ruang Toko                      // label modul
pakai "lain.cls"                // impor rekursif, aman dari impor melingkar

bentuk Barang [ nama :: Teks, harga :: Angka ]

fungsi total(d :: Daftar[Barang]) -> Angka [
    ubah jumlah :: Angka = 0
    ubah i :: Angka = 0
    ulang selama i < panjang(d) [
        jumlah <- jumlah + d[i].harga
        i <- i + 1
    ]
    kembali jumlah
]

ubah keranjang :: Daftar[Barang] = []
tambah(keranjang, Barang("kopi", 12000))
cetak("Total: " + total(keranjang))
total(keranjang) -> cetak       // aliran nilai: sama dengan cetak(total(keranjang))

cocok panjang(keranjang) [
    0 ~> cetak("kosong")
    _ ~> cetak("ada isi")
]
ulang 3 kali [ cetak("hai") ]
```

- Tipe: `Angka`, `Desimal`, `Teks`, `Logika`, `Biner`, `Kosong`, `Daftar[T]`, dan `bentuk`.
- `tetap` dan parameter tidak bisa diubah. `ubah` diubah dengan `<-`.
- Daftar dan bentuk disalin saat disimpan ke variabel lain.
- Operator: `+ - * / %`, `== != < <= > >=`, `dan atau bukan`. `hentikan`, `lanjut`.
- Indeks ditulis menempel (`d[0]`). Daftar literal: `[1, 2, 3]`.
- Kode level atas berjalan berurutan; `fungsi utama()` (bila ada) dipanggil setelahnya.
- `aset NAMA :: muat_aset("file.png")` menanam berkas sebagai `Biner` (path relatif terhadap berkas `.cls`).

## Pustaka bawaan

| Kelompok | Fungsi |
|---|---|
| Umum | `cetak teks angka desimal panjang tambah baca argumen(i) jeda(ms) keluar_program(kode)` |
| Matematika | `akar acak_angka(a,b) vektor2 vektor3 vektor2_tambah vektor2_skala jarak jarak3 tabrakan_kotak` |
| Berkas | `baca_berkas tulis_berkas hapus_berkas daftar_berkas baca_biner tulis_biner teks_dari` |
| Sistem | `perintah_sistem(cmd) -> Angka`, `perintah_keluaran(cmd) -> Teks` |
| Jaringan | `http_ambil(url)`, `http_kirim(url, isi_json)`, `json_ambil(json, "a.b.0")` |
| Web | `web_rute(rute, konten, mime)`, `web_layani(port, rute, konten, mime)`, `web_layani_folder(port)` |
| Game | `game_mulai(judul,l,t,fps) game_berjalan() game_selesai() waktu_delta() tombol(nama) sentuh_aktif() sentuh_x() sentuh_y() layar_bersih() gambar_teks(x,y,teks) gambar_kotak(x,y,l,t,warna)` |
| 3D | `kamera3d(x,y,z,hadap,dongak) segitiga3d(...9 koordinat, warna) segitiga3 segiempat3d kubus3d(pusat,ukuran,sudut,warna) piramida3d lantai3d(tinggi,sisi,petak,warna1,warna2) model_obj(teks_obj,x,y,z,skala,sudut,warna) sinus kosinus` |
| Suara | `bunyi(frekuensi,ms)`, `putar_wav(aset)` |
| Memori | `memori_terpakai()` |

Server web mendengarkan di `127.0.0.1`. Set `CLASE_HOST=0.0.0.0` agar bisa diakses dari jaringan.
Variabel `CC` memilih kompiler C.

`--grafis` perlu SDL2 (`apt install libsdl2-dev`, `brew install sdl2`, atau paket `sdl2` di Termux
beserta layar X11 seperti Termux:X11).

## Pengujian

Setiap push menjalankan `.github/workflows/uji.yml` (tab **Actions** di GitHub): Linux x86-64 dan ARM64,
macOS, Windows, Termux (container), serta image Docker. Di komputer sendiri: `CLASE=clase bash uji/uji.sh`.

## Batasan

- Pengumpul sampah bersifat konservatif: sesekali ada memori yang baru dilepas belakangan. Batas awalnya 8 MB (`CLASE_GC_KB`).
- 3D digambar oleh CPU (tanpa GPU): cocok untuk model sederhana, bukan game 3D berat. Belum ada OpenGL ES atau Raylib.
- Di terminal, `bunyi` hanya membunyikan bel dan `putar_wav` diam; suara penuh perlu `--grafis`.
- `https://` memerlukan program `curl`.
- Server web memakai satu proses per koneksi (Windows: satu koneksi bergantian); tanpa TLS.
- `ruang` hanya memisahkan nama fungsi; bentuk dan variabel global tetap satu ruang.
- REPL tidak menjalankan fungsi game dan web; HTTP di REPL memakai `curl`.
- Target web: `Angka` presisi sampai 2^53; fungsi berkas dan sistem tidak tersedia.
- Image `FROM scratch` tidak punya shell atau `curl`, jadi `perintah_*` dan `https` tidak berfungsi di sana.
- Windows memerlukan MinGW (bukan MSVC).

## Ukuran

Diukur di Linux x86-64: program hasil `clase bangun` sekitar 19 KB untuk program satu baris;
kompiler `clase` sendiri sekitar 800 KB. Angka di platform lain berbeda.
