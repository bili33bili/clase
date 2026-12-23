// Server web + demo game.
//   clase jalan contoh          -> server di http://127.0.0.1:8080
//   clase jalan contoh game     -> permainan di terminal
ruang Utama
pakai "game_demo.cls"

tetap PORT :: Angka = 8080

jika argumen(1) == "game" [
    main_game()
] lain [
    web_rute("/api/info", "{\"nama\":\"Clase\",\"versi\":1}", "application/json")
    cetak("Buka http://127.0.0.1:" + PORT)
    web_layani_folder(PORT)
]
