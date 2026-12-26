// Jelajah kubus 3D: atas/bawah (w/s) jalan, kiri/kanan (a/d) berbelok, q keluar.
ruang Permainan3D

aset BINTANG :: muat_aset("bintang.obj")
aset BATA :: muat_aset("bata.bmp")

fungsi main_3d() [
    ubah pos :: Vektor3 = vektor3(0, 0, -6)
    ubah hadap :: Desimal = 0.0
    ubah kubus :: Vektor3 = vektor3(0, 0, 2)
    ubah putar :: Desimal = 0.0
    ubah skor :: Angka = 0

    game_mulai("Jelajah 3D", 72, 28, 20)
    ulang selama game_berjalan() [
        jika tombol("q") [ hentikan ]
        jika tombol("kiri") atau tombol("a") [ hadap <- hadap - 0.15 ]
        jika tombol("kanan") atau tombol("d") [ hadap <- hadap + 0.15 ]
        ubah langkah :: Desimal = 0.0
        jika tombol("atas") atau tombol("w") [ langkah <- 0.4 ]
        jika tombol("bawah") atau tombol("s") [ langkah <- -0.4 ]
        pos.x <- pos.x + sinus(hadap) * langkah
        pos.z <- pos.z + kosinus(hadap) * langkah
        putar <- putar + waktu_delta() * 1.5

        jika jarak3(pos, kubus) < 1.4 [
            skor <- skor + 1
            bunyi(880, 120)
            kubus <- vektor3(desimal(acak_angka(-6, 6)), 0, desimal(acak_angka(-6, 6)))
        ]

        layar_bersih()
        kamera3d(pos.x, 0.6, pos.z, hadap, -0.12)
        lantai3d(-1.0, 2.0, 8, 0x2E7D32, 0x1B5E20)
        kubus3d_tekstur(kubus, 1.0, putar, BATA)
        piramida3d(vektor3(-5, 0, 5), 2.0, 0.0, 0x42A5F5)
        model_obj(teks_dari(BINTANG), 4.0, 0.8, 5.0, 1.0, putar, 0xFFD700)
        gambar_teks(0, 0, "Skor: " + skor + "  (q keluar)")
    ]
    game_selesai()
    cetak("Skor akhir: " + skor)
]
