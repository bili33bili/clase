//! Mode interaktif `clase > `: evaluator langsung (tanpa kompiler C).
use crate::parser::*;
use crate::pemeriksa::Pemeriksa;
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::Path;
use std::process::Command;

#[derive(Clone)]
enum Nilai {
    Angka(i64),
    Desimal(f64),
    Teks(String),
    Logika(bool),
    Biner(Vec<u8>),
    Daftar(Vec<Nilai>),
    Bentuk(String, Vec<(String, Nilai)>),
    Kosong,
}
use Nilai as N;

impl std::fmt::Display for Nilai {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            N::Angka(n) => write!(f, "{}", n),
            N::Desimal(d) => {
                if d.fract() == 0.0 && d.abs() < 1e10 {
                    write!(f, "{:.1}", d)
                } else {
                    write!(f, "{}", format!("{:.9e}", d).parse::<f64>().unwrap_or(*d))
                }
            }
            N::Teks(s) => f.write_str(s),
            N::Logika(b) => f.write_str(if *b { "benar" } else { "salah" }),
            N::Biner(b) => write!(f, "<Biner {} byte>", b.len()),
            N::Daftar(v) => {
                f.write_str("[")?;
                for (i, x) in v.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    match x {
                        N::Teks(s) => write!(f, "\"{}\"", s)?,
                        x => write!(f, "{}", x)?,
                    }
                }
                f.write_str("]")
            }
            N::Bentuk(n, v) => {
                write!(f, "{}(", n)?;
                for (i, (k, x)) in v.iter().enumerate() {
                    write!(f, "{}{}: {}", if i > 0 { ", " } else { "" }, k, x)?;
                }
                f.write_str(")")
            }
            N::Kosong => Ok(()),
        }
    }
}

enum Alur {
    Biasa,
    Henti,
    Lanjut,
    Kembali(Nilai),
}

type R<T> = Result<T, String>;

#[derive(Default)]
struct Mesin {
    global: HashMap<String, Nilai>,
    lokal: Vec<HashMap<String, Nilai>>,
    fungsi: HashMap<String, Fungsi>,
    bentuk: HashMap<String, Vec<String>>,
    dalam: u32,
    acak: u64,
}

fn shell(c: &str) -> Command {
    let mut p = if cfg!(windows) { Command::new("cmd") } else { Command::new("sh") };
    p.arg(if cfg!(windows) { "/C" } else { "-c" }).arg(c);
    p
}

/// REPL memakai program `curl` untuk HTTP.
fn http(url: &str, isi: Option<&str>) -> String {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return String::new();
    }
    let mut p = Command::new("curl");
    p.args(["-sSL", "--max-time", "30"]);
    if let Some(i) = isi {
        p.args(["-H", "Content-Type: application/json", "--data-raw", i]);
    }
    p.arg("--").arg(url).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

impl Mesin {
    fn slot(&mut self, n: &str) -> Option<&mut Nilai> {
        for c in self.lokal.iter_mut().rev() {
            if let Some(v) = c.get_mut(n) {
                return Some(v);
            }
        }
        self.global.get_mut(n)
    }

    fn tempat(&mut self, e: &Expr) -> R<&mut Nilai> {
        match &e.k {
            E::Nama(n) => self.slot(n).ok_or_else(|| e.pos.galat(format!("'{}' belum bernilai", n))),
            E::Indeks(a, i) => {
                let i = self.angka(i)?;
                match self.tempat(a)? {
                    N::Daftar(v) => v.get_mut(i as usize).ok_or_else(|| e.pos.galat("indeks di luar jangkauan daftar")),
                    _ => Err(e.pos.galat("bukan daftar")),
                }
            }
            E::Bidang(a, f) => match self.tempat(a)? {
                N::Bentuk(_, v) => v.iter_mut().find(|x| x.0 == *f).map(|x| &mut x.1).ok_or_else(|| e.pos.galat("bidang tidak ada")),
                _ => Err(e.pos.galat("bukan bentuk")),
            },
            _ => Err(e.pos.galat("tidak bisa diubah")),
        }
    }

    fn angka(&mut self, e: &Expr) -> R<i64> {
        match self.nilai(e)? {
            N::Angka(n) => Ok(n),
            _ => Err(e.pos.galat("diharapkan Angka")),
        }
    }
    fn logika(&mut self, e: &Expr) -> R<bool> {
        Ok(matches!(self.nilai(e)?, N::Logika(true)))
    }

