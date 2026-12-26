ruang Uji
bentuk Orang [ nama :: Teks, nilai :: Daftar[Angka] ]
ubah hitung :: Angka = 0
fungsi fib(n :: Angka) -> Angka [ jika n < 2 [ kembali n ] kembali fib(n - 1) + fib(n - 2) ]
tetap a :: Orang = Orang("Ani", [90, 80])
ubah b :: Orang = a
tambah(b.nilai, 70)
b.nilai[0] <- 1
cetak(a)
cetak(b)
cetak(fib(20))
ulang 5 kali [
    hitung <- hitung + 1
    cocok hitung [ 2 ~> lanjut  4 ~> hentikan  _ ~> cetak("h=" + hitung) ]
]
ubah x :: Angka = 1
jika benar [ ubah x :: Angka = x + 1  cetak(x) ]
tetap d :: Desimal = 7
cetak(d / 2)
cetak(jarak(vektor2(0, 0), vektor2(3, 4)))
cetak(json_ambil("{\"a\":{\"b\":[1,\"du\\u0041\"]}}", "a.b.1"))
cetak(tulis_berkas("t.txt", "halo"))
cetak(baca_berkas("t.txt"))
cetak(hapus_berkas("t.txt"))
cetak(perintah_sistem("exit 3"))
