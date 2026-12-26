//! Perkakas CLI: animasi muat, penjaga proses, APK, EXE, dan penerbitan web.
use crate::{bangun_web, cari_cc, kompilasi, kompilasi_dengan, muat_proyek, R};
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const IKON: &[u8] = include_bytes!("runtime/ikon.png");

/// Animasi muat di stderr; berhenti saat dibuang.
pub struct Muat(Arc<AtomicBool>, Option<std::thread::JoinHandle<()>>);

impl Muat {
    pub fn mulai(pesan: &'static str) -> Muat {
        let stop = Arc::new(AtomicBool::new(false));
        let s = stop.clone();
        let utas = std::io::stderr().is_terminal().then(|| {
            std::thread::spawn(move || {
                for c in ['|', '/', '-', '\\'].iter().cycle() {
                    if s.load(Ordering::Relaxed) {
                        break;
                    }
                    eprint!("\r\x1b[36m{} {}...\x1b[0m ", c, pesan);
                    std::thread::sleep(Duration::from_millis(90));
                }
                eprint!("\r\x1b[2K");
            })
        });
        Muat(stop, utas)
    }
}

impl Drop for Muat {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
        if let Some(u) = self.1.take() {
            let _ = u.join();
        }
    }
}

pub fn di_hp() -> bool {
    cfg!(target_os = "android") || std::env::var("PREFIX").map_or(false, |p| p.contains("com.termux"))
}

fn opsi<'a>(a: &'a [String], nama: &str) -> Option<&'a str> {
    a.iter().position(|x| x == nama).and_then(|i| a.get(i + 1)).map(String::as_str)
}

fn tanya(pesan: &str) -> String {
    eprint!("{}", pesan);
    let _ = std::io::stderr().flush();
    let mut s = String::new();
    let _ = std::io::stdin().lock().read_line(&mut s);
    s.trim().to_string()
}

