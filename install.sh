#!/usr/bin/env bash
# Pemasang Clase: curl -sSL https://raw.githubusercontent.com/bili33bili/clase/main/install.sh | bash
# Seluruh isi dibungkus fungsi agar unduhan yang terpotong tidak dijalankan.
set -euo pipefail

pasang_clase() {
    local repo="https://github.com/bili33bili/clase"
    local termux=0 bin share bangun sumber
    if [[ "${PREFIX:-}" == *com.termux* ]]; then termux=1; fi

    if (( termux )); then
        bin="$PREFIX/bin"; share="$PREFIX/share/clase"
        if ! command -v cargo >/dev/null || ! command -v clang >/dev/null; then
            echo "==> Memasang rust dan clang..."
            # </dev/null: jangan sampai pkg memakan sisa skrip dari pipa
            pkg update -y </dev/null
            pkg install -y rust rust-std-aarch64-linux-android clang git </dev/null \
                || pkg install -y rust clang git </dev/null
        fi
        mkdir -p "${TMPDIR:-$PREFIX/tmp}"
        bangun="${TMPDIR:-$PREFIX/tmp}/clase-build"
        rm -rf "$bangun"; mkdir -p "$bangun"
    else
        bin="/usr/local/bin"; share="/usr/local/share/clase"
        command -v cargo >/dev/null || [[ ! -f "$HOME/.cargo/env" ]] || . "$HOME/.cargo/env"
        command -v cargo >/dev/null || { echo "cargo belum ada. Pasang Rust dulu: https://rustup.rs" >&2; exit 1; }
        command -v cc >/dev/null || command -v clang >/dev/null || command -v gcc >/dev/null \
            || { echo "Kompiler C belum ada (pasang clang atau gcc)." >&2; exit 1; }
        bangun="$(mktemp -d /tmp/clase-build.XXXXXX)"
    fi
    # shellcheck disable=SC2064
    trap "rm -rf '$bangun'" EXIT
    sumber="$bangun/sumber"

    if [[ -n "${CLASE_SUMBER:-}" ]]; then
        cp -R "$CLASE_SUMBER" "$sumber"
    else
        echo "==> Mengunduh sumber..."
        if command -v git >/dev/null; then
            git clone --depth 1 "$repo" "$sumber" </dev/null
        else
            mkdir -p "$sumber"
            curl -fsSL "$repo/archive/refs/heads/main.tar.gz" | tar -xz -C "$sumber" --strip-components=1
        fi
    fi

    echo "==> Mengompilasi..."
    CARGO_TARGET_DIR="$bangun/target" cargo build --release --offline --manifest-path "$sumber/Cargo.toml" </dev/null

    local sudo_=""
    if (( ! termux )) && [[ $EUID -ne 0 ]] && { [[ ! -w "$bin" ]] || [[ ! -w "$(dirname "$share")" ]]; }; then
        sudo_="sudo"
    fi
    echo "==> Memasang ke $bin/clase"
    $sudo_ mkdir -p "$bin" "$share"
    $sudo_ cp "$bangun/target/release/clase" "$bin/clase"
    $sudo_ chmod 755 "$bin/clase"
    $sudo_ cp -R "$sumber/pustaka/." "$sumber/contoh" "$share/"
    echo "==> Selesai. Ketik: clase"
}

pasang_clase
