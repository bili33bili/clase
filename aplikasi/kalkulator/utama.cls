// Kalkulator + asisten AI. Terminal: clase jalan aplikasi/kalkulator
// APK: clase apk aplikasi/kalkulator
judul_aplikasi("Kalkulator Clase")
gaya_css("body { background: #101418; color: #eee }")
buat_input("soal", "contoh: (2+3)*4^2")
buat_tombol("hitung", "Hitung", 0x1E88E5)
buat_tombol("hapus", "Hapus", 0xE53935)
buat_tombol("ai", "Tanya AI", 0x8E24AA)
buat_teks("hasil", "Hasil muncul di sini")

ulang selama aplikasi_berjalan() [
    jika diklik("hitung") [ ubah_teks("hasil", "= " + hitung(isi("soal"))) ]
    jika diklik("hapus") [
        ubah_teks("soal", "")
        ubah_teks("hasil", "")
    ]
    jika diklik("ai") [ ubah_teks("hasil", ai_tanya(isi("soal"))) ]
]
