//! Pemeriksa tipe statis & keamanan (immutability).
use crate::parser::*;
use std::collections::{HashMap, HashSet};

type R<T> = Result<T, String>;

#[derive(Clone, Default)]
pub struct Pemeriksa {
    pub bentuk: HashMap<String, Vec<(String, Tipe)>>,
    pub fungsi: HashMap<String, (Vec<Tipe>, Tipe)>,
    /// cakupan[0] = global; nilai: (tipe, boleh diubah, nama di kode hasil)
    cakupan: Vec<HashMap<String, (Tipe, bool, String)>>,
    nomor: u32,
    hasil_fungsi: Option<Tipe>,
    loop_dalam: u32,
    dalam_coba: u32,
    ruang: HashMap<String, String>,
    /// REPL boleh mendeklarasikan ulang variabel global
    pub repl: bool,
}

use Tipe::{Angka as A, Biner as BIN, Desimal as D, Kosong as K, Logika as L, Teks as T};

/// Fungsi bawaan bertanda tangan tetap.
fn bawaan(n: &str) -> Option<(Vec<Tipe>, Tipe)> {
    let dt = || Tipe::Daftar(Box::new(T));
    Some(match n {
        "baca" => (vec![], T),
        "argumen" => (vec![A], T),
        "jeda" => (vec![A], K),
        "keluar_program" => (vec![A], K),
        "akar" => (vec![D], D),
        "acak_angka" => (vec![A, A], A),
        "perintah_sistem" => (vec![T], A),
        "perintah_keluaran" => (vec![T], T),
        "baca_berkas" => (vec![T], T),
        "tulis_berkas" => (vec![T, T], L),
        "hapus_berkas" => (vec![T], L),
        "daftar_berkas" => (vec![T], dt()),
        "baca_biner" => (vec![T], BIN),
        "tulis_biner" => (vec![T, BIN], L),
        "teks_dari" => (vec![BIN], T),
        "http_ambil" => (vec![T], T),
        "http_kirim" => (vec![T, T], T),
        "json_ambil" => (vec![T, T], T),
        "web_layani_folder" => (vec![A], K),
        "game_mulai" => (vec![T, A, A, A], K),
        "game_berjalan" => (vec![], L),
        "game_selesai" => (vec![], K),
        "waktu_delta" => (vec![], D),
        "tombol" => (vec![T], L),
        "sentuh_aktif" => (vec![], L),
        "sentuh_x" | "sentuh_y" => (vec![], A),
        "layar_bersih" => (vec![], K),
        "sinus" | "kosinus" => (vec![D], D),
        "kamera3d" => (vec![D, D, D, D, D], K),
        "segitiga3d" => (vec![D, D, D, D, D, D, D, D, D, A], K),
        "model_obj" => (vec![T, D, D, D, D, D, A], K),
        "bunyi" => (vec![A, A], K),
        "putar_wav" => (vec![BIN], K),
        "memori_terpakai" => (vec![], A),
        "potong" => (vec![T, A, A], T),
        "cari" => (vec![T, T], A),
        "ganti" => (vec![T, T, T], T),
        "huruf_besar" | "huruf_kecil" | "env" | "ai_tanya" | "json_teks" => (vec![T], T),
        "pisah" => (vec![T, T], dt()),
        "pangkat" => (vec![D, D], D),
        "lantai" | "bulat" => (vec![D], A),
        "mutlak" => (vec![D], D),
        "hitung" => (vec![T], D),
        "waktu_ms" => (vec![], A),
        "lempar" => (vec![T], K),
        "tunggu_semua" => (vec![], K),
        "segitiga3d_tekstur" => (vec![D, D, D, D, D, D, D, D, D, D, D, D, D, D, D, BIN], K),
        "log_merah" | "log_hijau" | "log_kuning" => (vec![T], K),
        "judul_aplikasi" | "gaya_css" | "html" | "jalankan_js" => (vec![T], K),
        "buat_teks" | "buat_input" | "ubah_teks" => (vec![T, T], K),
        "buat_tombol" => (vec![T, T, A], K),
        "aplikasi_berjalan" => (vec![], L),
        "diklik" => (vec![T], L),
        "isi" => (vec![T], T),
        "gambar_teks" => (vec![A, A, T], K),
        "gambar_kotak" => (vec![A, A, A, A, A], K),
        _ => return None,
    })
}