    fn nilai(&mut self, e: &Expr) -> R<Nilai> {
        Ok(match &e.k {
            E::Angka(n) => N::Angka(*n),
            E::Desimal(n) => N::Desimal(*n),
            E::Teks(s) => N::Teks(s.clone()),
            E::Logika(b) => N::Logika(*b),
            E::Nama(n) => self.slot(n).map(|v| v.clone()).ok_or_else(|| e.pos.galat(format!("'{}' belum bernilai", n)))?,
            E::Daftar(v) => N::Daftar(v.iter().map(|x| self.nilai(x)).collect::<R<_>>()?),
            E::Uner(_, x) => match self.nilai(x)? {
                N::Angka(n) => N::Angka(n.wrapping_neg()),
                N::Desimal(n) => N::Desimal(-n),
                N::Logika(b) => N::Logika(!b),
                _ => return Err(e.pos.galat("operator tidak berlaku")),
            },
            E::Biner(op, a, b) => {
                if *op == "dan" {
                    return Ok(N::Logika(self.logika(a)? && self.logika(b)?));
                }
                if *op == "atau" {
                    return Ok(N::Logika(self.logika(a)? || self.logika(b)?));
                }
                let (x, y) = (self.nilai(a)?, self.nilai(b)?);
                if e.tipe == Tipe::Teks {
                    return Ok(N::Teks(format!("{}{}", x, y)));
                }
                match (x, y) {
                    (N::Angka(x), N::Angka(y)) => match *op {
                        "+" => N::Angka(x.wrapping_add(y)),
                        "-" => N::Angka(x.wrapping_sub(y)),
                        "*" => N::Angka(x.wrapping_mul(y)),
                        "/" | "%" if y == 0 => return Err(e.pos.galat("pembagian dengan nol")),
                        "/" => N::Angka(x.wrapping_div(y)),
                        "%" => N::Angka(x.wrapping_rem(y)),
                        o => N::Logika(banding(o, x.partial_cmp(&y))),
                    },
                    (N::Desimal(x), N::Desimal(y)) => match *op {
                        "+" => N::Desimal(x + y),
                        "-" => N::Desimal(x - y),
                        "*" => N::Desimal(x * y),
                        "/" => N::Desimal(x / y),
                        o => N::Logika(banding(o, x.partial_cmp(&y))),
                    },
                    (N::Teks(x), N::Teks(y)) => N::Logika((x == y) == (*op == "==")),
                    (N::Logika(x), N::Logika(y)) => N::Logika((x == y) == (*op == "==")),
                    _ => return Err(e.pos.galat("operasi tidak valid")),
                }
            }
            E::Indeks(a, i) => {
                let v = self.nilai(a)?;
                let i = self.angka(i)?;
                match v {
                    N::Daftar(mut v) if i >= 0 && (i as usize) < v.len() => v.swap_remove(i as usize),
                    _ => return Err(e.pos.galat("indeks di luar jangkauan daftar")),
                }
            }
            E::Bidang(a, f) => match self.nilai(a)? {
                N::Bentuk(_, v) => v.into_iter().find(|x| x.0 == *f).map(|x| x.1).ok_or_else(|| e.pos.galat("bidang tidak ada"))?,
                _ => return Err(e.pos.galat("bukan bentuk")),
            },
            E::Panggil(n, arg) => self.panggil(e, n, arg)?,
        })
    }

