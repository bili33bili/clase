//! Backend C99 lintas platform.
use crate::parser::*;
use crate::pemeriksa::Pemeriksa;
use std::collections::BTreeSet;
use std::fmt::Write;

const RUNTIME: &str = include_str!("runtime/clase_rt.c");
const RUNTIME_GAME: &str = include_str!("runtime/game_rt.c");
const RUNTIME_APL: &str = include_str!("runtime/aplikasi_rt.c");

pub struct AsetWeb {
    pub rute: String,
    pub isi: Vec<u8>,
}

pub fn mime(jalur: &str) -> &'static str {
    match jalur.rsplit('.').next().unwrap_or("") {
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" => "application/javascript",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

fn teks_c(s: &str) -> String {
    let mut o = String::from("\"");
    for b in s.bytes() {
        match b {
            b'"' | b'\\' | b'?' => {
                o.push('\\');
                o.push(b as char);
            }
            32..=126 => o.push(b as char),
            _ => {
                let _ = write!(o, "\\{:03o}", b);
            }
        }
    }
    o.push('"');
    o
}

fn larik(nama: &str, isi: &[u8], out: &mut String) {
    let _ = write!(out, "static const unsigned char {}[] = {{", nama);
    for (i, b) in isi.iter().enumerate() {
        if i % 24 == 0 {
            out.push('\n');
        }
        let _ = write!(out, "{},", b);
    }
    out.push_str("0};\n");
}

fn sandi(t: &Tipe) -> String {
    match t {
        Tipe::Angka => "i".into(),
        Tipe::Desimal => "d".into(),
        Tipe::Teks => "s".into(),
        Tipe::Logika => "b".into(),
        Tipe::Biner => "bin".into(),
        Tipe::Kosong => "v".into(),
        Tipe::Daftar(x) => format!("D_{}", sandi(x)),
        Tipe::Bentuk(n) => format!("B_{}", n),
    }
}

fn tc(t: &Tipe) -> String {
    match t {
        Tipe::Angka => "int64_t".into(),
        Tipe::Desimal => "double".into(),
        Tipe::Teks => "CTeks".into(),
        Tipe::Logika => "bool".into(),
        Tipe::Biner => "CBiner".into(),
        Tipe::Kosong => "void".into(),
        Tipe::Daftar(_) => "CDaftar *".into(),
        Tipe::Bentuk(n) => format!("B_{}", n),
    }
}

struct Gen<'a> {
    periksa: &'a Pemeriksa,
    /// tipe majemuk yang butuh fungsi bantu
    pakai: BTreeSet<Tipe>,
    n: u32,
    /// fungsi berisi `coba`: variabel lokal harus volatile (aturan setjmp)
    volatil: bool,
}

