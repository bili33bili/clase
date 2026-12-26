// Pustaka dasar Clase: otomatis tersedia di semua program.
ruang Dasar

bentuk Vektor2 [ x :: Desimal, y :: Desimal ]
bentuk Vektor3 [ x :: Desimal, y :: Desimal, z :: Desimal ]

fungsi vektor2(x :: Desimal, y :: Desimal) -> Vektor2 [ kembali Vektor2(x, y) ]
fungsi vektor3(x :: Desimal, y :: Desimal, z :: Desimal) -> Vektor3 [ kembali Vektor3(x, y, z) ]

fungsi vektor2_tambah(a :: Vektor2, b :: Vektor2) -> Vektor2 [ kembali Vektor2(a.x + b.x, a.y + b.y) ]
fungsi vektor2_skala(a :: Vektor2, s :: Desimal) -> Vektor2 [ kembali Vektor2(a.x * s, a.y * s) ]

fungsi jarak(a :: Vektor2, b :: Vektor2) -> Desimal [
    tetap dx :: Desimal = a.x - b.x
    tetap dy :: Desimal = a.y - b.y
    kembali akar(dx * dx + dy * dy)
]

fungsi jarak3(a :: Vektor3, b :: Vektor3) -> Desimal [
    tetap dx :: Desimal = a.x - b.x
    tetap dy :: Desimal = a.y - b.y
    tetap dz :: Desimal = a.z - b.z
    kembali akar(dx * dx + dy * dy + dz * dz)
]

fungsi tabrakan_kotak(x1 :: Desimal, y1 :: Desimal, l1 :: Desimal, t1 :: Desimal, x2 :: Desimal, y2 :: Desimal, l2 :: Desimal, t2 :: Desimal) -> Logika [
    kembali x1 < x2 + l2 dan x1 + l1 > x2 dan y1 < y2 + t2 dan y1 + t1 > y2
]

// ---------- bangun 3D ----------
fungsi segitiga3(a :: Vektor3, b :: Vektor3, c :: Vektor3, warna :: Angka) [
    segitiga3d(a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z, warna)
]

fungsi segiempat3d(a :: Vektor3, b :: Vektor3, c :: Vektor3, d :: Vektor3, warna :: Angka) [
    segitiga3(a, b, c, warna)
    segitiga3(a, c, d, warna)
]

// titik sudut relatif terhadap pusat, diputar pada sumbu tegak
fungsi titik_putar(pusat :: Vektor3, x :: Desimal, y :: Desimal, z :: Desimal, sudut :: Desimal) -> Vektor3 [
    tetap s :: Desimal = sinus(sudut)
    tetap c :: Desimal = kosinus(sudut)
    kembali Vektor3(pusat.x + x * c + z * s, pusat.y + y, pusat.z - x * s + z * c)
]

fungsi kubus3d(pusat :: Vektor3, ukuran :: Desimal, sudut :: Desimal, warna :: Angka) [
    tetap h :: Desimal = ukuran / 2.0
    tetap n :: Desimal = 0.0 - h
    tetap a :: Vektor3 = titik_putar(pusat, n, n, n, sudut)
    tetap b :: Vektor3 = titik_putar(pusat, h, n, n, sudut)
    tetap c :: Vektor3 = titik_putar(pusat, h, h, n, sudut)
    tetap d :: Vektor3 = titik_putar(pusat, n, h, n, sudut)
    tetap e :: Vektor3 = titik_putar(pusat, n, n, h, sudut)
    tetap f :: Vektor3 = titik_putar(pusat, h, n, h, sudut)
    tetap g :: Vektor3 = titik_putar(pusat, h, h, h, sudut)
    tetap i :: Vektor3 = titik_putar(pusat, n, h, h, sudut)
    segiempat3d(a, b, c, d, warna)
    segiempat3d(f, e, i, g, warna)
    segiempat3d(e, a, d, i, warna)
    segiempat3d(b, f, g, c, warna)
    segiempat3d(d, c, g, i, warna)
    segiempat3d(e, f, b, a, warna)
]

fungsi piramida3d(pusat :: Vektor3, ukuran :: Desimal, sudut :: Desimal, warna :: Angka) [
    tetap h :: Desimal = ukuran / 2.0
    tetap n :: Desimal = 0.0 - h
    tetap a :: Vektor3 = titik_putar(pusat, n, n, n, sudut)
    tetap b :: Vektor3 = titik_putar(pusat, h, n, n, sudut)
    tetap c :: Vektor3 = titik_putar(pusat, h, n, h, sudut)
    tetap d :: Vektor3 = titik_putar(pusat, n, n, h, sudut)
    tetap p :: Vektor3 = titik_putar(pusat, 0.0, h, 0.0, sudut)
    segiempat3d(a, b, c, d, warna)
    segitiga3(a, b, p, warna)
    segitiga3(b, c, p, warna)
    segitiga3(c, d, p, warna)
    segitiga3(d, a, p, warna)
]