    fn panggil(&mut self, e: &Expr, n: &str, arg: &[Expr]) -> R<Nilai> {
        if n == "tambah" {
            let v = self.nilai(&arg[1])?;
            if let N::Daftar(l) = self.tempat(&arg[0])? {
                l.push(v);
            }
            return Ok(N::Kosong);
        }
        let a: Vec<Nilai> = arg.iter().map(|x| self.nilai(x)).collect::<R<_>>()?;
        if let Some(b) = self.bentuk.get(n) {
            return Ok(N::Bentuk(n.to_string(), b.iter().cloned().zip(a).collect()));
        }
        if let Some(f) = self.fungsi.get(n).cloned() {
            if self.dalam >= 2000 {
                return Err(e.pos.galat("rekursi terlalu dalam"));
            }
            let lingkup = f.param.iter().map(|p| p.0.clone()).zip(a).collect();
            let lama = std::mem::replace(&mut self.lokal, vec![lingkup]);
            self.dalam += 1;
            let r = self.jalankan(&f.badan);
            self.dalam -= 1;
            self.lokal = lama;
            return Ok(match r? {
                Alur::Kembali(v) => v,
                _ => N::Kosong,
            });
        }
        let s = |i: usize| a[i].to_string();
        Ok(match (n, a.first()) {
            ("cetak", _) => {
                println!("{}", s(0));
                N::Kosong
            }
            ("teks", _) => N::Teks(s(0)),
            ("angka", Some(N::Desimal(d))) => N::Angka(*d as i64),
            ("angka", Some(N::Angka(d))) => N::Angka(*d),
            ("angka", _) => N::Angka(s(0).trim().parse().unwrap_or(0)),
            ("desimal", Some(N::Angka(d))) => N::Desimal(*d as f64),
            ("desimal", Some(N::Desimal(d))) => N::Desimal(*d),
            ("desimal", _) => N::Desimal(s(0).trim().parse().unwrap_or(0.0)),
            ("panjang", Some(N::Daftar(v))) => N::Angka(v.len() as i64),
            ("panjang", Some(N::Biner(v))) => N::Angka(v.len() as i64),
            ("panjang", _) => N::Angka(s(0).len() as i64),
            ("akar", Some(N::Desimal(d))) => N::Desimal(d.sqrt()),
            ("acak_angka", Some(N::Angka(x))) => {
                let y = match a[1] {
                    N::Angka(y) => y,
                    _ => 0,
                };
                self.acak ^= self.acak << 13;
                self.acak ^= self.acak >> 7;
                self.acak ^= self.acak << 17;
                let (lo, hi) = ((*x).min(y), (*x).max(y));
                let lebar = (hi as i128 - lo as i128 + 1) as u128;
                N::Angka((lo as i128 + (self.acak as u128 % lebar) as i128) as i64)
            }
            ("baca", _) => {
                let mut t = String::new();
                let _ = std::io::stdin().lock().read_line(&mut t);
                N::Teks(t.trim_end_matches(&['\r', '\n'][..]).into())
            }
            ("argumen", _) => N::Teks(String::new()),
            ("potong", _) => {
                let (m, n) = match (&a[1], &a[2]) {
                    (N::Angka(m), N::Angka(n)) => ((*m).max(0) as usize, (*n).max(0) as usize),
                    _ => (0, 0),
                };
                N::Teks(s(0).chars().skip(m).take(n).collect())
            }
            ("cari", _) => N::Angka(s(0).find(&s(1)).map_or(-1, |i| s(0)[..i].chars().count() as i64)),
            ("ganti", _) => N::Teks(if s(1).is_empty() { s(0) } else { s(0).replace(&s(1), &s(2)) }),
            ("huruf_besar", _) => N::Teks(s(0).to_ascii_uppercase()),
            ("huruf_kecil", _) => N::Teks(s(0).to_ascii_lowercase()),
            ("pisah", _) => N::Daftar(if s(1).is_empty() { vec![N::Teks(s(0))] } else { s(0).split(&s(1)).map(|x| N::Teks(x.into())).collect() }),
            ("env", _) => N::Teks(std::env::var(s(0)).unwrap_or_default()),
            ("pangkat", Some(N::Desimal(x))) => N::Desimal(match a[1] {
                N::Desimal(y) => x.powf(y),
                _ => 0.0,
            }),
            ("lantai", Some(N::Desimal(d))) => N::Angka(d.floor() as i64),
            ("bulat", Some(N::Desimal(d))) => N::Angka(d.round() as i64),
            ("mutlak", Some(N::Desimal(d))) => N::Desimal(d.abs()),
            ("hitung", _) => N::Desimal(crate::json::hitung(&s(0))),
            ("waktu_ms", _) => N::Angka(std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_millis() as i64)),
            ("log_merah" | "log_hijau" | "log_kuning", _) => {
                let w = match n {
                    "log_merah" => 31,
                    "log_hijau" => 32,
                    _ => 33,
                };
                println!("\x1b[{}m{}\x1b[0m", w, s(0));
                N::Kosong
            }
            ("tunggu_semua", _) => N::Kosong,
            ("lempar", _) => return Err(s(0)),
            ("sinus", Some(N::Desimal(d))) => N::Desimal(d.sin()),
            ("kosinus", Some(N::Desimal(d))) => N::Desimal(d.cos()),
            ("json_ambil", _) => N::Teks(crate::json::ambil(&s(0), &s(1))),
            ("http_ambil", _) => N::Teks(http(&s(0), None)),
            ("http_kirim", _) => N::Teks(http(&s(0), Some(&s(1)))),
            ("jeda", Some(N::Angka(ms))) => {
                std::thread::sleep(std::time::Duration::from_millis((*ms).max(0) as u64));
                N::Kosong
            }
            ("keluar_program", Some(N::Angka(k))) => std::process::exit(*k as i32),
            ("perintah_sistem", _) => N::Angka(shell(&s(0)).status().ok().and_then(|x| x.code()).unwrap_or(-1) as i64),
            ("perintah_keluaran", _) => N::Teks(shell(&s(0)).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()),
            ("baca_berkas", _) => N::Teks(std::fs::read_to_string(s(0)).unwrap_or_default()),
            ("baca_biner", _) => N::Biner(std::fs::read(s(0)).unwrap_or_default()),
            ("teks_dari", Some(N::Biner(b))) => N::Teks(String::from_utf8_lossy(b).into_owned()),
            ("tulis_berkas", _) => N::Logika(std::fs::write(s(0), s(1)).is_ok()),
            ("tulis_biner", _) => N::Logika(matches!(&a[1], N::Biner(b) if std::fs::write(s(0), b).is_ok())),
            ("hapus_berkas", _) => N::Logika(std::fs::remove_file(s(0)).is_ok()),
            ("daftar_berkas", _) => {
                let mut v: Vec<String> = std::fs::read_dir(s(0))
                    .map(|d| d.flatten().map(|x| x.file_name().to_string_lossy().into_owned()).collect())
                    .unwrap_or_default();
                v.sort();
                N::Daftar(v.into_iter().map(N::Teks).collect())
            }
            _ => return Err(e.pos.galat(format!("'{}' hanya tersedia di program terkompilasi (clase jalan)", n))),
        })
    }

    fn blok(&mut self, b: &[Stmt]) -> R<Alur> {
        self.lokal.push(HashMap::new());
        let r = self.jalankan(b);
        self.lokal.pop();
        r
    }

    fn jalankan(&mut self, b: &[Stmt]) -> R<Alur> {
        for s in b {
            match self.stmt(s)? {
                Alur::Biasa => {}
                a => return Ok(a),
            }
        }
        Ok(Alur::Biasa)
    }

    fn stmt(&mut self, s: &Stmt) -> R<Alur> {
        match &s.k {
            S::Deklarasi { nama, nilai, .. } => {
                let v = self.nilai(nilai)?;
                match self.lokal.last_mut() {
                    Some(c) => c.insert(nama.clone(), v),
                    None => self.global.insert(nama.clone(), v),
                };
            }
            S::Ubah(t, v) => {
                let v = self.nilai(v)?;
                *self.tempat(t)? = v;
            }
            S::Ekspr(e) => {
                self.nilai(e)?;
            }
            S::Jika(c, ya, tidak) => return if self.logika(c)? { self.blok(ya) } else { self.blok(tidak) },
            S::Cocok(n, lengan) => {
                let v = self.nilai(n)?.to_string();
                for (pola, aksi) in lengan {
                    let cocok = match pola {
                        Some(p) => self.nilai(p)?.to_string() == v,
                        None => true,
                    };
                    if cocok {
                        return self.blok(aksi);
                    }
                }
            }
            S::UlangKali(n, b) => {
                for _ in 0..self.angka(n)? {
                    match self.blok(b)? {
                        Alur::Henti => break,
                        Alur::Kembali(v) => return Ok(Alur::Kembali(v)),
                        _ => {}
                    }
                }
            }
            S::UlangSelama(c, b) => {
                while self.logika(c)? {
                    match self.blok(b)? {
                        Alur::Henti => break,
                        Alur::Kembali(v) => return Ok(Alur::Kembali(v)),
                        _ => {}
                    }
                }
            }
            S::Kembali(v) => {
                let v = match v {
                    Some(e) => self.nilai(e)?,
                    None => N::Kosong,
                };
                return Ok(Alur::Kembali(v));
            }
            // di REPL dijalankan langsung
            S::Latar(e) => {
                self.nilai(e)?;
            }
            S::Coba(badan, nama, tangani) => {
                let (tingkat, dalam) = (self.lokal.len(), self.dalam);
                match self.blok(badan) {
                    Ok(a) => return Ok(a),
                    Err(pesan) => {
                        self.lokal.truncate(tingkat);
                        self.dalam = dalam;
                        // buang awalan "berkas:baris: " agar sama dengan program terkompilasi
                        let pesan = match pesan.split_once(": ") {
                            Some((awal, sisa)) if awal.rsplit(':').next().map_or(false, |n| n.parse::<u32>().is_ok()) => sisa.to_string(),
                            _ => pesan,
                        };
                        self.lokal.push(HashMap::from([(nama.clone(), N::Teks(pesan))]));
                        let r = self.blok(tangani);
                        self.lokal.pop();
                        return r;
                    }
                }
            }
            S::Hentikan => return Ok(Alur::Henti),
            S::Lanjut => return Ok(Alur::Lanjut),
        }
        Ok(Alur::Biasa)
    }

    fn muat(&mut self, p: &Program) -> R<()> {
        for b in &p.bentuk {
            self.bentuk.insert(b.nama.clone(), b.bidang.iter().map(|x| x.0.clone()).collect());
        }
        for f in &p.fungsi {
            self.fungsi.insert(f.nama.clone(), f.clone());
        }
        for a in &p.aset {
            let isi = std::fs::read(&a.jalur).map_err(|e| a.pos.galat(e))?;
            self.global.insert(a.nama.clone(), N::Biner(isi));
        }
        // baris REPL: tampilkan hasil ekspresi
        for s in &p.utama {
            if let S::Ekspr(e) = &s.k {
                let v = self.nilai(e)?;
                if !matches!(v, N::Kosong) {
                    println!("{}", v);
                }
            } else {
                self.stmt(s)?;
            }
        }
        Ok(())
    }
}

