// AI buatan sendiri: ajari, tanya, simpan. Jalan offline di terminal dan APK.
ubah bot :: Bot = bot_dari_teks(baca_berkas("otak.txt"))
jika panjang(bot.tanya) == 0 [
    bot <- bot_ajar(bot, "halo", "Halo juga!")
    bot <- bot_ajar(bot, "siapa kamu", "Aku AI kecil buatanmu dengan Clase.")
]

judul_aplikasi("AI Lokal")
buat_input("tanya", "Pertanyaan")
buat_tombol("kirim", "Tanya", 0x1E88E5)
buat_teks("hasil", "")
buat_input("jawaban", "Ajari jawaban yang benar")
buat_tombol("ajar", "Ajarkan", 0x43A047)

ulang selama aplikasi_berjalan() [
    jika diklik("kirim") [
        tetap j :: Teks = bot_jawab(bot, isi("tanya"))
        jika j == "" [ ubah_teks("hasil", "Aku belum tahu. Ajari aku ya.") ]
        lain [ ubah_teks("hasil", j) ]
    ]
    jika diklik("ajar") dan isi("tanya") != "" dan isi("jawaban") != "" [
        bot <- bot_ajar(bot, isi("tanya"), isi("jawaban"))
        jika tulis_berkas("otak.txt", bot_ke_teks(bot)) [ ubah_teks("hasil", "Sudah kuingat.") ]
        lain [ ubah_teks("hasil", "Gagal menyimpan.") ]
    ]
]
