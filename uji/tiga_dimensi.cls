aset BATA :: muat_aset("../contoh/bata.bmp")
game_mulai("uji 3d", 20, 10, 60)
ubah n :: Angka = 0
ulang selama game_berjalan() [
    layar_bersih()
    kamera3d(0, 0, -3, 0, 0)
    kubus3d(vektor3(0, 0, 0), 1.5, 0.5, 0xFF0000)
    lantai3d(-1, 1, 4, 0x00FF00, 0x008800)
    model_obj("v -1 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n", 0, 0, -1, 0.5, 0, 0x0000FF)
    // segitiga di belakang kamera harus dipotong tanpa galat
    segitiga3(vektor3(-9, -1, -9), vektor3(9, -1, -9), vektor3(0, -1, 9), 0xFFFFFF)
    kubus3d_tekstur(vektor3(1, 0, 0), 1.0, 0.3, BATA)
    n <- n + 1
    jika n == 4 [ hentikan ]
]
game_selesai()
cetak("bingkai " + n)
