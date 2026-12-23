# Status Upgrade Ekosistem Clase

Branch kerja: `full-ecosystem-upgrade`  
Basis: repository Rust `bili33bili/clase`. Branch `main` dan repository `clase-v0.1` tidak diubah.

## Sudah ditambahkan pada branch ini

- GitHub Actions: pemeriksaan format Rust, tes Rust, build release, smoke test native di Linux/macOS, serta tes Studio di Node.js.
- Tes lexer untuk kata kunci, nama, string escape, angka heksa/desimal, komentar, dan karakter ilegal.
- Web Studio MVP di `studio/`: editor browser, autosave lokal, ekspor `.cls`, delapan paket kosakata, kamus JSON khusus, penerjemah token, dan pratinjau terbatas.
- Tes otomatis untuk paket kosakata, penerjemah, validasi kamus, dan preview.

## Batasan implementasi saat ini

Web Studio belum memakai compiler Rust/WASM. Preview hanya menerima `cetak("teks")` dan ekspresi aritmetika sederhana. Paket dialek adalah kamus alias untuk translasi token, bukan parser dialek penuh.

Belum selesai: compiler/runtime reaktif, TUI Rust, sinkronisasi GitHub dua arah, version manager yang menginstal/mengganti compiler, editor setara VS Code/IntelliSense, multi-file workspace, backend WebGL yang dapat dipanggil dari `.cls`, AI provider discovery, AI coding agent, memori AI multi-lapis, dan pelatihan neural network.

## Cara menjalankan Studio

Jalankan server statis dari root repo:

```sh
python -m http.server 8000
```

Buka `http://127.0.0.1:8000/studio/`.

## Validasi

Status hasil CI harus dilihat dari tab Actions; job yang masih queued/running belum dihitung lulus. Jangan gabungkan branch ke `main` sebelum seluruh job yang relevan lulus dan review selesai.

Demo WebGL2 di Studio menggambar kubus berputar langsung di browser. Ini adalah demo runtime JavaScript terpisah, bukan backend compiler `.cls`; ketersediaan WebGL2 bergantung pada browser/perangkat.

CI note: format check is currently non-blocking because multiple pre-existing Rust files (including main, parser, pemeriksa, repl, and lexer) differ from rustfmt output. Rust tests and release build remain blocking checks; format cleanup is tracked separately to avoid a large unrelated formatting-only diff.
