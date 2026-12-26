ruang Utama
pakai "toko.cls"
bentuk Orang [ nama :: Teks ]
fungsi sapa(o :: Orang) -> Teks [ kembali "halo " + o.nama ]
fungsi total() -> Angka [ kembali 1 ]
fungsi kerja(n :: Angka) [ jika tulis_berkas("hasil" + n + ".txt", teks(n * n)) [ ] ]
tetap o :: Orang = Orang("Ani")
cetak(o.sapa())
cetak(Orang("Budi").sapa().huruf_besar())
cetak(total() + Toko.total())
cetak(Toko.label())
ubah d :: Daftar[Angka] = []
d.tambah(5)
cetak(d.panjang())
latar kerja(3)
latar kerja(4)
tunggu_semua()
cetak(baca_berkas("hasil3.txt") + " " + baca_berkas("hasil4.txt"))
cetak(hapus_berkas("hasil3.txt") dan hapus_berkas("hasil4.txt"))