impl Gen<'_> {
    fn catat(&mut self, t: &Tipe) {
        match t {
            Tipe::Daftar(x) => {
                if self.pakai.insert(t.clone()) {
                    self.catat(x);
                }
            }
            Tipe::Bentuk(n) => {
                if self.pakai.insert(t.clone()) {
                    for (_, x) in self.periksa.bentuk[n].clone() {
                        self.catat(&x);
                    }
                }
            }
            _ => {}
        }
    }

    fn punya_daftar(&self, t: &Tipe) -> bool {
        match t {
            Tipe::Daftar(_) => true,
            Tipe::Bentuk(n) => self.periksa.bentuk[n].iter().any(|(_, x)| self.punya_daftar(x)),
            _ => false,
        }
    }

    /// Ekspresi yang disimpan: salin bila berasal dari variabel (semantik nilai).
    fn nilai(&mut self, e: &Expr) -> String {
        let s = self.expr(e);
        if matches!(e.k, E::Nama(_) | E::Indeks(..) | E::Bidang(..)) && self.punya_daftar(&e.tipe) {
            self.catat(&e.tipe);
            format!("cl_salin_{}({})", sandi(&e.tipe), s)
        } else {
            s
        }
    }

    fn ke_teks(&mut self, e: &Expr) -> String {
        let s = self.expr(e);
        if e.tipe == Tipe::Teks {
            return s;
        }
        self.catat(&e.tipe);
        format!("cl_ts_{}({})", sandi(&e.tipe), s)
    }

    fn expr(&mut self, e: &Expr) -> String {
        let baris = e.pos.baris;
        match &e.k {
            E::Angka(n) => format!("INT64_C({})", n),
            E::Desimal(d) => format!("{:?}", d),
            E::Teks(s) => teks_c(s),
            E::Logika(b) => b.to_string(),
            E::Nama(n) => format!("u_{}", n),
            E::Daftar(v) => {
                self.catat(&e.tipe);
                let Tipe::Daftar(x) = &e.tipe else { unreachable!() };
                let mut s = format!("cl_daftar(sizeof({}))", tc(x));
                for a in v {
                    s = format!("cl_dorong_{}({}, {})", sandi(&e.tipe), s, self.nilai(a));
                }
                s
            }
            E::Uner(op, x) => {
                let s = self.expr(x);
                if *op == "-" {
                    format!("(-({}))", s)
                } else {
                    format!("(!({}))", s)
                }
            }
            E::Biner(op, a, b) => {
                if e.tipe == Tipe::Teks {
                    return format!("cl_gabung({}, {})", self.ke_teks(a), self.ke_teks(b));
                }
                let (x, y) = (self.expr(a), self.expr(b));
                match *op {
                    "/" if e.tipe == Tipe::Angka => format!("cl_bagi({}, {}, {})", x, y, baris),
                    "%" => format!("cl_sisa({}, {}, {})", x, y, baris),
                    "==" if a.tipe == Tipe::Teks => format!("cl_sama({}, {})", x, y),
                    "!=" if a.tipe == Tipe::Teks => format!("(!cl_sama({}, {}))", x, y),
                    "dan" => format!("({} && {})", x, y),
                    "atau" => format!("({} || {})", x, y),
                    _ => format!("({} {} {})", x, op, y),
                }
            }
            E::Indeks(a, i) => {
                let (a, i) = (self.expr(a), self.expr(i));
                format!("(*({} *)cl_di({}, {}, {}))", tc(&e.tipe), a, i, baris)
            }
            E::Bidang(a, n) => format!("({}).m_{}", self.expr(a), n),
            E::Panggil(n, arg) => self.panggil(e, n, arg),
        }
    }

    fn panggil(&mut self, e: &Expr, n: &str, arg: &[Expr]) -> String {
        if self.periksa.bentuk.contains_key(n) {
            self.catat(&e.tipe);
            let v: Vec<String> = arg.iter().map(|a| self.nilai(a)).collect();
            return format!("((B_{}){{{}}})", n, v.join(", "));
        }
        if self.periksa.fungsi.contains_key(n) {
            let v: Vec<String> = arg.iter().map(|a| self.expr(a)).collect();
            return format!("f_{}({})", n, v.join(", "));
        }
        match n {
            "cetak" => format!("cl_cetak({})", self.ke_teks(&arg[0])),
            "teks" => self.ke_teks(&arg[0]),
            "angka" | "desimal" => format!("cl_{}_{}({})", n, sandi(&arg[0].tipe), self.expr(&arg[0])),
            "panjang" => {
                let s = self.expr(&arg[0]);
                match arg[0].tipe {
                    Tipe::Teks => format!("((int64_t)strlen({}))", s),
                    Tipe::Biner => format!("({}).n", s),
                    _ => format!("({})->n", s),
                }
            }
            "tambah" => {
                let l = self.expr(&arg[0]);
                self.catat(&arg[0].tipe);
                format!("cl_dorong_{}({}, {})", sandi(&arg[0].tipe), l, self.nilai(&arg[1]))
            }
            "web_rute" | "web_layani" => {
                let geser = if n == "web_layani" { 1 } else { 0 };
                let mut awal = String::new();
                if geser == 1 {
                    awal = format!("{}, ", self.expr(&arg[0]));
                }
                let rute = self.expr(&arg[geser]);
                let isi = self.expr(&arg[geser + 1]);
                let mime = self.expr(&arg[geser + 2]);
                let (d, panjang) = if arg[geser + 1].tipe == Tipe::Biner {
                    (format!("({}).d", isi), format!("({}).n", isi))
                } else {
                    (isi.clone(), format!("(int64_t)strlen({})", isi))
                };
                format!("cl_{}({}{}, {}, {}, {})", n, awal, rute, d, panjang, mime)
            }
            _ => {
                let v: Vec<String> = arg.iter().map(|a| self.expr(a)).collect();
                format!("cl_{}({})", n, v.join(", "))
            }
        }
    }

    fn blok(&mut self, b: &[Stmt], out: &mut String) {
        for s in b {
            self.stmt(s, false, out);
        }
    }

    fn stmt(&mut self, s: &Stmt, global: bool, out: &mut String) {
        match &s.k {
            S::Deklarasi { nama, tipe, nilai, .. } => {
                self.catat(tipe);
                let v = self.nilai(nilai);
                if global {
                    let _ = writeln!(out, "u_{} = {};", nama, v);
                } else {
                    // lewat variabel sementara agar `ubah x = x + 1` pada bayangan tetap benar
                    self.n += 1;
                    let _ = writeln!(out, "{} t{} = {};\n{}{} u_{} = t{};", tc(tipe), self.n, v, tc(tipe), if self.volatil { " volatile" } else { "" }, nama, self.n);
                }
            }
            S::Ubah(t, v) => {
                // nilai dihitung dulu: ia boleh memperbesar daftar yang menjadi tujuan
                self.n += 1;
                let (n, jenis, v) = (self.n, tc(&t.tipe), self.nilai(v));
                let t = self.expr(t);
                let _ = writeln!(out, "{{ {jenis} t{n} = {v}; {t} = t{n}; }}");
            }
            S::Ekspr(e) => {
                let v = self.expr(e);
                let _ = writeln!(out, "(void)({});", v);
            }
            S::Jika(c, ya, tidak) => {
                let _ = writeln!(out, "if ({}) {{", self.expr(c));
                self.blok(ya, out);
                out.push_str("} else {\n");
                self.blok(tidak, out);
                out.push_str("}\n");
            }
            S::Cocok(n, lengan) => {
                self.n += 1;
                let t = self.n;
                let v = self.expr(n);
                // flag, bukan switch, agar `hentikan` mengenai perulangan luar
                let _ = writeln!(out, "{{ {} t{} = {}; bool s{} = false; (void)t{};", tc(&n.tipe), t, v, t, t);
                for (pola, aksi) in lengan {
                    let syarat = match pola {
                        Some(p) if n.tipe == Tipe::Teks => format!("cl_sama(t{}, {})", t, self.expr(p)),
                        Some(p) => format!("t{} == {}", t, self.expr(p)),
                        None => "true".into(),
                    };
                    let _ = writeln!(out, "if (!s{} && ({})) {{ s{} = true;", t, syarat, t);
                    self.blok(aksi, out);
                    out.push_str("}\n");
                }
                // bantu kompiler C: semua jalur sudah kembali bila ada `_`
                out.push_str("}\n");
            }
            S::UlangKali(n, b) => {
                self.n += 1;
                let t = self.n;
                let v = self.expr(n);
                let _ = writeln!(out, "for (int64_t i{t} = 0, n{t} = {v}; i{t} < n{t}; i{t}++) {{");
                self.blok(b, out);
                out.push_str("}\n");
            }
            S::UlangSelama(c, b) => {
                let _ = writeln!(out, "while ({}) {{", self.expr(c));
                self.blok(b, out);
                out.push_str("}\n");
            }
            S::Kembali(v) => match v {
                Some(e) => {
                    let _ = writeln!(out, "return {};", self.nilai(e));
                }
                None => out.push_str("return;\n"),
            },
            S::Latar(e) => {
                if let E::Panggil(n, arg) = &e.k {
                    out.push_str("{\n");
                    let mut nama = Vec::new();
                    for a in arg {
                        self.n += 1;
                        let v = self.nilai(a);
                        let _ = writeln!(out, "{} t{} = {};", tc(&a.tipe), self.n, v);
                        nama.push(format!("t{}", self.n));
                    }
                    let _ = writeln!(out, "int mode = cl_latar();\nif (mode) {{ f_{}({}); cl_latar_selesai(mode); }}\n}}", n, nama.join(", "));
                }
            }
            S::Coba(badan, nama, tangani) => {
                out.push_str("if (setjmp(cl_lompat[cl_coba_masuk()]) == 0) {\n");
                self.blok(badan, out);
                out.push_str("cl_nlompat--;\n} else {\n");
                let _ = writeln!(out, "CTeks{} u_{} = cl_salin_teks(cl_pesan, strlen(cl_pesan));", if self.volatil { " volatile" } else { "" }, nama);
                self.blok(tangani, out);
                out.push_str("}\n");
            }
            S::Hentikan => out.push_str("break;\n"),
            S::Lanjut => out.push_str("continue;\n"),
        }
    }

    fn nol(&mut self, t: &Tipe) -> String {
        match t {
            Tipe::Teks => "\"\"".into(),
            Tipe::Biner => "(CBiner){(const unsigned char *)\"\", 0}".into(),
            Tipe::Daftar(x) => format!("cl_daftar(sizeof({}))", tc(x)),
            Tipe::Bentuk(n) => {
                let v: Vec<String> = self.periksa.bentuk[n].clone().iter().map(|x| self.nol(&x.1)).collect();
                format!("(B_{}){{{}}}", n, v.join(", "))
            }
            _ => "0".into(),
        }
    }

    /// Fungsi bantu (teks, salin, dorong) untuk setiap tipe majemuk yang dipakai.
    fn bantu(&mut self) -> (String, String) {
        let (mut proto, mut isi) = (String::new(), String::new());
        for t in self.pakai.clone() {
            let (s, c) = (sandi(&t), tc(&t));
            let _ = writeln!(proto, "static CTeks cl_ts_{s}({c});\nstatic {c} cl_salin_{s}({c});");
            match &t {
                Tipe::Daftar(x) => {
                    let (xs, xc) = (sandi(x), tc(x));
                    let kutip = if **x == Tipe::Teks { ("cl_bufs(&b, \"\\\"\");", "cl_bufs(&b, \"\\\"\");") } else { ("", "") };
                    let salin = if self.punya_daftar(x) { format!("cl_salin_{}(v)", xs) } else { "v".into() };
                    let _ = writeln!(proto, "static CDaftar *cl_dorong_{s}(CDaftar *, {xc});");
                    let _ = writeln!(isi, "static CDaftar *cl_dorong_{s}(CDaftar *l, {xc} v) {{ cl_tambah(l, &v); return l; }}");
                    let _ = writeln!(isi, "static CTeks cl_ts_{s}(CDaftar *l) {{ CBuf b = {{0}}; cl_bufs(&b, \"[\");\nfor (int64_t i = 0; i < l->n; i++) {{ if (i) cl_bufs(&b, \", \"); {}cl_bufs(&b, cl_ts_{xs}((({xc} *)l->d)[i])); {} }}\ncl_bufs(&b, \"]\"); return b.d; }}", kutip.0, kutip.1);
                    let _ = writeln!(isi, "static CDaftar *cl_salin_{s}(CDaftar *l) {{ CDaftar *r = cl_daftar(l->uk);\nfor (int64_t i = 0; i < l->n; i++) {{ {xc} v = (({xc} *)l->d)[i]; {xc} w = {salin}; cl_tambah(r, &w); }} return r; }}");
                }
                Tipe::Bentuk(n) => {
                    let bidang = self.periksa.bentuk[n].clone();
                    let _ = write!(isi, "static CTeks cl_ts_{s}({c} v) {{ CBuf b = {{0}}; cl_bufs(&b, \"{n}(\");\n");
                    for (i, (f, ft)) in bidang.iter().enumerate() {
                        let _ = writeln!(isi, "cl_bufs(&b, \"{}{f}: \"); cl_bufs(&b, cl_ts_{}(v.m_{f}));", if i > 0 { ", " } else { "" }, sandi(ft));
                    }
                    isi.push_str("cl_bufs(&b, \")\"); return b.d; }\n");
                    let _ = write!(isi, "static {c} cl_salin_{s}({c} v) {{\n");
                    for (f, ft) in &bidang {
                        if self.punya_daftar(ft) {
                            let _ = writeln!(isi, "v.m_{f} = cl_salin_{}(v.m_{f});", sandi(ft));
                        }
                    }
                    isi.push_str("return v; }\n");
                }
                _ => {}
            }
        }
        (proto, isi)
    }
}

