//! CLI Clase.
mod alat;
mod json;
mod kodegen;
mod kodegen_web;
mod lexer;
mod parser;
mod pemeriksa;
mod repl;

use kodegen::AsetWeb;
use parser::Program;
use pemeriksa::Pemeriksa;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

type R<T> = Result<T, String>;

const BANTUAN: &str = "pemakaian:
  clase                              mode interaktif
  clase jalan <berkas.cls|folder> [argumen...]
  clase bangun <berkas.cls|folder> [keluaran] [--grafis | --target web]
  clase docker <berkas.cls|folder>
  clase jaga <folder> [--ram 500] [argumen...]     jalankan, batasi RAM, nyalakan lagi bila mati
  clase apk <folder> [--nama N] [--ikon i.png] [--arg a]
  clase terbit <folder> [nama]                     terbitkan web ke GitHub Pages
  clase periksa <berkas.cls|folder>
  clase versi";

struct Proyek {
    program: Program,
    periksa: Pemeriksa,
    web: Vec<AsetWeb>,
    /// (rute, jalur asli)
    berkas_web: Vec<(String, PathBuf)>,
    nama: String,
    akar: PathBuf,
}

/// Pindai folder secara rekursif (folder hasil build dan tersembunyi dilewati).
fn pindai(dir: &Path, cls: &mut Vec<PathBuf>, web: &mut Vec<PathBuf>, dalam: u32) -> R<()> {
    let isi = std::fs::read_dir(dir).map_err(|e| format!("{}: {}", dir.display(), e))?;
    for x in isi.flatten() {
        let p = x.path();
        let nama = x.file_name().to_string_lossy().into_owned();
        let Ok(jenis) = x.file_type() else { continue };
        if nama.starts_with('.') {
            continue;
        }
        if jenis.is_dir() {
            if dalam < 16 && !["target", "node_modules", "dist-web", "docker-clase", "apk-clase"].contains(&nama.as_str()) {
                pindai(&p, cls, web, dalam + 1)?;
            }
            continue;
        }
        match p.extension().and_then(|e| e.to_str()) {
            Some("cls") => cls.push(p),
            Some("html" | "css" | "js") => web.push(p),
            _ => {}
        }
    }
    Ok(())
}

fn muat_proyek(masukan: &str) -> R<Proyek> {
    let jalur = Path::new(masukan);
    let mut program = parser::program_dasar()?;
    let mut sudah = HashSet::new();
    let mut berkas_web = Vec::new();
    let penuh = jalur.canonicalize().map_err(|e| format!("{}: {}", masukan, e))?;
    let akar;
    if penuh.is_dir() {
        akar = penuh.clone();
        let (mut cls, mut web) = (Vec::new(), Vec::new());
        pindai(jalur, &mut cls, &mut web, 0)?;
        // urutan tetap; utama.cls paling akhir agar melihat global berkas lain
        cls.sort_by_key(|p| (p.file_name().map_or(false, |n| n == "utama.cls"), p.clone()));
        web.sort();
        if cls.is_empty() {
            return Err(format!("tidak ada berkas .cls di {}", masukan));
        }
        for f in &cls {
            parser::muat(f, &mut program, &mut sudah)?;
        }
        for f in web {
            let rel = f.strip_prefix(jalur).unwrap_or(&f);
            let rute = rel.components().map(|c| format!("/{}", c.as_os_str().to_string_lossy())).collect::<String>();
            berkas_web.push((rute, f));
        }
    } else {
        akar = penuh.parent().unwrap_or(Path::new(".")).to_path_buf();
        parser::muat(jalur, &mut program, &mut sudah)?;
    }
    let mut web = Vec::new();
    for (rute, f) in &berkas_web {
        let isi = std::fs::read(f).map_err(|e| format!("{}: {}", f.display(), e))?;
        web.push(AsetWeb { rute: rute.clone(), isi });
    }
    let mut periksa = Pemeriksa::baru();
    periksa.periksa(&mut program)?;
    let nama = if penuh.is_dir() { penuh.file_name() } else { penuh.file_stem() }
        .map_or("program".into(), |n| n.to_string_lossy().into_owned());
    Ok(Proyek { program, periksa, web, berkas_web, nama, akar })
}

fn cari_cc() -> R<String> {
    if let Ok(c) = std::env::var("CC") {
        return Ok(c);
    }
    ["clang", "gcc", "cc", "tcc"]
        .iter()
        .find(|c| Command::new(c).arg("--version").output().is_ok())
        .map(|c| c.to_string())
        .ok_or_else(|| "kompiler C tidak ditemukan. Pasang clang atau gcc (Termux: pkg install clang)".into())
}

