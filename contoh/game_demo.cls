// Tangkap bintang: panah kiri/kanan (atau a/d, atau sentuh), q untuk keluar.
ruang Permainan

tetap LEBAR :: Angka = 40
tetap TINGGI :: Angka = 18

fungsi main_game() [
    ubah pemain :: Angka = LEBAR / 2
    ubah bintang :: Vektor2 = vektor2(10, 1)
    ubah skor :: Angka = 0

    game_mulai("Tangkap Bintang", LEBAR, TINGGI, 20)
    ulang selama game_berjalan() [
        jika tombol("q") [ hentikan ]
        jika tombol("kiri") atau tombol("a") [ pemain <- pemain - 2 ]
        jika tombol("kanan") atau tombol("d") [ pemain <- pemain + 2 ]
        jika sentuh_aktif() [ pemain <- sentuh_x() ]
        jika pemain < 0 [ pemain <- 0 ]
        jika pemain > LEBAR - 5 [ pemain <- LEBAR - 5 ]

        bintang.y <- bintang.y + 8.0 * waktu_delta()
        jika tabrakan_kotak(pemain, TINGGI - 2, 5, 1, bintang.x, bintang.y, 1, 1) [
            skor <- skor + 1
            bintang <- vektor2(acak_angka(0, LEBAR - 1), 1)
        ] lain jika bintang.y >= desimal(TINGGI) [
            bintang <- vektor2(acak_angka(0, LEBAR - 1), 1)
        ]

        layar_bersih()
        gambar_teks(0, 0, "Skor: " + skor + "  (q keluar)")
        gambar_kotak(angka(bintang.x), angka(bintang.y), 1, 1, 0xFFD700)
        gambar_kotak(pemain, TINGGI - 2, 5, 1, 0x3399FF)
    ]
    game_selesai()
    cetak("Skor akhir: " + skor)
]