fn ada_coba(b: &[Stmt]) -> bool {
    b.iter().any(|s| match &s.k {
        S::Coba(..) => true,
        S::Jika(_, a, b) => ada_coba(a) || ada_coba(b),
        S::Cocok(_, l) => l.iter().any(|x| ada_coba(&x.1)),
        S::UlangKali(_, b) | S::UlangSelama(_, b) => ada_coba(b),
        _ => false,
    })
}

fn urut_bentuk(n: &str, p: &Pemeriksa, sudah: &mut BTreeSet<String>, out: &mut String) {
    if !sudah.insert(n.to_string()) {
        return;
    }
    let bidang = &p.bentuk[n];
    for (_, t) in bidang {
        if let Tipe::Bentuk(x) = t {
            urut_bentuk(x, p, sudah, out);
        }
    }
    let _ = write!(out, "typedef struct {{ ");
    for (f, t) in bidang {
        let _ = write!(out, "{} m_{}; ", tc(t), f);
    }
    let _ = writeln!(out, "}} B_{};", n);
}

pub fn hasilkan(p: &Program, periksa: &Pemeriksa, web: &[AsetWeb]) -> Result<String, String> {
    let mut g = Gen { periksa, pakai: BTreeSet::new(), n: 0, volatil: false };

    let mut bentuk = String::new();
    let mut nama: Vec<&String> = periksa.bentuk.keys().collect();
    nama.sort();
    let mut sudah = BTreeSet::new();
    for n in nama {
        urut_bentuk(n, periksa, &mut sudah, &mut bentuk);
    }

    let mut data = String::new();
    for a in &p.aset {
        let isi = std::fs::read(&a.jalur).map_err(|e| a.pos.galat(format!("aset {}: {}", a.jalur.display(), e)))?;
        larik(&format!("A_{}", a.nama), &isi, &mut data);
        let _ = writeln!(data, "static const CBiner u_{n} = {{ A_{n}, {} }};", isi.len(), n = a.nama);
    }
    for (i, a) in web.iter().enumerate() {
        larik(&format!("W_{}", i), &a.isi, &mut data);
    }

    let mut utama = String::new();
    let mut globals = String::new();
    for s in &p.utama {
        if let S::Deklarasi { nama, tipe, .. } = &s.k {
            g.catat(tipe);
            let _ = writeln!(globals, "static {} u_{};", tc(tipe), nama);
            // nilai awal aman bila fungsi membaca global sebelum deklarasinya dijalankan
            let nol = g.nol(tipe);
            let _ = writeln!(utama, "cl_daftar_akar(&u_{n}, sizeof u_{n});", n = nama);
            let _ = writeln!(utama, "u_{} = {};", nama, nol);
        }
    }

    let mut proto = String::new();
    let mut fungsi = String::new();
    for f in &p.fungsi {
        for (_, t) in &f.param {
            g.catat(t);
        }
        g.catat(&f.hasil);
        let param: Vec<String> = f.param.iter().map(|(n, t)| format!("{} u_{}", tc(t), n)).collect();
        let kepala = format!("static {} f_{}({})", tc(&f.hasil), f.nama, if param.is_empty() { "void".into() } else { param.join(", ") });
        let _ = writeln!(proto, "{};", kepala);
        let _ = writeln!(fungsi, "{} {{", kepala);
        g.volatil = ada_coba(&f.badan);
        g.blok(&f.badan, &mut fungsi);
        if f.hasil != Tipe::Kosong {
            fungsi.push_str("cl_galat(0, \"fungsi tanpa nilai kembali\"); abort();\n");
        }
        fungsi.push_str("}\n");
    }

    g.volatil = ada_coba(&p.utama);
    for s in &p.utama {
        g.stmt(s, true, &mut utama);
    }
    if p.fungsi.iter().any(|f| f.nama == "utama") {
        utama.push_str("f_utama();\n");
    }
    utama.push_str("cl_tunggu_semua();\n");

    let mut daftar_web = String::new();
    for (i, a) in web.iter().enumerate() {
        let _ = writeln!(daftar_web, "cl_web_rute({}, W_{}, {}, \"{}\");", teks_c(&a.rute), i, a.isi.len(), mime(&a.rute));
    }

    let (proto_bantu, bantu) = g.bantu();
    Ok(format!(
        "{RUNTIME}\n{RUNTIME_GAME}\n{RUNTIME_APL}\n/* ===== program ===== */\n{bentuk}{proto_bantu}{data}{globals}{proto}{bantu}{fungsi}\
static void cl_program(void) {{\n{daftar_web}{utama}}}\nstatic void (*volatile cl_program_p)(void) = cl_program;\n\
int main(int argc, char **argv) {{\nvoid *dasar = 0; cl_dasar = (char *)&dasar;\ncl_argc = argc; cl_argv = argv;\ncl_program_p();\nreturn 0;\n}}\n"
    ))
}