fn folder_sementara() -> R<PathBuf> {
    let unik = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_nanos());
    let d = std::env::temp_dir().join(format!("clase-{}-{}", std::process::id(), unik));
    std::fs::create_dir(&d).map_err(|e| format!("folder sementara: {}", e))?;
    Ok(d)
}

fn kompilasi(pr: &Proyek, keluaran: &Path, grafis: bool) -> R<()> {
    let cc = cari_cc()?;
    kompilasi_dengan(pr, keluaran, grafis, &cc, &[])
}

fn kompilasi_dengan(pr: &Proyek, keluaran: &Path, grafis: bool, cc: &str, tambahan: &[PathBuf]) -> R<()> {
    let _muat = alat::Muat::mulai("mengompilasi");
    let c = kodegen::hasilkan(&pr.program, &pr.periksa, &pr.web)?;
    let tmp = folder_sementara()?;
    let sumber = tmp.join("program.c");
    std::fs::write(&sumber, c).map_err(|e| e.to_string())?;
    let mut p = Command::new(cc);
    p.args(["-std=c99", "-Os", "-fwrapv", "-w", "-ffunction-sections", "-fdata-sections"]);
    if cfg!(target_os = "macos") {
        p.arg("-Wl,-dead_strip");
    } else {
        p.args(["-Wl,--gc-sections", "-s"]);
    }
    p.arg("-o").arg(keluaran).arg(&sumber).args(tambahan);
    if grafis {
        p.arg("-DCLASE_GRAFIS");
        match Command::new("sdl2-config").args(["--cflags", "--libs"]).output() {
            Ok(o) if o.status.success() => {
                p.args(String::from_utf8_lossy(&o.stdout).split_whitespace());
            }
            _ => {
                p.arg("-lSDL2");
            }
        }
    }
    if cfg!(windows) || cc.contains("mingw") {
        p.arg("-lws2_32");
    } else {
        p.arg("-lm");
    }
    let hasil = p.output().map_err(|e| format!("{}: {}", cc, e));
    let _ = std::fs::remove_dir_all(&tmp);
    let hasil = hasil?;
    if !hasil.status.success() {
        return Err(format!("kompiler C gagal:\n{}", String::from_utf8_lossy(&hasil.stderr)));
    }
    Ok(())
}

fn jalan(masukan: &str, arg: &[String]) -> R<i32> {
    let pr = muat_proyek(masukan)?;
    let tmp = folder_sementara()?;
    let exe = tmp.join(if cfg!(windows) { "program.exe" } else { "program" });
    let hasil = kompilasi(&pr, &exe, false).and_then(|_| {
        Command::new(&exe).args(arg).status().map_err(|e| e.to_string())
    });
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(hasil?.code().unwrap_or(1))
}

fn bangun_web(pr: &Proyek, keluaran: &Path) -> R<()> {
    let tulis = |p: PathBuf, isi: &[u8]| -> R<()> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(&p, isi).map_err(|e| format!("{}: {}", p.display(), e))
    };
    let js = kodegen_web::hasilkan(&pr.program, &pr.periksa)?;
    let mut ada_index = false;
    for a in &pr.web {
        let mut isi = a.isi.clone();
        if a.rute == "/index.html" {
            ada_index = true;
            let mut s = String::from_utf8_lossy(&isi).into_owned();
            let tag = "<script src=\"clase_app.js\"></script>\n";
            match s.rfind("</body>") {
                Some(i) => s.insert_str(i, tag),
                None => s.push_str(tag),
            }
            isi = s.into_bytes();
        }
        tulis(keluaran.join(a.rute.trim_start_matches('/')), &isi)?;
    }
    if !ada_index {
        let html = "<!doctype html>\n<html lang=\"id\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Clase</title></head>\n<body><p id=\"clase-muat\" style=\"text-align:center;font:18px system-ui\">Memuat...</p><script src=\"clase_app.js\"></script></body></html>\n";
        tulis(keluaran.join("index.html"), html.as_bytes())?;
    }
    tulis(keluaran.join("clase_app.js"), js.as_bytes())
}

