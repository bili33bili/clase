#!/usr/bin/env bash
# Uji menyeluruh. Pakai: CLASE=/jalur/clase bash uji/uji.sh   (GRAFIS=1 untuk SDL2)
set -u
CLASE="${CLASE:-clase}"
command -v "$CLASE" >/dev/null || { echo "clase tidak ditemukan: $CLASE"; exit 1; }
[[ "$CLASE" == */* ]] && CLASE="$(cd "$(dirname "$CLASE")" && pwd)/$(basename "$CLASE")"
akar="$(cd "$(dirname "$0")/.." && pwd)"
kerja="$(mktemp -d)"
server=""
trap '[[ -n "$server" ]] && kill "$server" 2>/dev/null; rm -rf "$kerja"' EXIT
cp -R "$akar/uji" "$akar/contoh" "$akar/aplikasi" "$kerja/"
cd "$kerja" || exit 1
gagal=0
lulus() { echo "LULUS $1"; }
tolak() { echo "GAGAL $1"; gagal=1; }
sama() { # nama, keluaran, harapan
    if [[ "$(printf '%s' "$2" | tr -d '\r')" == "$(tr -d '\r' < "$3")" ]]; then lulus "$1"; else tolak "$1"; printf '%s\n' "$2"; fi
}

sama "bahasa" "$("$CLASE" jalan uji/bahasa.cls 2>&1)" uji/bahasa.harapan
sama "pengumpul sampah" "$(CLASE_GC_KB=256 "$CLASE" jalan uji/memori.cls 2>&1)" uji/memori.harapan

printf 'tetap a :: Angka = 1\na <- 2\n' > salah.cls
if "$CLASE" periksa salah.cls >/dev/null 2>&1; then tolak "tetap tidak bisa diubah"; else lulus "tetap tidak bisa diubah"; fi

r="$(printf '1+2*3\njson_ambil("{\\"a\\":[5]}", "a.0")\nkeluar\n' | "$CLASE" | tr -d '\r')"
if [[ "$r" == "clase > 7"$'\n'"clase > 5"$'\n'"clase > " || "$r" == "clase > 7"$'\n'"clase > 5"$'\n'"clase >" ]]; then lulus "repl"; else tolak "repl"; printf '%q\n' "$r"; fi

r="$("$CLASE" jalan uji/tiga_dimensi.cls </dev/null 2>&1)"
if [[ "$r" == *"▀"* && "$r" == *"bingkai 4"* ]]; then lulus "3d terminal"; else tolak "3d terminal"; fi

"$CLASE" bangun contoh app.exe >/dev/null && lulus "bangun contoh" || tolak "bangun contoh"
./app.exe >server.log 2>&1 &
server=$!
ok=0
for _ in $(seq 30); do curl -sf -m 2 http://127.0.0.1:8080/api/info >/dev/null && { ok=1; break; }; sleep 1; done
for p in / /gaya.css /logika.js; do curl -sf -m 5 "http://127.0.0.1:8080$p" >/dev/null || ok=0; done
printf 'cetak(json_ambil(http_ambil("http://127.0.0.1:8080/api/info"), "nama"))\n' > klien.cls
[[ "$("$CLASE" jalan klien.cls | tr -d '\r')" == "Clase" ]] || ok=0
if (( ok )); then lulus "server & klien http"; else tolak "server & klien http"; cat server.log; fi
kill "$server" 2>/dev/null; server=""

if "$CLASE" bangun contoh web --target web >/dev/null && [[ -f web/index.html && -f web/clase_app.js ]]; then
    if ! command -v node >/dev/null || node --check web/clase_app.js; then lulus "target web"; else tolak "target web"; fi
else tolak "target web"; fi

r="$(printf '1\n(2+3)*4^2\n2\n0\n' | "$CLASE" jalan aplikasi/kalkulator 2>&1)"
if [[ "$r" == *"= 80.0"* ]]; then lulus "antarmuka kalkulator"; else tolak "antarmuka kalkulator"; printf '%s\n' "$r"; fi

sama "ai lokal, kamus, coba" "$("$CLASE" jalan uji/ai.cls 2>&1)" uji/ai.harapan

r="$(printf '1\nwarna kesukaan\n3\nbiru\n4\n2\n0\n' | "$CLASE" jalan aplikasi/ai 2>&1)"
if [[ "$r" == *"Sudah kuingat"* && "$(tail -n 6 <<<"$r")" == *"biru"* ]]; then lulus "aplikasi ai"; else tolak "aplikasi ai"; printf '%s\n' "$r"; fi

sama "method, ruang, latar" "$("$CLASE" jalan uji/lanjut.cls 2>&1)" uji/lanjut.harapan

if [[ "${GRAFIS:-0}" == 1 ]]; then
    if "$CLASE" bangun uji/tiga_dimensi.cls grafis.exe --grafis >/dev/null &&
       [[ "$(SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy ./grafis.exe 2>&1 | tr -d '\r')" == "bingkai 4" ]]; then
        lulus "grafis SDL2"
    else tolak "grafis SDL2"; fi
fi
exit $gagal