const BAWAAN_KHUSUS: [&str; 8] = ["cetak", "teks", "angka", "desimal", "panjang", "tambah", "web_rute", "web_layani"];

fn paksa(e: &mut Expr, target: &Tipe) -> R<()> {
    if &e.tipe == target {
        return Ok(());
    }
    if e.tipe == A && *target == D {
        let pos = e.pos.clone();
        let lama = std::mem::replace(e, Expr { k: E::Logika(false), pos, tipe: D });
        e.k = E::Panggil("desimal".into(), vec![lama]);
        return Ok(());
    }
    Err(e.pos.galat(format!("tipe tidak cocok: diharapkan {}, ditemukan {}", target, e.tipe)))
}

impl Pemeriksa {
    pub fn baru() -> Self {
        Pemeriksa { cakupan: vec![HashMap::new()], ..Default::default() }
    }

    pub fn periksa(&mut self, p: &mut Program) -> R<()> {
        for b in &p.bentuk {
            if self.bentuk.insert(b.nama.clone(), b.bidang.clone()).is_some() || self.fungsi.contains_key(&b.nama) {
                return Err(b.pos.galat(format!("bentuk '{}' sudah ada", b.nama)));
            }
        }
        for b in &p.bentuk {
            if b.bidang.is_empty() {
                return Err(b.pos.galat("bentuk minimal punya satu bidang"));
            }
            let mut nama = HashSet::new();
            for (n, t) in &b.bidang {
                if !nama.insert(n) {
                    return Err(b.pos.galat(format!("bidang '{}' ganda", n)));
                }
                self.tipe_sah(t, &b.pos, false)?;
            }
            if self.memuat_diri(&b.nama, &b.nama, &mut HashSet::new()) {
                return Err(b.pos.galat(format!("bentuk '{}' memuat dirinya sendiri (pakai Daftar[{}])", b.nama, b.nama)));
            }
        }
        // nama fungsi yang sama di ruang berbeda diberi awalan ruangnya
        self.ruang.extend(p.ruang.clone());
        let ruang_dari = |berkas: &str| p.ruang.get(berkas).cloned().unwrap_or_else(|| "Umum".into());
        let mut pemilik: HashMap<String, HashSet<String>> = HashMap::new();
        for f in &p.fungsi {
            pemilik.entry(f.nama.clone()).or_default().insert(ruang_dari(&f.pos.berkas));
        }
        // fungsi pustaka yang sudah diperiksa sebelumnya (REPL) tidak diubah namanya
        for f in &mut p.fungsi {
            if f.nama != "utama" && pemilik[&f.nama].len() > 1 {
                f.nama = format!("{}${}", ruang_dari(&f.pos.berkas), f.nama);
            }
        }
        for f in &p.fungsi {
            if bawaan(&f.nama).is_some() || BAWAAN_KHUSUS.contains(&f.nama.as_str()) || self.bentuk.contains_key(&f.nama) {
                return Err(f.pos.galat(format!("nama '{}' sudah dipakai bawaan atau bentuk", f.nama)));
            }
            for (_, t) in &f.param {
                self.tipe_sah(t, &f.pos, false)?;
            }
            self.tipe_sah(&f.hasil, &f.pos, true)?;
            let tanda = (f.param.iter().map(|x| x.1.clone()).collect(), f.hasil.clone());
            if self.fungsi.insert(f.nama.clone(), tanda).is_some() && !self.repl {
                return Err(f.pos.galat(format!("fungsi '{}' sudah ada", f.nama)));
            }
        }
        for a in &p.aset {
            if self.cakupan[0].insert(a.nama.clone(), (BIN, false, a.nama.clone())).is_some() && !self.repl {
                return Err(a.pos.galat(format!("nama aset '{}' sudah dipakai", a.nama)));
            }
        }
        for s in &mut p.utama {
            self.pernyataan(s)?;
        }
        for f in &mut p.fungsi {
            let mut lingkup = HashMap::new();
            for (n, t) in &f.param {
                if lingkup.insert(n.clone(), (t.clone(), false, n.clone())).is_some() {
                    return Err(f.pos.galat(format!("parameter '{}' ganda", n)));
                }
            }
            self.cakupan.push(lingkup);
            self.hasil_fungsi = Some(f.hasil.clone());
            for s in &mut f.badan {
                self.pernyataan(s)?;
            }
            self.hasil_fungsi = None;
            self.cakupan.pop();
            if f.hasil != K && !selalu_kembali(&f.badan) {
                return Err(f.pos.galat(format!("fungsi '{}' tidak selalu mengembalikan {}", f.nama, f.hasil)));
            }
        }
        if let Some(f) = p.fungsi.iter().find(|f| f.nama == "utama") {
            if !f.param.is_empty() || f.hasil != K {
                return Err(f.pos.galat("fungsi utama() tidak boleh punya parameter atau nilai kembali"));
            }
        }
        Ok(())
    }