fn docker(masukan: &str) -> R<()> {
    let pr = muat_proyek(masukan)?;
    let dir = pr.akar.join("docker-clase");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let c = kodegen::hasilkan(&pr.program, &pr.periksa, &pr.web)?;
    // dikompilasi di dalam Alpine (musl statis), jadi hasilnya sama dari host mana pun
    let df = "FROM alpine:3.20 AS bangun\nRUN apk add --no-cache gcc musl-dev\nCOPY program.c /src/\nRUN gcc -std=c99 -Os -s -static -fwrapv -w -o /app /src/program.c -lm\n\nFROM scratch\nCOPY --from=bangun /app /app\nENV CLASE_HOST=0.0.0.0\nENTRYPOINT [\"/app\"]\n";
    std::fs::write(dir.join("program.c"), c).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("Dockerfile"), df).map_err(|e| e.to_string())?;
    let label: String = pr.nama.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let label = format!("clase-{}", if label.is_empty() { "app" } else { &label });
    println!("Dockerfile dibuat di {}", dir.display());
    match Command::new("docker").args(["build", "-t", &label]).arg(&dir).status() {
        Ok(s) if s.success() => println!("image siap: docker run --rm -p 8080:8080 {}", label),
        Ok(_) => return Err("docker build gagal".into()),
        Err(_) => println!("docker tidak ditemukan; di mesin ber-Docker jalankan: docker build -t {} {}", label, dir.display()),
    }
    Ok(())
}

fn cli(a: &[String]) -> R<i32> {
    let perlu = || a.get(1).map(String::as_str).ok_or_else(|| BANTUAN.to_string());
    match a.first().map(String::as_str) {
        None => repl::mulai()?,
        Some("jalan") => return jalan(perlu()?, &a[2..]),
        Some("bangun") => {
            let masukan = perlu()?;
            let (mut grafis, mut web, mut keluaran) = (false, false, None);
            let mut sisa = a[2..].iter();
            while let Some(x) = sisa.next() {
                match x.as_str() {
                    "--grafis" => grafis = true,
                    "--target" if sisa.next().map(String::as_str) == Some("web") => web = true,
                    s if !s.starts_with('-') && keluaran.is_none() => keluaran = Some(PathBuf::from(s)),
                    s => return Err(format!("opsi tidak dikenal: {}\n{}", s, BANTUAN)),
                }
            }
            if web && grafis {
                return Err("--grafis tidak berlaku untuk --target web".into());
            }
            let pr = muat_proyek(masukan)?;
            let keluaran = keluaran.unwrap_or_else(|| {
                PathBuf::from(if web {
                    "dist-web".to_string()
                } else if cfg!(windows) {
                    format!("{}.exe", pr.nama)
                } else if Path::new(&pr.nama).is_dir() {
                    format!("{}.bin", pr.nama)
                } else {
                    pr.nama.clone()
                })
            });
            if web {
                // jangan menimpa berkas sumber
                if keluaran.canonicalize().map_or(false, |k| k == pr.akar || pr.berkas_web.iter().any(|b| b.1.canonicalize().map_or(false, |f| f.parent() == Some(k.as_path())))) {
                    return Err("folder keluaran web tidak boleh sama dengan folder sumber".into());
                }
                bangun_web(&pr, &keluaran)?;
            } else {
                kompilasi(&pr, &keluaran, grafis)?;
            }
            println!("selesai: {}", keluaran.display());
        }
        Some("docker") => docker(perlu()?)?,
        Some("jaga") => return alat::jaga(perlu()?, &a[2..]),
        Some("apk") => alat::apk(perlu()?, &a[2..])?,
        Some("exe") => alat::exe(perlu()?, &a[2..])?,
        Some("terbit") => alat::terbit(perlu()?, a.get(2).map(String::as_str))?,
        Some("periksa") => {
            muat_proyek(perlu()?)?;
            println!("tidak ada galat");
        }
        Some("versi" | "--version" | "-v") => println!("clase {}", env!("CARGO_PKG_VERSION")),
        Some("bantuan" | "--help" | "-h") => {
            println!("{}", BANTUAN);
            if !alat::di_hp() {
                println!("  clase exe <folder> [--ikon i.png]                buat .exe Windows");
            }
        }
        Some(_) => return Err(BANTUAN.to_string()),
    }
    Ok(0)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match cli(&a) {
        Ok(k) => std::process::exit(k),
        Err(e) => {
            if std::io::IsTerminal::is_terminal(&std::io::stderr()) {
                eprintln!("\x1b[31m{}\x1b[0m", e);
            } else {
                eprintln!("{}", e);
            }
            std::process::exit(1);
        }
    }
}