fungsi segiempat3d_tekstur(a :: Vektor3, b :: Vektor3, c :: Vektor3, d :: Vektor3, gambar :: Biner) [
    segitiga3d_tekstur(a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z, 0.0, 0.999, 0.999, 0.999, 0.999, 0.0, gambar)
    segitiga3d_tekstur(a.x, a.y, a.z, c.x, c.y, c.z, d.x, d.y, d.z, 0.0, 0.999, 0.999, 0.0, 0.0, 0.0, gambar)
]
fungsi kubus3d_tekstur(pusat :: Vektor3, ukuran :: Desimal, sudut :: Desimal, gambar :: Biner) [
    tetap h :: Desimal = ukuran / 2.0
    tetap n :: Desimal = 0.0 - h
    tetap a :: Vektor3 = titik_putar(pusat, n, n, n, sudut)
    tetap b :: Vektor3 = titik_putar(pusat, h, n, n, sudut)
    tetap c :: Vektor3 = titik_putar(pusat, h, h, n, sudut)
    tetap d :: Vektor3 = titik_putar(pusat, n, h, n, sudut)
    tetap e :: Vektor3 = titik_putar(pusat, n, n, h, sudut)
    tetap f :: Vektor3 = titik_putar(pusat, h, n, h, sudut)
    tetap g :: Vektor3 = titik_putar(pusat, h, h, h, sudut)
    tetap i :: Vektor3 = titik_putar(pusat, n, h, h, sudut)
    segiempat3d_tekstur(a, b, c, d, gambar)
    segiempat3d_tekstur(f, e, i, g, gambar)
    segiempat3d_tekstur(e, a, d, i, gambar)
    segiempat3d_tekstur(b, f, g, c, gambar)
    segiempat3d_tekstur(d, c, g, i, gambar)
    segiempat3d_tekstur(e, f, b, a, gambar)
]

// lantai kotak-kotak, petak x petak, berpusat di titik asal
fungsi lantai3d(tinggi :: Desimal, sisi :: Desimal, petak :: Angka, warna1 :: Angka, warna2 :: Angka) [
    tetap awal :: Desimal = 0.0 - sisi * desimal(petak) / 2.0
    ubah i :: Angka = 0
    ulang petak kali [
        ubah j :: Angka = 0
        ulang petak kali [
            tetap x :: Desimal = awal + desimal(i) * sisi
            tetap z :: Desimal = awal + desimal(j) * sisi
            ubah warna :: Angka = warna1
            jika (i + j) % 2 == 1 [ warna <- warna2 ]
            segiempat3d(Vektor3(x, tinggi, z), Vektor3(x + sisi, tinggi, z), Vektor3(x + sisi, tinggi, z + sisi), Vektor3(x, tinggi, z + sisi), warna)
            j <- j + 1
        ]
        i <- i + 1
    ]
]

// ---------- bantuan umum ----------
fungsi maks(a :: Desimal, b :: Desimal) -> Desimal [ jika a > b [ kembali a ] kembali b ]
fungsi minimum(a :: Desimal, b :: Desimal) -> Desimal [ jika a < b [ kembali a ] kembali b ]

fungsi gabung(daftar :: Daftar[Teks], pemisah :: Teks) -> Teks [
    ubah hasil :: Teks = ""
    ubah i :: Angka = 0
    ulang selama i < panjang(daftar) [
        jika i > 0 [ hasil <- hasil + pemisah ]
        hasil <- hasil + daftar[i]
        i <- i + 1
    ]
    kembali hasil
]

// tulis lalu jalankan program Clase baru (mis. hasil buatan skrip atau AI)
fungsi jalankan_clase(kode :: Teks) -> Angka [
    jika bukan tulis_berkas("_buatan.cls", kode) [ kembali 1 ]
    kembali perintah_sistem("clase jalan _buatan.cls")
]