fn ada(program: &str) -> bool {
    std::env::var_os("PATH").map_or(false, |p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

/// Pemilih berkas Android (perlu aplikasi Termux:API). Kosong = ikon bawaan.
fn pilih_gambar() -> R<String> {
    if tanya("Pilih ikon dari galeri? (y/T): ").to_lowercase() != "y" {
        return Ok(String::new());
    }
    let tujuan = std::env::temp_dir().join(format!("clase-ikon-{}.png", std::process::id()));
    let _ = std::fs::remove_file(&tujuan);
    Command::new("termux-storage-get").arg(&tujuan).status().map_err(|e| e.to_string())?;
    eprintln!("Pilih gambar PNG di layar...");
    for _ in 0..120 {
        std::thread::sleep(Duration::from_secs(1));
        if tujuan.metadata().map_or(false, |m| m.len() > 0) {
            std::thread::sleep(Duration::from_secs(1));
            return Ok(tujuan.to_string_lossy().into_owned());
        }
    }
    Err("tidak ada gambar yang dipilih".into())
}

/// Ikon PNG dari --ikon, dari pertanyaan, atau bawaan. Mengembalikan isi dan ukuran.
fn ikon(a: &[String]) -> R<(Vec<u8>, u32, u32)> {
    let jalur = match opsi(a, "--ikon") {
        Some(j) => j.to_string(),
        None if di_hp() && std::io::stdin().is_terminal() && ada("termux-storage-get") => pilih_gambar()?,
        None if std::io::stdin().is_terminal() => tanya("Unggah ikon: ketik jalur berkas PNG (Enter = ikon bawaan): "),
        None => String::new(),
    };
    let isi = if jalur.is_empty() {
        IKON.to_vec()
    } else {
        let j = jalur.trim_matches(|c| c == '"' || c == '\'');
        std::fs::read(j).map_err(|e| format!("ikon {}: {}", j, e))?
    };
    if isi.len() < 24 || !isi.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("ikon harus berupa berkas PNG".into());
    }
    let angka = |i: usize| u32::from_be_bytes([isi[i], isi[i + 1], isi[i + 2], isi[i + 3]]);
    let (l, t) = (angka(16), angka(20));
    Ok((isi, l, t))
}

/// Jalankan program, batasi RAM (RSS), nyalakan lagi bila mati tidak wajar.
pub fn jaga(masukan: &str, a: &[String]) -> R<i32> {
    let mut batas_mb: u64 = 500;
    let mut arg = Vec::new();
    let mut i = 0;
    while i < a.len() {
        if a[i] == "--ram" {
            batas_mb = a.get(i + 1).and_then(|x| x.parse().ok()).filter(|x| *x >= 8).ok_or("--ram butuh angka MB (minimal 8)")?;
            i += 1;
        } else {
            arg.push(a[i].clone());
        }
        i += 1;
    }
    let pr = muat_proyek(masukan)?;
    let exe = std::env::temp_dir().join(format!("clase-jaga-{}{}", std::process::id(), if cfg!(windows) { ".exe" } else { "" }));
    kompilasi(&pr, &exe, false)?;
    let ada_proc = Path::new("/proc/self/status").exists();
    if !ada_proc {
        eprintln!("catatan: batas RAM hanya berlaku di Linux/Termux; di sini hanya dinyalakan ulang");
    }
    let mut cepat_mati = 0;
    let hasil = loop {
        let mulai = Instant::now();
        let mut anak = Command::new(&exe).args(&arg).spawn().map_err(|e| e.to_string())?;
        let status = loop {
            if let Some(s) = anak.try_wait().map_err(|e| e.to_string())? {
                break s;
            }
            if ada_proc {
                let rss = std::fs::read_to_string(format!("/proc/{}/status", anak.id()))
                    .ok()
                    .and_then(|s| s.lines().find(|l| l.starts_with("VmRSS:"))?.split_whitespace().nth(1)?.parse::<u64>().ok())
                    .unwrap_or(0);
                if rss > batas_mb * 1024 {
                    eprintln!("\x1b[31m[jaga] RAM {} MB melewati batas {} MB, program dimatikan\x1b[0m", rss / 1024, batas_mb);
                    let _ = anak.kill();
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        if status.success() {
            break 0;
        }
        cepat_mati = if mulai.elapsed() < Duration::from_secs(5) { cepat_mati + 1 } else { 0 };
        if cepat_mati >= 5 {
            eprintln!("\x1b[31m[jaga] mati 5 kali beruntun, berhenti agar tidak berputar terus\x1b[0m");
            break status.code().unwrap_or(1);
        }
        eprintln!("\x1b[33m[jaga] program mati ({}), menyalakan lagi...\x1b[0m", status);
        std::thread::sleep(Duration::from_secs(1));
    };
    let _ = std::fs::remove_file(&exe);
    Ok(hasil)
}

fn tulis(p: &Path, isi: &[u8]) -> R<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(p, isi).map_err(|e| format!("{}: {}", p.display(), e))
}

const BANGUN_SH: &str = include_str!("runtime/bangun_apk.sh");
const ALUR_APK: &str = "name: Bangun APK\non: [push, workflow_dispatch]\njobs:\n  apk:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: bash bangun.sh\n      - uses: actions/upload-artifact@v4\n        with:\n          name: apk\n          path: app.apk\n";

pub fn apk(masukan: &str, a: &[String]) -> R<()> {
    let pr = muat_proyek(masukan)?;
    let nama = opsi(a, "--nama").unwrap_or(&pr.nama).to_string();
    let mut id: String = nama.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if id.is_empty() {
        id = "app".into();
    }
    let paket = format!("com.clase.a{}", id);
    let (gambar, _, _) = ikon(a)?;
    let dir = pr.akar.join("apk-clase");
    let _ = std::fs::remove_dir_all(&dir);
    let aset = dir.join("assets");
    bangun_web(&pr, &aset)?;
    if let Some(x) = opsi(a, "--arg") {
        let aman: String = x.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        let html = std::fs::read_to_string(aset.join("index.html")).map_err(|e| e.to_string())?;
        let tag = format!("<script>window.CLASE_ARG=[\"{}\"]</script>\n<script src=\"clase_app.js\"></script>", aman);
        tulis(&aset.join("index.html"), html.replace("<script src=\"clase_app.js\"></script>", &tag).as_bytes())?;
    }
    let label = nama.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;").replace('\'', "").replace('@', "").replace('\\', "");
    let manifest = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"{paket}\" android:versionCode=\"1\" android:versionName=\"1.0\">\n  <uses-sdk android:minSdkVersion=\"21\" android:targetSdkVersion=\"29\"/>\n  <uses-permission android:name=\"android.permission.INTERNET\"/>\n  <application android:label=\"{label}\" android:icon=\"@drawable/ikon\">\n    <activity android:name=\".MainActivity\" android:exported=\"true\" android:configChanges=\"orientation|screenSize|keyboardHidden\">\n      <intent-filter><action android:name=\"android.intent.action.MAIN\"/><category android:name=\"android.intent.category.LAUNCHER\"/></intent-filter>\n    </activity>\n  </application>\n</manifest>\n"
    );
    let jembatan = if a.iter().any(|x| x == "--izinkan-perintah") {
        eprintln!("\x1b[33mperingatan: APK ini bisa menjalankan perintah sistem (di dalam sandbox aplikasi)\x1b[0m");
        "        w.addJavascriptInterface(new Jembatan(), \"ClaseHP\");"
    } else {
        ""
    };
    let java = include_str!("runtime/MainActivity.java").replace("@PAKET@", &paket).replace("//@JEMBATAN", jembatan);
    tulis(&dir.join("AndroidManifest.xml"), manifest.as_bytes())?;
    tulis(&dir.join("src/MainActivity.java"), java.as_bytes())?;
    tulis(&dir.join("res/drawable/ikon.png"), &gambar)?;
    tulis(&dir.join("bangun.sh"), BANGUN_SH.as_bytes())?;
    tulis(&dir.join(".github/workflows/apk.yml"), ALUR_APK.as_bytes())?;
    println!("proyek APK: {}", dir.display());
    let status = Command::new("bash").arg("bangun.sh").current_dir(&dir).status();
    match status {
        Ok(s) if s.success() => println!("selesai: {}", dir.join("app.apk").display()),
        _ => return Err("APK belum jadi. Di Termux: pkg install aapt apksigner d8 openjdk-17\natau unggah folder apk-clase sebagai repo GitHub; Actions akan membuat APK-nya.".into()),
    }
    Ok(())
}

pub fn exe(masukan: &str, a: &[String]) -> R<()> {
    if di_hp() {
        return Err("pembuatan .exe tidak tersedia di HP; pakai `clase apk`, atau jalankan di PC".into());
    }
    let cc = if cfg!(windows) { cari_cc()? } else { "x86_64-w64-mingw32-gcc".to_string() };
    let windres = if cfg!(windows) { "windres" } else { "x86_64-w64-mingw32-windres" };
    if Command::new(&cc).arg("--version").output().is_err() {
        return Err("MinGW belum ada (Ubuntu: apt install gcc-mingw-w64-x86-64)".into());
    }
    let pr = muat_proyek(masukan)?;
    let (png, l, t) = ikon(a)?;
    if l > 256 || t > 256 || l == 0 || t == 0 {
        return Err(format!("ikon .exe maksimal 256x256 (punya Anda {}x{})", l, t));
    }
    // ICO berisi satu gambar PNG
    let mut ico = vec![0, 0, 1, 0, 1, 0, l as u8, t as u8, 0, 0, 1, 0, 32, 0];
    ico.extend((png.len() as u32).to_le_bytes());
    ico.extend(22u32.to_le_bytes());
    ico.extend(&png);
    let tmp = crate::folder_sementara()?;
    let hasil = (|| -> R<PathBuf> {
        tulis(&tmp.join("ikon.ico"), &ico)?;
        tulis(&tmp.join("res.rc"), b"1 ICON \"ikon.ico\"\n")?;
        let s = Command::new(windres).args(["res.rc", "-O", "coff", "-o", "res.o"]).current_dir(&tmp).status().map_err(|e| format!("{}: {}", windres, e))?;
        if !s.success() {
            return Err("windres gagal".into());
        }
        let keluar = PathBuf::from(format!("{}.exe", pr.nama));
        kompilasi_dengan(&pr, &keluar, false, &cc, &[tmp.join("res.o")])?;
        Ok(keluar)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    println!("selesai: {}", hasil?.display());
    Ok(())
}

fn keluaran(program: &str, arg: &[&str], dir: &Path) -> R<String> {
    let o = Command::new(program).args(arg).current_dir(dir).output().map_err(|e| format!("{}: {}", program, e))?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
    } else {
        Err(format!("{} {} gagal: {}", program, arg.join(" "), String::from_utf8_lossy(&o.stderr).trim()))
    }
}

/// Terbitkan bundel web ke GitHub Pages memakai `gh`.
pub fn terbit(masukan: &str, nama: Option<&str>) -> R<()> {
    let pr = muat_proyek(masukan)?;
    let titik = Path::new(".");
    let pengguna = keluaran("gh", &["api", "user", "--jq", ".login"], titik)
        .map_err(|_| "masuk dulu sekali saja: pasang GitHub CLI (Termux: pkg install gh git) lalu `gh auth login`".to_string())?;
    let mut nama = nama.map(String::from);
    let (nama, sudah_ada) = loop {
        let n = match nama.take() {
            Some(n) => n,
            None if std::io::stdin().is_terminal() => tanya("Nama situs (huruf, angka, tanda -): "),
            None => return Err("sebutkan nama: clase terbit <folder> <nama>".into()),
        };
        if n.is_empty() || n.len() > 100 || n.starts_with('-') || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            eprintln!("\x1b[31mnama hanya boleh huruf, angka, dan - (maks 100)\x1b[0m");
            if !std::io::stdin().is_terminal() {
                return Err("nama tidak valid".into());
            }
            continue;
        }
        let repo = format!("{}/{}", pengguna, n);
        if keluaran("gh", &["repo", "view", &repo], titik).is_err() {
            break (n, false);
        }
        // boleh diperbarui hanya bila memang terbitan Clase
        if keluaran("gh", &["api", &format!("repos/{}/contents/.clase-terbit", repo)], titik).is_ok() {
            break (n, true);
        }
        eprintln!("\x1b[31mnama '{}' sudah dipakai repo lain di akun Anda, pilih nama lain\x1b[0m", n);
        if !std::io::stdin().is_terminal() {
            return Err("nama sudah dipakai".into());
        }
    };
    let tmp = crate::folder_sementara()?;
    let hasil = (|| -> R<()> {
        let repo = format!("{}/{}", pengguna, nama);
        let situs = tmp.join("situs");
        if sudah_ada {
            keluaran("gh", &["repo", "clone", &repo, "situs"], &tmp)?;
        } else {
            std::fs::create_dir(&situs).map_err(|e| e.to_string())?;
            keluaran("git", &["init", "-q", "-b", "main"], &situs)?;
        }
        bangun_web(&pr, &situs)?;
        tulis(&situs.join(".clase-terbit"), b"clase\n")?;
        tulis(&situs.join(".nojekyll"), b"")?;
        let _muat = Muat::mulai("menerbitkan");
        keluaran("git", &["add", "-A"], &situs)?;
        keluaran("git", &["-c", "user.name=clase", "-c", "user.email=clase@localhost", "commit", "-q", "--allow-empty", "-m", "terbit"], &situs)?;
        if sudah_ada {
            keluaran("git", &["push", "-q"], &situs)?;
        } else {
            keluaran("gh", &["repo", "create", &nama, "--public", "--source", ".", "--push"], &situs)?;
            keluaran("gh", &["api", "-X", "POST", &format!("repos/{}/pages", repo), "-f", "source[branch]=main", "-f", "source[path]=/"], &situs)?;
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    hasil?;
    println!("terbit: https://{}.github.io/{}/  (aktif dalam beberapa menit)", pengguna.to_lowercase(), nama);
    Ok(())
}
