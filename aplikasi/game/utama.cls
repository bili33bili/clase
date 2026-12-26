// Tangkap bintang. Tekan spasi / OK untuk mode otomatis (robot main sendiri), q keluar.
tetap LEBAR :: Angka = 32
tetap TINGGI :: Angka = 16
ubah pemain :: Angka = 14
ubah bx :: Angka = 5
ubah by :: Desimal = 1.0
ubah skor :: Angka = 0
ubah otomatis :: Logika = salah

game_mulai("Tangkap Bintang", LEBAR, TINGGI, 20)
ulang selama game_berjalan() [
    jika tombol("q") [ hentikan ]
    jika tombol("spasi") [ otomatis <- bukan otomatis ]
    jika otomatis [
        jika pemain + 2 < bx [ pemain <- pemain + 1 ]
        jika pemain + 2 > bx [ pemain <- pemain - 1 ]
    ]
    jika tombol("kiri") atau tombol("a") [ pemain <- pemain - 2 ]
    jika tombol("kanan") atau tombol("d") [ pemain <- pemain + 2 ]
    jika sentuh_aktif() [ pemain <- sentuh_x() - 2 ]
    pemain <- angka(maks(0, minimum(desimal(pemain), desimal(LEBAR - 5))))

    by <- by + 8.0 * waktu_delta()
    jika by >= desimal(TINGGI - 2) [
        jika bx >= pemain dan bx < pemain + 5 [
            skor <- skor + 1
            bunyi(880, 80)
        ]
        bx <- acak_angka(0, LEBAR - 1)
        by <- 1.0
    ]

    layar_bersih()
    gambar_teks(0, 0, "Skor:" + skor)
    jika otomatis [ gambar_teks(16, 0, "OTOMATIS") ]
    gambar_kotak(bx, angka(by), 1, 1, 0xFFD700)
    gambar_kotak(pemain, TINGGI - 2, 5, 1, 0x3399FF)
]
game_selesai()
cetak("Skor akhir: " + skor)