// ---------- kamus (kunci Teks -> nilai Teks) ----------
bentuk Kamus [ kunci :: Daftar[Teks], nilai :: Daftar[Teks] ]
fungsi kamus_baru() -> Kamus [ kembali Kamus([], []) ]
fungsi kamus_posisi(k :: Kamus, kunci :: Teks) -> Angka [
    ubah i :: Angka = 0
    ulang selama i < panjang(k.kunci) [
        jika k.kunci[i] == kunci [ kembali i ]
        i <- i + 1
    ]
    kembali -1
]
fungsi kamus_ada(k :: Kamus, kunci :: Teks) -> Logika [ kembali kamus_posisi(k, kunci) >= 0 ]
fungsi kamus_ambil(k :: Kamus, kunci :: Teks) -> Teks [
    tetap i :: Angka = kamus_posisi(k, kunci)
    jika i < 0 [ kembali "" ]
    kembali k.nilai[i]
]
fungsi kamus_isi(k :: Kamus, kunci :: Teks, nilai :: Teks) -> Kamus [
    ubah baru :: Kamus = k
    tetap i :: Angka = kamus_posisi(k, kunci)
    jika i < 0 [
        tambah(baru.kunci, kunci)
        tambah(baru.nilai, nilai)
    ] lain [ baru.nilai[i] <- nilai ]
    kembali baru
]

// ---------- AI lokal 1: jaringan saraf (satu lapisan tersembunyi) ----------
bentuk Jaringan [ masuk :: Angka, tengah :: Angka, keluar :: Angka, bobot1 :: Daftar[Desimal], bobot2 :: Daftar[Desimal] ]

fungsi bobot_acak(n :: Angka) -> Daftar[Desimal] [
    ubah b :: Daftar[Desimal] = []
    ulang n kali [ tambah(b, desimal(acak_angka(-1000, 1000)) / 1000.0) ]
    kembali b
]
fungsi jaringan_baru(masuk :: Angka, tengah :: Angka, keluar :: Angka) -> Jaringan [
    kembali Jaringan(masuk, tengah, keluar, bobot_acak(tengah * (masuk + 1)), bobot_acak(keluar * (tengah + 1)))
]
fungsi lapisan(bobot :: Daftar[Desimal], x :: Daftar[Desimal], n :: Angka) -> Daftar[Desimal] [
    ubah hasil :: Daftar[Desimal] = []
    tetap lebar :: Angka = panjang(x) + 1
    ubah i :: Angka = 0
    ulang n kali [
        ubah jumlah :: Desimal = bobot[i * lebar + lebar - 1]
        ubah j :: Angka = 0
        ulang panjang(x) kali [
            jumlah <- jumlah + bobot[i * lebar + j] * x[j]
            j <- j + 1
        ]
        tambah(hasil, 1.0 / (1.0 + pangkat(2.718281828459045, 0.0 - jumlah)))
        i <- i + 1
    ]
    kembali hasil
]
fungsi jaringan_tebak(j :: Jaringan, x :: Daftar[Desimal]) -> Daftar[Desimal] [
    jika panjang(x) != j.masuk [ lempar("jumlah masukan jaringan tidak sesuai") ]
    kembali lapisan(j.bobot2, lapisan(j.bobot1, x, j.tengah), j.keluar)
]
// satu langkah belajar (backpropagation); hasilnya jaringan baru
fungsi jaringan_latih(j :: Jaringan, x :: Daftar[Desimal], target :: Daftar[Desimal], laju :: Desimal) -> Jaringan [
    jika panjang(x) != j.masuk atau panjang(target) != j.keluar [ lempar("ukuran data latih tidak sesuai") ]
    tetap t :: Daftar[Desimal] = lapisan(j.bobot1, x, j.tengah)
    tetap y :: Daftar[Desimal] = lapisan(j.bobot2, t, j.keluar)
    ubah b1 :: Daftar[Desimal] = j.bobot1
    ubah b2 :: Daftar[Desimal] = j.bobot2
    ubah salah_k :: Daftar[Desimal] = []
    ubah k :: Angka = 0
    ulang j.keluar kali [
        tambah(salah_k, (target[k] - y[k]) * y[k] * (1.0 - y[k]))
        k <- k + 1
    ]
    ubah h :: Angka = 0
    ulang j.tengah kali [
        ubah s :: Desimal = 0.0
        k <- 0
        ulang j.keluar kali [
            tetap p :: Angka = k * (j.tengah + 1) + h
            s <- s + salah_k[k] * j.bobot2[p]
            b2[p] <- b2[p] + laju * salah_k[k] * t[h]
            k <- k + 1
        ]
        tetap salah_h :: Desimal = s * t[h] * (1.0 - t[h])
        ubah m :: Angka = 0
        ulang j.masuk kali [
            tetap p :: Angka = h * (j.masuk + 1) + m
            b1[p] <- b1[p] + laju * salah_h * x[m]
            m <- m + 1
        ]
        tetap q :: Angka = h * (j.masuk + 1) + j.masuk
        b1[q] <- b1[q] + laju * salah_h
        h <- h + 1
    ]
    k <- 0
    ulang j.keluar kali [
        tetap q :: Angka = k * (j.tengah + 1) + j.tengah
        b2[q] <- b2[q] + laju * salah_k[k]
        k <- k + 1
    ]
    kembali Jaringan(j.masuk, j.tengah, j.keluar, b1, b2)
]
fungsi angka_ke_teks(d :: Daftar[Desimal]) -> Teks [
    ubah t :: Daftar[Teks] = []
    ubah i :: Angka = 0
    ulang panjang(d) kali [
        tambah(t, teks(d[i]))
        i <- i + 1
    ]
    kembali gabung(t, " ")
]
fungsi teks_ke_angka(s :: Teks) -> Daftar[Desimal] [
    tetap t :: Daftar[Teks] = pisah(s, " ")
    ubah d :: Daftar[Desimal] = []
    ubah i :: Angka = 0
    ulang panjang(t) kali [
        tambah(d, desimal(t[i]))
        i <- i + 1
    ]
    kembali d
]
fungsi jaringan_ke_teks(j :: Jaringan) -> Teks [
    kembali "" + j.masuk + " " + j.tengah + " " + j.keluar + "\n" + angka_ke_teks(j.bobot1) + "\n" + angka_ke_teks(j.bobot2)
]
fungsi jaringan_dari_teks(s :: Teks) -> Jaringan [
    tetap b :: Daftar[Teks] = pisah(s, "\n")
    jika panjang(b) < 3 [ lempar("data jaringan rusak") ]
    tetap u :: Daftar[Teks] = pisah(b[0], " ")
    kembali Jaringan(angka(u[0]), angka(u[1]), angka(u[2]), teks_ke_angka(b[1]), teks_ke_angka(b[2]))
]

