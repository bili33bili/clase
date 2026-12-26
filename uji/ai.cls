// jaringan saraf belajar XOR; dicoba ulang bila bobot awal kurang beruntung
tetap x :: Daftar[Daftar[Desimal]] = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]]
tetap t :: Daftar[Desimal] = [0.0, 1.0, 1.0, 0.0]
fungsi cek(j :: Jaringan) -> Logika [
    ubah i :: Angka = 0
    ubah ok :: Logika = benar
    ulang 4 kali [
        tetap y :: Daftar[Desimal] = jaringan_tebak(j, x[i])
        jika (y[0] > 0.5) != (t[i] > 0.5) [ ok <- salah ]
        i <- i + 1
    ]
    kembali ok
]
ubah jar :: Jaringan = jaringan_baru(2, 4, 1)
ubah benar_semua :: Logika = salah
ubah usaha :: Angka = 0
ulang selama bukan benar_semua dan usaha < 3 [
    jar <- jaringan_baru(2, 4, 1)
    ulang 4000 kali [
        ubah i :: Angka = 0
        ulang 4 kali [
            jar <- jaringan_latih(jar, x[i], [t[i]], 0.8)
            i <- i + 1
        ]
    ]
    benar_semua <- cek(jar)
    usaha <- usaha + 1
]
cetak("xor " + benar_semua)
cetak("simpan-muat " + cek(jaringan_dari_teks(jaringan_ke_teks(jar))))

ubah b :: Bot = bot_ajar(bot_baru(), "Apa nama ibu kota Indonesia?", "Lihat catatanmu")
b <- bot_dari_teks(bot_ke_teks(b))
cetak(bot_jawab(b, "ibu kota indonesia apa"))
cetak("[" + bot_jawab(b, "resep nasi goreng") + "]")

ubah k :: Kamus = kamus_isi(kamus_baru(), "a", "1")
k <- kamus_isi(k, "a", "2")
cetak(kamus_ambil(k, "a") + " " + kamus_ada(k, "z"))

ubah n :: Angka = 0
ulang 3 kali [
    coba [
        n <- n + 1
        jika n == 2 [ lempar("dua") ]
        tetap d :: Daftar[Angka] = [1]
        cetak(d[n - 1])
    ] tangkap e [
        cetak("tangkap " + e)
    ]
]
fungsi lokal() -> Angka [
    ubah hitungan :: Angka = 0
    coba [
        hitungan <- 41
        lempar("x")
    ] tangkap e [
        hitungan <- hitungan + 1
    ]
    kembali hitungan
]
cetak(lokal())
