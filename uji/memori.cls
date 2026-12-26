// Ratusan MB alokasi sementara; yang masih dipakai harus tetap utuh.
bentuk Catatan [ judul :: Teks, angka2 :: Daftar[Angka] ]
ubah simpan :: Daftar[Catatan] = []
ubah sarang :: Daftar[Daftar[Teks]] = []

fungsi buat(i :: Angka) -> Catatan [
    ubah d :: Daftar[Angka] = []
    ulang 20 kali [ tambah(d, i) ]
    kembali Catatan("c" + i, d)
]

ubah i :: Angka = 0
ulang selama i < 100000 [
    tetap c :: Catatan = buat(i)
    jika i % 1000 == 0 [
        tambah(simpan, c)
        tambah(sarang, ["s" + i, "t" + i])
    ]
    i <- i + 1
]

ubah salah_isi :: Angka = 0
ubah k :: Angka = 0
ulang selama k < panjang(simpan) [
    tetap n :: Angka = k * 1000
    jika simpan[k].judul != "c" + n atau simpan[k].angka2[19] != n atau sarang[k][1] != "t" + n [ salah_isi <- salah_isi + 1 ]
    k <- k + 1
]
cetak("tersimpan " + panjang(simpan) + " rusak " + salah_isi)
cetak(memori_terpakai() < 4000000)
