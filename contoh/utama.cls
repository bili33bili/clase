// Server web + demo game.
//   clase jalan contoh          -> server di http://127.0.0.1:8080
//   clase jalan contoh game     -> permainan 2D
//   clase jalan contoh 3d       -> permainan 3D
ruang Utama
pakai "game_demo.cls"
pakai "game3d.cls"

tetap PORT :: Angka = 8080

jika argumen(1) == "game" [
    main_game()
] lain jika argumen(1) == "3d" [
    main_3d()
] lain [
    web_rute("/api/info", "{\"nama\":\"Clase\",\"versi\":1}", "application/json")
    cetak("Buka http://127.0.0.1:" + PORT)
    web_layani_folder(PORT)
]
