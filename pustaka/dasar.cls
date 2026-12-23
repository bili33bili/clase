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