fn banding(op: &str, o: Option<std::cmp::Ordering>) -> bool {
    use std::cmp::Ordering::*;
    match o {
        None => op == "!=",
        Some(o) => match op {
            "==" => o == Equal,
            "!=" => o != Equal,
            "<" => o == Less,
            "<=" => o != Greater,
            ">" => o == Greater,
            _ => o != Less,
        },
    }
}

/// Selisih kurung buka-tutup, agar blok boleh ditulis beberapa baris.
fn kurung(s: &str) -> i32 {
    crate::lexer::pindai(s).map_or(0, |t| {
        t.iter()
            .map(|t| match t.t {
                crate::lexer::Tok::Sim("[") | crate::lexer::Tok::Sim("(") => 1,
                crate::lexer::Tok::Sim("]") | crate::lexer::Tok::Sim(")") => -1,
                _ => 0,
            })
            .sum()
    })
}

fn evaluasi(sumber: &str, periksa: &mut Pemeriksa, mesin: &mut Mesin) -> R<()> {
    let mut p = Program::default();
    let pakai = urai(sumber, "repl", Path::new("."), &mut p)?;
    if !pakai.is_empty() {
        let mut q = Program::default();
        let mut sudah = Default::default();
        for (n, _) in pakai {
            muat(Path::new(&n), &mut q, &mut sudah)?;
        }
        q.bentuk.append(&mut p.bentuk);
        q.fungsi.append(&mut p.fungsi);
        q.aset.append(&mut p.aset);
        q.utama.append(&mut p.utama);
        p = q;
    }
    let mut baru = periksa.clone();
    baru.periksa(&mut p)?;
    mesin.lokal.clear();
    mesin.muat(&p)?;
    *periksa = baru;
    Ok(())
}