    fn memuat_diri(&self, awal: &str, kini: &str, lihat: &mut HashSet<String>) -> bool {
        self.bentuk.get(kini).map_or(false, |b| {
            b.iter().any(|(_, t)| match t {
                Tipe::Bentuk(n) => n == awal || (lihat.insert(n.clone()) && self.memuat_diri(awal, n, lihat)),
                _ => false,
            })
        })
    }

    fn tipe_sah(&self, t: &Tipe, pos: &Posisi, boleh_kosong: bool) -> R<()> {
        match t {
            Tipe::Kosong if !boleh_kosong => Err(pos.galat("tipe Kosong hanya untuk hasil fungsi")),
            Tipe::Daftar(x) => self.tipe_sah(x, pos, false),
            Tipe::Bentuk(n) if !self.bentuk.contains_key(n) => Err(pos.galat(format!("tipe '{}' tidak dikenal", n))),
            _ => Ok(()),
        }
    }

    fn cari(&self, n: &str) -> Option<&(Tipe, bool, String)> {
        self.cakupan.iter().rev().find_map(|c| c.get(n))
    }

    fn blok(&mut self, b: &mut [Stmt]) -> R<()> {
        self.cakupan.push(HashMap::new());
        let mut hasil = Ok(());
        for s in b {
            hasil = self.pernyataan(s);
            if hasil.is_err() {
                break;
            }
        }
        self.cakupan.pop();
        hasil
    }

    fn badan_loop(&mut self, b: &mut [Stmt]) -> R<()> {
        self.loop_dalam += 1;
        let r = self.blok(b);
        self.loop_dalam -= 1;
        r
    }

    fn pastikan_boleh_ubah(&self, e: &Expr) -> R<()> {
        match &e.k {
            E::Nama(n) => {
                if self.cakupan.iter().rev().flat_map(|c| c.values()).find(|v| v.2 == *n).map_or(false, |v| v.1) {
                    Ok(())
                } else {
                    let asli = n.split('$').next().unwrap_or(n);
                    Err(e.pos.galat(format!("'{}' tidak boleh diubah (tetap/parameter); deklarasikan dengan 'ubah'", asli)))
                }
            }
            E::Indeks(a, _) | E::Bidang(a, _) => self.pastikan_boleh_ubah(a),
            _ => Err(e.pos.galat("hanya variabel, elemen daftar, atau bidang yang bisa diubah")),
        }
    }

    fn harus(&mut self, e: &mut Expr, t: &Tipe) -> R<()> {
        self.expr(e, Some(t))?;
        paksa(e, t)
    }

