//! Backend JavaScript untuk `--target web`.
use crate::parser::*;
use crate::pemeriksa::Pemeriksa;
use std::fmt::Write;

const RUNTIME: &str = include_str!("runtime/web_rt.js");

fn teks_js(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                o.push('\\');
                o.push(c);
            }
            c if (c as u32) < 32 || c == '\u{2028}' || c == '\u{2029}' || c == '<' => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

struct Js<'a> {
    p: &'a Pemeriksa,
}

impl Js<'_> {
    /// deskripsi tipe untuk cl.teks
    fn desk(&self, t: &Tipe) -> String {
        match t {
            Tipe::Angka => "\"i\"".into(),
            Tipe::Desimal => "\"d\"".into(),
            Tipe::Logika => "\"b\"".into(),
            Tipe::Biner => "\"bin\"".into(),
            Tipe::Daftar(x) => format!("[\"D\",{}]", self.desk(x)),
            Tipe::Bentuk(n) => {
                // bidang daftar bertipe sama tidak diurai lagi (hindari rekursi tak berujung)
                let f: Vec<String> = self.p.bentuk[n]
                    .iter()
                    .map(|(k, t)| {
                        let d = if matches!(t, Tipe::Daftar(x) if **x == Tipe::Bentuk(n.clone())) {
                            "\"s\"".into()
                        } else {
                            self.desk(t)
                        };
                        format!("[\"{}\",{}]", k, d)
                    })
                    .collect();
                format!("[\"B\",\"{}\",[{}]]", n, f.join(","))
            }
            _ => "\"s\"".into(),
        }
    }

    fn nilai(&self, e: &Expr) -> String {
        let s = self.expr(e);
        if matches!(e.k, E::Nama(_) | E::Indeks(..) | E::Bidang(..))
            && matches!(e.tipe, Tipe::Daftar(_) | Tipe::Bentuk(_))
        {
            format!("cl.salin({})", s)
        } else {
            s
        }
    }

    fn ke_teks(&self, e: &Expr) -> String {
        if e.tipe == Tipe::Teks {
            self.expr(e)
        } else {
            format!("cl.teks({}, {})", self.expr(e), self.desk(&e.tipe))
        }
    }

    fn expr(&self, e: &Expr) -> String {
        match &e.k {
            E::Angka(n) => n.to_string(),
            E::Desimal(n) => format!("{:?}", n),
            E::Teks(s) => teks_js(s),
            E::Logika(b) => b.to_string(),
            E::Nama(n) => format!("u_{}", n),
            E::Daftar(v) => format!(
                "[{}]",
                v.iter()
                    .map(|x| self.nilai(x))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            E::Uner(op, x) => format!("({}({}))", if *op == "-" { "-" } else { "!" }, self.expr(x)),
            E::Biner(op, a, b) => {
                if e.tipe == Tipe::Teks {
                    return format!("({} + {})", self.ke_teks(a), self.ke_teks(b));
                }
                let (x, y) = (self.expr(a), self.expr(b));
                match *op {
                    "/" if e.tipe == Tipe::Angka => format!("cl.bagi({}, {})", x, y),
                    "%" => format!("cl.sisa({}, {})", x, y),
                    "==" => format!("({} === {})", x, y),
                    "!=" => format!("({} !== {})", x, y),
                    "dan" => format!("({} && {})", x, y),
                    "atau" => format!("({} || {})", x, y),
                    _ => format!("({} {} {})", x, op, y),
                }
            }
            E::Indeks(a, i) => {
                let a = self.expr(a);
                format!("{a}[cl.di({a}, {})]", self.expr(i))
            }
            E::Bidang(a, n) => format!("{}.{}", self.expr(a), n),
            E::Panggil(n, arg) => {
                if let Some(b) = self.p.bentuk.get(n) {
                    let f: Vec<String> = b
                        .iter()
                        .zip(arg)
                        .map(|(f, a)| format!("{}: {}", f.0, self.nilai(a)))
                        .collect();
                    return format!("({{{}}})", f.join(", "));
                }
                let v: Vec<String> = arg.iter().map(|a| self.expr(a)).collect();
                if self.p.fungsi.contains_key(n) {
                    return format!("(await f_{}({}))", n, v.join(", "));
                }
                match n.as_str() {
                    "cetak" => format!("cl.cetak({})", self.ke_teks(&arg[0])),
                    "teks" => self.ke_teks(&arg[0]),
                    "tambah" => format!("{}.push({})", v[0], self.nilai(&arg[1])),
                    "perintah_sistem" | "perintah_keluaran" | "baca_berkas" | "tulis_berkas"
                    | "hapus_berkas" | "daftar_berkas" | "baca_biner" | "tulis_biner" => {
                        format!(
                            "(()=>{{throw new Error(\"{} tidak tersedia di browser\")}})()",
                            n
                        )
                    }
                    "game_berjalan" | "jeda" | "http_ambil" | "http_kirim" => {
                        format!("(await cl.{}({}))", n, v.join(", "))
                    }
                    _ => format!("cl.{}({})", n, v.join(", ")),
                }
            }
        }
    }

    fn blok(&self, b: &[Stmt], out: &mut String, n: &mut u32) {
        for s in b {
            self.stmt(s, false, out, n);
        }
    }

    fn stmt(&self, s: &Stmt, global: bool, out: &mut String, n: &mut u32) {
        match &s.k {
            S::Deklarasi { nama, nilai, .. } => {
                if global {
                    let _ = writeln!(out, "u_{} = {};", nama, self.nilai(nilai));
                } else {
                    *n += 1;
                    let _ = writeln!(
                        out,
                        "const t{n} = {};\nlet u_{} = t{n};",
                        self.nilai(nilai),
                        nama
                    );
                }
            }
            S::Ubah(t, v) => {
                let _ = writeln!(out, "{} = {};", self.expr(t), self.nilai(v));
            }
            S::Ekspr(e) => {
                let _ = writeln!(out, ";{};", self.expr(e));
            }
            S::Jika(c, ya, tidak) => {
                let _ = writeln!(out, "if ({}) {{", self.expr(c));
                self.blok(ya, out, n);
                out.push_str("} else {\n");
                self.blok(tidak, out, n);
                out.push_str("}\n");
            }
            S::Cocok(x, lengan) => {
                *n += 1;
                let t = *n;
                let _ = writeln!(out, "{{ const t{t} = {}; let s{t} = false;", self.expr(x));
                for (pola, aksi) in lengan {
                    let syarat = pola
                        .as_ref()
                        .map_or("true".into(), |p| format!("t{} === {}", t, self.expr(p)));
                    let _ = writeln!(out, "if (!s{t} && ({syarat})) {{ s{t} = true;");
                    self.blok(aksi, out, n);
                    out.push_str("}\n");
                }
                out.push_str("}\n");
            }
            S::UlangKali(x, b) => {
                *n += 1;
                let t = *n;
                let _ = writeln!(
                    out,
                    "for (let i{t} = 0, n{t} = {}; i{t} < n{t}; i{t}++) {{",
                    self.expr(x)
                );
                self.blok(b, out, n);
                out.push_str("}\n");
            }
            S::UlangSelama(c, b) => {
                let _ = writeln!(out, "while ({}) {{", self.expr(c));
                self.blok(b, out, n);
                out.push_str("}\n");
            }
            S::Kembali(v) => {
                let _ = writeln!(
                    out,
                    "return {};",
                    v.as_ref().map_or(String::new(), |e| self.nilai(e))
                );
            }
            S::Hentikan => out.push_str("break;\n"),
            S::Lanjut => out.push_str("continue;\n"),
        }
    }
}