// ---------- AI lokal 2: bot tanya-jawab yang diajari ----------
bentuk Bot [ tanya :: Daftar[Teks], jawab :: Daftar[Teks] ]
fungsi bot_baru() -> Bot [ kembali Bot([], []) ]
fungsi rapikan(s :: Teks) -> Teks [
    kembali ganti(ganti(ganti(huruf_kecil(s), "?", ""), "!", ""), "\t", " ")
]
fungsi bot_ajar(b :: Bot, tanya :: Teks, jawab :: Teks) -> Bot [
    ubah baru :: Bot = b
    tambah(baru.tanya, rapikan(tanya))
    tambah(baru.jawab, ganti(ganti(jawab, "\n", " "), "\t", " "))
    kembali baru
]
// bagian kata yang sama (0.0 sampai 1.0)
fungsi kemiripan(a :: Teks, b :: Teks) -> Desimal [
    tetap x :: Daftar[Teks] = pisah(a, " ")
    tetap y :: Daftar[Teks] = pisah(b, " ")
    ubah sama :: Angka = 0
    ubah i :: Angka = 0
    ulang panjang(x) kali [
        ubah j :: Angka = 0
        ulang selama j < panjang(y) [
            jika x[i] == y[j] [
                sama <- sama + 1
                hentikan
            ]
            j <- j + 1
        ]
        i <- i + 1
    ]
    kembali desimal(2 * sama) / desimal(panjang(x) + panjang(y))
]
fungsi bot_jawab(b :: Bot, tanya :: Teks) -> Teks [
    tetap t :: Teks = rapikan(tanya)
    ubah terbaik :: Desimal = 0.29
    ubah hasil :: Teks = ""
    ubah i :: Angka = 0
    ulang panjang(b.tanya) kali [
        tetap n :: Desimal = kemiripan(t, b.tanya[i])
        jika n >= terbaik [
            terbaik <- n
            hasil <- b.jawab[i]
        ]
        i <- i + 1
    ]
    kembali hasil
]
fungsi bot_ke_teks(b :: Bot) -> Teks [
    ubah s :: Teks = ""
    ubah i :: Angka = 0
    ulang panjang(b.tanya) kali [
        s <- s + b.tanya[i] + "\t" + b.jawab[i] + "\n"
        i <- i + 1
    ]
    kembali s
]
fungsi bot_dari_teks(s :: Teks) -> Bot [
    ubah b :: Bot = bot_baru()
    tetap baris :: Daftar[Teks] = pisah(s, "\n")
    ubah i :: Angka = 0
    ulang panjang(baris) kali [
        tetap p :: Daftar[Teks] = pisah(baris[i], "\t")
        jika panjang(p) == 2 [ b <- bot_ajar(b, p[0], p[1]) ]
        i <- i + 1
    ]
    kembali b
]