    fn pernyataan(&mut self, s: &mut Stmt) -> R<()> {
        let pos = s.pos.clone();
        match &mut s.k {
            S::Deklarasi { nama, tetap, tipe, nilai } => {
                self.tipe_sah(tipe, &pos, false)?;
                self.harus(nilai, tipe)?;
                let global = self.cakupan.len() == 1;
                if self.cakupan.last().unwrap().contains_key(nama) && !(self.repl && global) {
                    return Err(pos.galat(format!("'{}' sudah dideklarasikan", nama)));
                }
                // bayangan diberi nama unik agar semua backend berperilaku sama
                let asli = nama.clone();
                if !global && self.cari(&asli).is_some() {
                    self.nomor += 1;
                    *nama = format!("{}${}", asli, self.nomor);
                }
                self.cakupan.last_mut().unwrap().insert(asli, (tipe.clone(), !*tetap, nama.clone()));
            }
            S::Ubah(t, v) => {
                let tt = self.expr(t, None)?;
                self.pastikan_boleh_ubah(t)?;
                self.harus(v, &tt)?;
            }
            S::Ekspr(e) => {
                self.expr(e, None)?;
            }
            S::Jika(c, ya, tidak) => {
                self.harus(c, &L)?;
                self.blok(ya)?;
                self.blok(tidak)?;
            }
            S::Cocok(n, lengan) => {
                let t = self.expr(n, None)?;
                if !matches!(t, Tipe::Angka | Tipe::Teks | Tipe::Logika) {
                    return Err(pos.galat("cocok hanya untuk Angka, Teks, atau Logika"));
                }
                for (pola, aksi) in lengan {
                    if let Some(p) = pola {
                        let literal = match &p.k {
                            E::Angka(_) | E::Teks(_) | E::Logika(_) => true,
                            E::Uner("-", x) => matches!(x.k, E::Angka(_)),
                            _ => false,
                        };
                        if !literal {
                            return Err(p.pos.galat("pola cocok harus berupa nilai literal atau _"));
                        }
                        self.harus(p, &t)?;
                    }
                    self.blok(aksi)?;
                }
            }
            S::UlangKali(n, b) => {
                self.harus(n, &A)?;
                self.badan_loop(b)?;
            }
            S::UlangSelama(c, b) => {
                self.harus(c, &L)?;
                self.badan_loop(b)?;
            }
            S::Latar(e) => {
                self.expr(e, None)?;
                match &e.k {
                    E::Panggil(n, _) if self.fungsi.contains_key(n) => {}
                    _ => return Err(pos.galat("'latar' hanya untuk memanggil fungsi buatan sendiri")),
                }
            }
            S::Coba(badan, nama, tangani) => {
                let loop_lama = std::mem::replace(&mut self.loop_dalam, 0);
                self.dalam_coba += 1;
                let r = self.blok(badan);
                self.dalam_coba -= 1;
                self.loop_dalam = loop_lama;
                r?;
                let asli = nama.clone();
                if self.cari(&asli).is_some() {
                    self.nomor += 1;
                    *nama = format!("{}${}", asli, self.nomor);
                }
                self.cakupan.push(HashMap::from([(asli, (T, false, nama.clone()))]));
                let r = self.blok(tangani);
                self.cakupan.pop();
                r?;
            }
            S::Kembali(v) => {
                if self.dalam_coba > 0 {
                    return Err(pos.galat("'kembali' tidak boleh di dalam blok coba"));
                }
                let h = self.hasil_fungsi.clone().ok_or_else(|| pos.galat("'kembali' hanya di dalam fungsi"))?;
                match v {
                    Some(e) if h != K => self.harus(e, &h)?,
                    None if h == K => {}
                    _ => return Err(pos.galat(format!("fungsi ini mengembalikan {}", h))),
                }
            }
            S::Hentikan | S::Lanjut => {
                if self.loop_dalam == 0 {
                    return Err(pos.galat("hentikan/lanjut hanya di dalam perulangan"));
                }
            }
        }
        Ok(())
    }