pub fn hasilkan(p: &Program, periksa: &Pemeriksa) -> Result<String, String> {
    let js = Js { p: periksa };
    let mut o = String::from(RUNTIME);
    let mut n = 0;
    for a in &p.aset {
        let isi = std::fs::read(&a.jalur).map_err(|e| a.pos.galat(e))?;
        let b: Vec<String> = isi.iter().map(|x| x.to_string()).collect();
        let _ = writeln!(o, "const u_{} = new Uint8Array([{}]);", a.nama, b.join(","));
    }
    for s in &p.utama {
        if let S::Deklarasi { nama, .. } = &s.k {
            let _ = writeln!(o, "let u_{};", nama);
        }
    }
    for f in &p.fungsi {
        let param: Vec<String> = f.param.iter().map(|x| format!("u_{}", x.0)).collect();
        let _ = writeln!(o, "async function f_{}({}) {{", f.nama, param.join(", "));
        js.blok(&f.badan, &mut o, &mut n);
        o.push_str("}\n");
    }
    o.push_str("(async () => {\n");
    for s in &p.utama {
        js.stmt(s, true, &mut o, &mut n);
    }
    if p.fungsi.iter().any(|f| f.nama == "utama") {
        o.push_str("await f_utama();\n");
    }
    o.push_str("})().catch((e) => cl.cetak(\"galat: \" + e.message));\n");
    Ok(o)
}
