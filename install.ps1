# Pemasang Windows. Perlu Rust (rustup) dan gcc/clang (mis. MinGW-w64) di PATH.
#   irm https://raw.githubusercontent.com/bili33bili/clase/main/install.ps1 | iex
$ErrorActionPreference = "Stop"
foreach ($a in "cargo", "git") {
    if (-not (Get-Command $a -ErrorAction SilentlyContinue)) { throw "$a belum terpasang" }
}
$bangun = Join-Path $env:TEMP ("clase-build-" + [guid]::NewGuid())
$tujuan = Join-Path $env:LOCALAPPDATA "clase"
try {
    if ($env:CLASE_SUMBER) {
        Copy-Item $env:CLASE_SUMBER $bangun -Recurse
    } else {
        git clone --depth 1 https://github.com/bili33bili/clase "$bangun"
        if ($LASTEXITCODE) { throw "gagal mengunduh" }
    }
    cargo build --release --manifest-path "$bangun\Cargo.toml"
    if ($LASTEXITCODE) { throw "gagal mengompilasi" }
    New-Item -ItemType Directory -Force "$tujuan\bin", "$tujuan\share\clase" | Out-Null
    Copy-Item "$bangun\target\release\clase.exe" "$tujuan\bin\" -Force
    Copy-Item "$bangun\pustaka\*", "$bangun\contoh" "$tujuan\share\clase\" -Recurse -Force
    $path = [Environment]::GetEnvironmentVariable("Path", "User")
    if (($path -split ";") -notcontains "$tujuan\bin") {
        [Environment]::SetEnvironmentVariable("Path", "$path;$tujuan\bin", "User")
    }
    Write-Host "Selesai. Buka terminal baru lalu ketik: clase"
} finally {
    Remove-Item -Recurse -Force $bangun -ErrorAction SilentlyContinue
}