    pub fn expr(&mut self, e: &mut Expr, harap: Option<&Tipe>) -> R<Tipe> {
        let pos = e.pos.clone();
        let t = match &mut e.k {
            E::Angka(_) => A,
            E::Desimal(_) => D,
            E::Teks(_) => T,
            E::Logika(_) => L,
            E::Nama(n) => {
                let v = self.cari(n).ok_or_else(|| pos.galat(format!("'{}' belum dideklarasikan", n)))?;
                let (t, hasil) = (v.0.clone(), v.2.clone());
                *n = hasil;
                t
            }
            E::Daftar(v) => {
                let elemen = match harap {
                    Some(Tipe::Daftar(t)) => (**t).clone(),
                    _ => match v.first_mut() {
                        Some(x) => self.expr(x, None)?,
                        None => return Err(pos.galat("tipe daftar kosong tidak bisa ditebak")),
                    },
                };
                if elemen == K {
                    return Err(pos.galat("elemen daftar tidak boleh Kosong"));
                }
                for x in v {
                    self.harus(x, &elemen)?;
                }
                Tipe::Daftar(Box::new(elemen))
            }
            E::Uner(op, x) => {
                let t = self.expr(x, None)?;
                match (*op, &t) {
                    ("-", Tipe::Angka) | ("-", Tipe::Desimal) | ("bukan", Tipe::Logika) => t,
                    _ => return Err(pos.galat(format!("operator '{}' tidak berlaku untuk {}", op, t))),
                }
            }
            E::Biner(op, a, b) => {
                let mut x = self.expr(a, None)?;
                let mut y = self.expr(b, None)?;
                if (x == A && y == D) || (x == D && y == A) {
                    paksa(a, &D)?;
                    paksa(b, &D)?;
                    x = D;
                    y = D;
                }
                let angka = x == y && (x == A || x == D);
                let primitif = |t: &Tipe| matches!(t, Tipe::Angka | Tipe::Desimal | Tipe::Teks | Tipe::Logika);
                match *op {
                    "+" if (x == T && primitif(&y)) || (y == T && primitif(&x)) => T,
                    "+" | "-" | "*" | "/" if angka => x,
                    "%" if angka && x == A => A,
                    "<" | "<=" | ">" | ">=" if angka => L,
                    "==" | "!=" if x == y && primitif(&x) => L,
                    "dan" | "atau" if x == L && y == L => L,
                    _ => return Err(pos.galat(format!("operator '{}' tidak berlaku untuk {} dan {}", op, x, y))),
                }
            }
            E::Indeks(a, i) => {
                let t = self.expr(a, None)?;
                self.harus(i, &A)?;
                match t {
                    Tipe::Daftar(x) => *x,
                    t => return Err(pos.galat(format!("{} tidak bisa diindeks", t))),
                }
            }
            E::Bidang(a, n) => {
                let t = self.expr(a, None)?;
                let b = match &t {
                    Tipe::Bentuk(b) => self.bentuk.get(b),
                    _ => None,
                };
                b.and_then(|b| b.iter().find(|x| x.0 == *n))
                    .map(|x| x.1.clone())
                    .ok_or_else(|| pos.galat(format!("{} tidak punya bidang '{}'", t, n)))?
            }
            E::Panggil(n, arg) => {
                if let Some((a, b)) = n.clone().split_once('.') {
                    if self.cari(a).is_some() {
                        arg.insert(0, Expr { k: E::Nama(a.to_string()), pos: pos.clone(), tipe: K });
                        *n = b.to_string();
                    } else if self.fungsi.contains_key(&format!("{}${}", a, b)) {
                        *n = format!("{}${}", a, b);
                    } else if self.fungsi.contains_key(b) && self.ruang.values().any(|r| r == a) {
                        *n = b.to_string();
                    } else {
                        return Err(pos.galat(format!("'{}' bukan variabel atau ruang yang punya '{}'", a, b)));
                    }
                }
                // di dalam suatu ruang, fungsi ruang itu didahulukan
                let ruang = self.ruang.get(&*pos.berkas).cloned().unwrap_or_else(|| "Umum".into());
                let sendiri = format!("{}${}", ruang, n);
                if self.fungsi.contains_key(&sendiri) {
                    *n = sendiri;
                } else if !self.fungsi.contains_key(n.as_str()) {
                    let akhiran = format!("${}", n);
                    if self.fungsi.keys().any(|k| k.ends_with(&akhiran)) {
                        return Err(pos.galat(format!("'{}' ada di beberapa ruang; tulis NamaRuang.{}(...)", n, n)));
                    }
                }
                let n = n.clone();
                self.panggil(&n, arg, &pos)?
            }
        };
        e.tipe = t.clone();
        Ok(t)
    }