fn putaran() -> R<()> {
    let mut periksa = Pemeriksa::baru();
    periksa.repl = true;
    let mut mesin = Mesin::default();
    mesin.acak = std::time::UNIX_EPOCH.elapsed().map_or(1, |d| d.as_nanos() as u64) | 1;
    let mut dasar = program_dasar()?;
    periksa.periksa(&mut dasar)?;
    mesin.muat(&dasar)?;

    let masuk = std::io::stdin();
    let mut sumber = String::new();
    loop {
        if sumber.is_empty() {
            print!("clase > ");
            let _ = std::io::stdout().flush();
        }
        let mut baris = String::new();
        if masuk.lock().read_line(&mut baris).map_err(|e| e.to_string())? == 0 {
            println!();
            return Ok(());
        }
        if sumber.is_empty() && baris.trim() == "keluar" {
            return Ok(());
        }
        sumber.push_str(&baris);
        if kurung(&sumber) > 0 && !baris.trim().is_empty() {
            continue;
        }
        if let Err(e) = evaluasi(&sumber, &mut periksa, &mut mesin) {
            if std::io::IsTerminal::is_terminal(&std::io::stdout()) {
                println!("\x1b[31mgalat: {}\x1b[0m", e);
            } else {
                println!("galat: {}", e);
            }
        }
        sumber.clear();
    }
}

pub fn mulai() -> R<()> {
    // tumpukan besar untuk rekursi dalam
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(putaran)
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "REPL berhenti mendadak".to_string())?
}
