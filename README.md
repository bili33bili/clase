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
Gunakan `clase jalan contoh` (server web) atau `clase jalan contoh game` (permainan).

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

Server web mendengarkan di `127.0.0.1`. Set `CLASE_HOST=0.0.0.0` agar bisa diakses dari jaringan.
Variabel `CC` memilih kompiler C.

`--grafis` perlu SDL2 (`apt install libsdl2-dev`, `brew install sdl2`, atau paket `sdl2` di Termux
beserta layar X11 seperti Termux:X11).

## Batasan v1

- Memori teks dan daftar belum dibebaskan. Program yang lama berjalan (game, server) akan terus membesar.
- Grafis hanya 2D lewat SDL2. Belum ada 3D, OpenGL ES, Raylib, atau audio.
- `https://` memerlukan program `curl`.
- Server web melayani satu koneksi pada satu waktu; cocok untuk lokal, bukan produksi.
- `ruang` hanya label; semua nama berada dalam satu ruang global.
- REPL tidak menjalankan fungsi game, web, HTTP, dan JSON.
- Target web: `Angka` presisi sampai 2^53; fungsi berkas dan sistem tidak tersedia.
- Image `FROM scratch` tidak punya shell atau `curl`, jadi `perintah_*` dan `https` tidak berfungsi di sana.
- Windows memerlukan MinGW (bukan MSVC).

## Ukuran

Diukur di Linux x86-64: program hasil `clase bangun` sekitar 14–20 KB untuk contoh kecil (dinamis);
kompiler `clase` sendiri sekitar 760 KB. Angka di platform lain berbeda.

## Web Studio (MVP)

Buka `studio/index.html` melalui server statis lokal (misalnya `python -m http.server 8000` dari root repositori, lalu kunjungi `/studio/`). Studio menyediakan editor browser, penyimpanan lokal, ekspor `.cls`, delapan paket kosakata, impor/ekspor kamus JSON khusus, penerjemah kata kunci, pratinjau terbatas, dan demo kubus WebGL2 terpisah.

**Batasan penting:** pratinjau hanya mendukung pernyataan `cetak("teks")` dan ekspresi aritmetika angka sederhana. Studio belum memanggil kompiler Rust, belum menjadi WASM, dan belum mendukung eksekusi seluruh bahasa Clase. Penerjemah hanya mengganti token kata kunci; paket bahasa adalah kamus bantu, bukan klaim bahwa parser native menerima semua dialek secara langsung.

Tes Studio: `node --test tests/studio.test.mjs`. Tes ini juga dijalankan oleh GitHub Actions.