    fn panggil(&mut self, n: &str, arg: &mut [Expr], pos: &Posisi) -> R<Tipe> {
        let jumlah = |k: usize, ada: usize| {
            if k == ada {
                Ok(())
            } else {
                Err(pos.galat(format!("'{}' butuh {} argumen, diberikan {}", n, k, ada)))
            }
        };
        let tanda = if let Some(b) = self.bentuk.get(n) {
            Some((b.iter().map(|x| x.1.clone()).collect(), Tipe::Bentuk(n.to_string())))
        } else {
            self.fungsi.get(n).cloned().or_else(|| bawaan(n))
        };
        if let Some((param, hasil)) = tanda {
            jumlah(param.len(), arg.len())?;
            for (a, t) in arg.iter_mut().zip(&param) {
                self.harus(a, t)?;
            }
            return Ok(hasil);
        }
        match n {
            "cetak" | "teks" => {
                jumlah(1, arg.len())?;
                if self.expr(&mut arg[0], None)? == K {
                    return Err(pos.galat("nilai Kosong tidak bisa dicetak"));
                }
                Ok(if n == "cetak" { K } else { T })
            }
            "angka" | "desimal" => {
                jumlah(1, arg.len())?;
                let t = self.expr(&mut arg[0], None)?;
                if !matches!(t, Tipe::Angka | Tipe::Desimal | Tipe::Teks) {
                    return Err(pos.galat(format!("tidak bisa mengubah {} menjadi angka", t)));
                }
                Ok(if n == "angka" { A } else { D })
            }
            "panjang" => {
                jumlah(1, arg.len())?;
                match self.expr(&mut arg[0], None)? {
                    Tipe::Daftar(_) | Tipe::Teks | Tipe::Biner => Ok(A),
                    t => Err(pos.galat(format!("{} tidak punya panjang", t))),
                }
            }
            "tambah" => {
                jumlah(2, arg.len())?;
                let t = self.expr(&mut arg[0], None)?;
                self.pastikan_boleh_ubah(&arg[0])?;
                match t {
                    Tipe::Daftar(x) => self.harus(&mut arg[1], &x).map(|_| K),
                    t => Err(pos.galat(format!("tambah butuh Daftar, ditemukan {}", t))),
                }
            }
            "web_rute" | "web_layani" => {
                let geser = if n == "web_layani" { 1 } else { 0 };
                jumlah(3 + geser, arg.len())?;
                if geser == 1 {
                    self.harus(&mut arg[0], &A)?;
                }
                self.harus(&mut arg[geser], &T)?;
                let t = self.expr(&mut arg[geser + 1], None)?;
                if t != T && t != BIN {
                    return Err(pos.galat("konten web harus Teks atau Biner"));
                }
                self.harus(&mut arg[geser + 2], &T)?;
                Ok(K)
            }
            _ => Err(pos.galat(format!("fungsi '{}' tidak dikenal", n))),
        }
    }
}

fn ada_hentikan(b: &[Stmt]) -> bool {
    b.iter().any(|s| match &s.k {
        S::Hentikan => true,
        S::Jika(_, a, b) | S::Coba(a, _, b) => ada_hentikan(a) || ada_hentikan(b),
        S::Cocok(_, l) => l.iter().any(|x| ada_hentikan(&x.1)),
        _ => false,
    })
}

fn selalu_kembali(b: &[Stmt]) -> bool {
    b.iter().any(|s| match &s.k {
        S::Kembali(_) => true,
        S::Jika(_, a, b) => selalu_kembali(a) && selalu_kembali(b),
        S::Cocok(_, l) => l.iter().any(|x| x.0.is_none()) && l.iter().all(|x| selalu_kembali(&x.1)),
        S::UlangSelama(c, b) => matches!(c.k, E::Logika(true)) && !ada_hentikan(b),
        _ => false,
    })
}
