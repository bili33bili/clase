//! Parser recursive-descent + pemuat modul (`pakai`).
use crate::lexer::{pindai, Tok, Token};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tipe {
    Angka,
    Desimal,
    Teks,
    Logika,
    Biner,
    Kosong,
    Daftar(Box<Tipe>),
    Bentuk(String),
}

impl std::fmt::Display for Tipe {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Tipe::Daftar(t) => write!(f, "Daftar[{}]", t),
            Tipe::Bentuk(n) => write!(f, "{}", n),
            t => write!(f, "{:?}", t),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Posisi {
    pub berkas: Rc<str>,
    pub baris: u32,
}

impl Posisi {
    pub fn galat(&self, pesan: impl std::fmt::Display) -> String {
        format!("{}:{}: {}", self.berkas, self.baris, pesan)
    }
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub k: E,
    pub pos: Posisi,
    /// diisi oleh pemeriksa
    pub tipe: Tipe,
}

#[derive(Debug, Clone)]
pub enum E {
    Angka(i64),
    Desimal(f64),
    Teks(String),
    Logika(bool),
    Nama(String),
    Daftar(Vec<Expr>),
    Biner(&'static str, Box<Expr>, Box<Expr>),
    Uner(&'static str, Box<Expr>),
    Panggil(String, Vec<Expr>),
    Indeks(Box<Expr>, Box<Expr>),
    Bidang(Box<Expr>, String),
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub k: S,
    pub pos: Posisi,
}

#[derive(Debug, Clone)]
pub enum S {
    Deklarasi { nama: String, tetap: bool, tipe: Tipe, nilai: Expr },
    Ubah(Expr, Expr),
    Ekspr(Expr),
    Jika(Expr, Vec<Stmt>, Vec<Stmt>),
    Cocok(Expr, Vec<(Option<Expr>, Vec<Stmt>)>),
    UlangKali(Expr, Vec<Stmt>),
    UlangSelama(Expr, Vec<Stmt>),
    Kembali(Option<Expr>),
    Coba(Vec<Stmt>, String, Vec<Stmt>),
    Latar(Expr),
    Hentikan,
    Lanjut,
}

#[derive(Debug, Clone)]
pub struct Bentuk {
    pub nama: String,
    pub bidang: Vec<(String, Tipe)>,
    pub pos: Posisi,
}

#[derive(Debug, Clone)]
pub struct Fungsi {
    pub nama: String,
    pub param: Vec<(String, Tipe)>,
    pub hasil: Tipe,
    pub badan: Vec<Stmt>,
    pub pos: Posisi,
}

#[derive(Debug, Clone)]
pub struct Aset {
    pub nama: String,
    pub jalur: PathBuf,
    pub pos: Posisi,
}

#[derive(Debug, Clone, Default)]
pub struct Program {
    pub bentuk: Vec<Bentuk>,
    pub fungsi: Vec<Fungsi>,
    pub aset: Vec<Aset>,
    pub utama: Vec<Stmt>,
    /// berkas -> nama ruang
    pub ruang: std::collections::HashMap<String, String>,
}

struct Parser {
    t: Vec<Token>,
    i: usize,
    berkas: Rc<str>,
    dalam: u32,
}

type R<T> = Result<T, String>;

impl Parser {
    fn lihat(&self) -> &Token {
        &self.t[self.i]
    }
    fn pos(&self) -> Posisi {
        Posisi { berkas: self.berkas.clone(), baris: self.lihat().baris }
    }
    fn galat<T>(&self, pesan: impl std::fmt::Display) -> R<T> {
        Err(self.pos().galat(pesan))
    }
    fn maju(&mut self) -> Tok {
        let t = self.t[self.i].t.clone();
        if self.i + 1 < self.t.len() {
            self.i += 1;
        }
        t
    }
    fn sim(&mut self, s: &str) -> bool {
        if matches!(&self.lihat().t, Tok::Sim(x) if *x == s) {
            self.maju();
            return true;
        }
        false
    }
    fn kunci(&mut self, s: &str) -> bool {
        if matches!(&self.lihat().t, Tok::Kunci(x) if *x == s) {
            self.maju();
            return true;
        }
        false
    }
    fn wajib(&mut self, s: &str) -> R<()> {
        if self.sim(s) {
            Ok(())
        } else {
            self.galat(format!("diharapkan '{}'", s))
        }
    }
    fn nama(&mut self) -> R<String> {
        match &self.lihat().t {
            Tok::Nama(n) => {
                let n = n.clone();
                self.maju();
                Ok(n)
            }
            Tok::Kunci(k) => self.galat(format!("'{}' adalah kata kunci, tidak bisa dipakai sebagai nama", k)),
            _ => self.galat("diharapkan sebuah nama"),
        }
    }
    fn teks(&mut self) -> R<String> {
        match self.maju() {
            Tok::Teks(s) => Ok(s),
            _ => self.galat("diharapkan teks dalam tanda kutip"),
        }
    }

    fn tipe(&mut self) -> R<Tipe> {
        let n = self.nama()?;
        Ok(match n.as_str() {
            "Angka" => Tipe::Angka,
            "Desimal" => Tipe::Desimal,
            "Teks" => Tipe::Teks,
            "Logika" => Tipe::Logika,
            "Biner" => Tipe::Biner,
            "Kosong" => Tipe::Kosong,
            "Daftar" => {
                self.wajib("[")?;
                let t = self.tipe()?;
                self.wajib("]")?;
                Tipe::Daftar(Box::new(t))
            }
            _ => Tipe::Bentuk(n),
        })
    }

    fn baru_expr(k: E, pos: Posisi) -> Expr {
        Expr { k, pos, tipe: Tipe::Kosong }
    }

    fn expr(&mut self) -> R<Expr> {
        let mut e = self.biner(1)?;
        // aliran nilai:  x -> f(a)  sama dengan  f(x, a)
        while self.sim("->") {
            let pos = self.pos();
            let n = self.nama()?;
            let mut arg = vec![e];
            if !self.lihat().baru && self.sim("(") {
                arg.extend(self.daftar_expr(")")?);
            }
            e = Self::baru_expr(E::Panggil(n, arg), pos);
        }
        Ok(e)
    }

    fn operator(&self) -> Option<(&'static str, u8)> {
        let t = self.lihat();
        let op = match &t.t {
            Tok::Kunci("atau") => ("atau", 1),
            Tok::Kunci("dan") => ("dan", 2),
            Tok::Sim(s) => match *s {
                "==" | "!=" => (*s, 3),
                "<" | "<=" | ">" | ">=" => (*s, 4),
                "+" => ("+", 5),
                // '-' di awal baris adalah pernyataan baru
                "-" if !t.baru => ("-", 5),
                "*" | "/" | "%" => (*s, 6),
                _ => return None,
            },
            _ => return None,
        };
        Some(op)
    }

    fn biner(&mut self, min: u8) -> R<Expr> {
        self.dalam += 1;
        if self.dalam > 200 {
            return self.galat("ekspresi bersarang terlalu dalam");
        }
        let pos = self.pos();
        let mut kiri = if self.kunci("bukan") {
            let x = self.biner(3)?;
            Self::baru_expr(E::Uner("bukan", Box::new(x)), pos)
        } else {
            self.uner()?
        };
        while let Some((op, p)) = self.operator() {
            if p < min {
                break;
            }
            let pos = self.pos();
            self.maju();
            let kanan = self.biner(p + 1)?;
            kiri = Self::baru_expr(E::Biner(op, Box::new(kiri), Box::new(kanan)), pos);
        }
        self.dalam -= 1;
        Ok(kiri)
    }

    fn uner(&mut self) -> R<Expr> {
        let pos = self.pos();
        if self.sim("-") {
            let x = self.uner()?;
            return Ok(Self::baru_expr(E::Uner("-", Box::new(x)), pos));
        }
        let mut e = self.primer()?;
        loop {
            let pos = self.pos();
            // indeks harus menempel: d[0]  (bukan "d [")
            if !self.lihat().spasi && self.sim("[") {
                let i = self.expr()?;
                self.wajib("]")?;
                e = Self::baru_expr(E::Indeks(Box::new(e), Box::new(i)), pos);
            } else if self.sim(".") {
                let n = self.nama()?;
                if !self.lihat().baru && self.sim("(") {
                    // method x.f(a) = f(x, a); `Ruang.f(a)` diputuskan oleh pemeriksa
                    let mut arg = self.daftar_expr(")")?;
                    e = match e.k {
                        E::Nama(a) => Self::baru_expr(E::Panggil(format!("{}.{}", a, n), arg), pos),
                        _ => {
                            arg.insert(0, e);
                            Self::baru_expr(E::Panggil(n, arg), pos)
                        }
                    };
                } else {
                    e = Self::baru_expr(E::Bidang(Box::new(e), n), pos);
                }
            } else {
                return Ok(e);
            }
        }
    }

    fn daftar_expr(&mut self, tutup: &str) -> R<Vec<Expr>> {
        let mut v = Vec::new();
        while !self.sim(tutup) {
            v.push(self.expr()?);
            if !self.sim(",") {
                self.wajib(tutup)?;
                break;
            }
        }
        Ok(v)
    }

    fn primer(&mut self) -> R<Expr> {
        let pos = self.pos();
        let k = match self.maju() {
            Tok::Angka(n) => E::Angka(n),
            Tok::Desimal(n) => E::Desimal(n),
            Tok::Teks(s) => E::Teks(s),
            Tok::Kunci("benar") => E::Logika(true),
            Tok::Kunci("salah") => E::Logika(false),
            Tok::Nama(n) => {
                if !self.lihat().baru && self.sim("(") {
                    E::Panggil(n, self.daftar_expr(")")?)
                } else {
                    E::Nama(n)
                }
            }
            Tok::Sim("(") => {
                let e = self.expr()?;
                self.wajib(")")?;
                return Ok(e);
            }
            Tok::Sim("[") => E::Daftar(self.daftar_expr("]")?),
            _ => return Err(pos.galat("ekspresi tidak valid")),
        };
        Ok(Self::baru_expr(k, pos))
    }

    fn blok(&mut self) -> R<Vec<Stmt>> {
        self.wajib("[")?;
        self.dalam += 1;
        if self.dalam > 200 {
            return self.galat("blok bersarang terlalu dalam");
        }
        let mut v = Vec::new();
        while !self.sim("]") {
            if self.lihat().t == Tok::Akhir {
                return self.galat("blok belum ditutup dengan ']'");
            }
            v.push(self.pernyataan()?);
        }
        self.dalam -= 1;
        Ok(v)
    }

    fn pernyataan(&mut self) -> R<Stmt> {
        let pos = self.pos();
        let k = if matches!(self.lihat().t, Tok::Kunci("tetap") | Tok::Kunci("ubah")) {
            let tetap = self.maju() == Tok::Kunci("tetap");
            let nama = self.nama()?;
            if !self.sim("::") {
                return self.galat(format!("'{}' wajib diberi tipe: {} :: Tipe = nilai", nama, nama));
            }
            let tipe = self.tipe()?;
            self.wajib("=")?;
            S::Deklarasi { nama, tetap, tipe, nilai: self.expr()? }
        } else if self.kunci("jika") {
            return self.jika(pos);
        } else if self.kunci("cocok") {
            let nilai = self.expr()?;
            self.wajib("[")?;
            let mut lengan = Vec::new();
            while !self.sim("]") {
                let pola = if matches!(&self.lihat().t, Tok::Nama(n) if n == "_") {
                    self.maju();
                    None
                } else {
                    Some(self.expr()?)
                };
                self.wajib("~>")?;
                let aksi = if matches!(self.lihat().t, Tok::Sim("[")) { self.blok()? } else { vec![self.pernyataan()?] };
                self.sim(",");
                lengan.push((pola, aksi));
            }
            S::Cocok(nilai, lengan)
        } else if self.kunci("ulang") {
            if self.kunci("selama") {
                let c = self.expr()?;
                S::UlangSelama(c, self.blok()?)
            } else {
                let n = self.expr()?;
                if !self.kunci("kali") {
                    return self.galat("diharapkan 'kali' setelah jumlah perulangan");
                }
                S::UlangKali(n, self.blok()?)
            }
        } else if self.kunci("kembali") {
            let t = self.lihat();
            if t.baru || t.t == Tok::Sim("]") || t.t == Tok::Akhir {
                S::Kembali(None)
            } else {
                S::Kembali(Some(self.expr()?))
            }
        } else if self.kunci("latar") {
            S::Latar(self.expr()?)
        } else if self.kunci("coba") {
            let badan = self.blok()?;
            if !self.kunci("tangkap") {
                return self.galat("diharapkan 'tangkap nama [ ... ]' setelah coba");
            }
            let nama = self.nama()?;
            S::Coba(badan, nama, self.blok()?)
        } else if self.kunci("hentikan") {
            S::Hentikan
        } else if self.kunci("lanjut") {
            S::Lanjut
        } else {
            let e = self.expr()?;
            if self.sim("<-") {
                S::Ubah(e, self.expr()?)
            } else {
                S::Ekspr(e)
            }
        };
        Ok(Stmt { k, pos })
    }

    fn jika(&mut self, pos: Posisi) -> R<Stmt> {
        let c = self.expr()?;
        let ya = self.blok()?;
        let mut tidak = Vec::new();
        if self.kunci("lain") {
            let p = self.pos();
            tidak = if self.kunci("jika") { vec![self.jika(p)?] } else { self.blok()? };
        }
        Ok(Stmt { k: S::Jika(c, ya, tidak), pos })
    }
}

/// Parse satu sumber. Mengembalikan daftar `pakai`.
pub fn urai(sumber: &str, berkas: &str, dasar: &Path, p: &mut Program) -> R<Vec<(String, Posisi)>> {
    let t = pindai(sumber).map_err(|(b, m)| format!("{}:{}: {}", berkas, b, m))?;
    let mut s = Parser { t, i: 0, berkas: berkas.into(), dalam: 0 };
    let mut pakai = Vec::new();
    while s.lihat().t != Tok::Akhir {
        let pos = s.pos();
        if s.kunci("ruang") {
            let n = s.nama()?;
            p.ruang.insert(berkas.to_string(), n);
        } else if s.kunci("pakai") {
            pakai.push((s.teks()?, pos));
        } else if s.kunci("aset") {
            let nama = s.nama()?;
            s.wajib("::")?;
            if !s.kunci("muat_aset") {
                return s.galat("diharapkan muat_aset(\"berkas\")");
            }
            s.wajib("(")?;
            let jalur = dasar.join(s.teks()?);
            s.wajib(")")?;
            p.aset.push(Aset { nama, jalur, pos });
        } else if s.kunci("bentuk") {
            let nama = s.nama()?;
            s.wajib("[")?;
            let mut bidang = Vec::new();
            while !s.sim("]") {
                let n = s.nama()?;
                s.wajib("::")?;
                bidang.push((n, s.tipe()?));
                s.sim(",");
            }
            p.bentuk.push(Bentuk { nama, bidang, pos });
        } else if s.kunci("fungsi") {
            let nama = s.nama()?;
            s.wajib("(")?;
            let mut param = Vec::new();
            while !s.sim(")") {
                let n = s.nama()?;
                s.wajib("::")?;
                param.push((n, s.tipe()?));
                if !s.sim(",") {
                    s.wajib(")")?;
                    break;
                }
            }
            let hasil = if s.sim("->") { s.tipe()? } else { Tipe::Kosong };
            let badan = s.blok()?;
            p.fungsi.push(Fungsi { nama, param, hasil, badan, pos });
        } else {
            let st = s.pernyataan()?;
            p.utama.push(st);
        }
    }
    Ok(pakai)
}

pub const PUSTAKA_DASAR: &str = include_str!("../pustaka/dasar.cls");

pub fn program_dasar() -> R<Program> {
    let mut p = Program::default();
    urai(PUSTAKA_DASAR, "pustaka/dasar.cls", Path::new("."), &mut p)?;
    Ok(p)
}

fn cari_pustaka(nama: &str) -> Option<PathBuf> {
    let mut calon = Vec::new();
    if let Ok(d) = std::env::var("CLASE_PUSTAKA") {
        calon.push(PathBuf::from(d));
    }
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent()?.parent().map(|x| x.to_path_buf())) {
        calon.push(d.join("share/clase"));
    }
    calon.into_iter().map(|d| d.join(nama)).find(|f| f.is_file())
}

/// Muat berkas beserta seluruh `pakai` secara rekursif; `sudah` mencegah impor melingkar.
pub fn muat(jalur: &Path, p: &mut Program, sudah: &mut HashSet<PathBuf>) -> R<()> {
    let kunci = jalur.canonicalize().map_err(|e| format!("{}: {}", jalur.display(), e))?;
    if !sudah.insert(kunci) {
        return Ok(());
    }
    let sumber = std::fs::read_to_string(jalur).map_err(|e| format!("{}: {}", jalur.display(), e))?;
    let dasar = jalur.parent().unwrap_or(Path::new("."));
    let mut ini = Program::default();
    let pakai = urai(&sumber, &jalur.display().to_string(), dasar, &mut ini)?;
    for (n, pos) in pakai {
        let mut t = dasar.join(&n);
        if !t.is_file() {
            t = cari_pustaka(&n).ok_or_else(|| pos.galat(format!("modul \"{}\" tidak ditemukan", n)))?;
        }
        muat(&t, p, sudah)?;
    }
    p.bentuk.append(&mut ini.bentuk);
    p.fungsi.append(&mut ini.fungsi);
    p.aset.append(&mut ini.aset);
    p.utama.append(&mut ini.utama);
    p.ruang.extend(ini.ruang.drain());
    Ok(())
}
