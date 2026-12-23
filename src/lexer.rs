//! Tokenizer Clase.

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Angka(i64),
    Desimal(f64),
    Teks(String),
    Nama(String),
    Kunci(&'static str),
    Sim(&'static str),
    Akhir,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub t: Tok,
    pub baris: u32,
    /// ada spasi / baris baru sebelum token
    pub spasi: bool,
    /// token pertama pada barisnya
    pub baru: bool,
}

pub const KATA_KUNCI: [&str; 21] = [
    "ruang",
    "pakai",
    "aset",
    "muat_aset",
    "bentuk",
    "fungsi",
    "kembali",
    "tetap",
    "ubah",
    "jika",
    "lain",
    "cocok",
    "ulang",
    "kali",
    "selama",
    "benar",
    "salah",
    "dan",
    "atau",
    "bukan",
    "hentikan",
];

const SIMBOL: [&str; 24] = [
    "::", "<-", "->", "~>", "==", "!=", "<=", ">=", "[", "]", "(", ")", ",", ".", "+", "-", "*",
    "/", "%", "<", ">", "=", ":", ";",
];

pub fn pindai(sumber: &str) -> Result<Vec<Token>, (u32, String)> {
    let c: Vec<char> = sumber.trim_start_matches('\u{feff}').chars().collect();
    let (mut i, mut baris) = (0usize, 1u32);
    let (mut spasi, mut baru) = (true, true);
    let mut hasil = Vec::new();
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' {
            baris += 1;
            i += 1;
            spasi = true;
            baru = true;
            continue;
        }
        if ch.is_whitespace() {
            i += 1;
            spasi = true;
            continue;
        }
        if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            continue;
        }
        let t = if ch.is_ascii_digit() {
            angka(&c, &mut i).map_err(|e| (baris, e))?
        } else if ch.is_alphabetic() || ch == '_' {
            let awal = i;
            while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            if i == awal {
                return Err((
                    baris,
                    format!(
                        "nama hanya boleh huruf ASCII, angka, dan _ (ditemukan '{}')",
                        ch
                    ),
                ));
            }
            let s: String = c[awal..i].iter().collect();
            if s == "lanjut" {
                Tok::Kunci("lanjut")
            } else {
                match KATA_KUNCI.iter().find(|k| **k == s) {
                    Some(k) => Tok::Kunci(k),
                    None => Tok::Nama(s),
                }
            }
        } else if ch == '"' {
            i += 1;
            let mut s = String::new();
            loop {
                match c.get(i) {
                    None | Some('\n') => {
                        return Err((baris, "teks belum ditutup dengan \"".into()))
                    }
                    Some('"') => break,
                    Some('\\') => {
                        i += 1;
                        s.push(match c.get(i) {
                            Some('n') => '\n',
                            Some('t') => '\t',
                            Some('r') => '\r',
                            Some('e') => '\u{1b}',
                            Some('"') => '"',
                            Some('\\') => '\\',
                            _ => return Err((baris, "escape teks tidak dikenal".into())),
                        });
                    }
                    Some(x) => s.push(*x),
                }
                i += 1;
            }
            i += 1;
            Tok::Teks(s)
        } else {
            let dua: String = c[i..(i + 2).min(c.len())].iter().collect();
            let s = SIMBOL
                .iter()
                .find(|s| dua.starts_with(**s))
                .ok_or_else(|| (baris, format!("karakter tidak dikenal '{}'", ch)))?;
            i += s.len();
            Tok::Sim(s)
        };
        // ';' hanya pemisah opsional
        if t != Tok::Sim(";") {
            hasil.push(Token {
                t,
                baris,
                spasi,
                baru,
            });
        }
        spasi = false;
        baru = false;
    }
    hasil.push(Token {
        t: Tok::Akhir,
        baris,
        spasi: true,
        baru: true,
    });
    Ok(hasil)
}

fn angka(c: &[char], i: &mut usize) -> Result<Tok, String> {
    if c[*i] == '0' && matches!(c.get(*i + 1), Some('x') | Some('X')) {
        *i += 2;
        let awal = *i;
        while *i < c.len() && c[*i].is_ascii_hexdigit() {
            *i += 1;
        }
        let s: String = c[awal..*i].iter().collect();
        return i64::from_str_radix(&s, 16)
            .map(Tok::Angka)
            .map_err(|_| "angka heksa tidak valid".into());
    }
    let mut s = String::new();
    let mut pecahan = false;
    while *i < c.len() {
        let x = c[*i];
        if x.is_ascii_digit() {
            s.push(x);
        } else if x == '.' && !pecahan && c.get(*i + 1).map_or(false, |d| d.is_ascii_digit()) {
            pecahan = true;
            s.push(x);
        } else if x != '_' {
            break;
        }
        *i += 1;
    }
    if pecahan {
        s.parse()
            .map(Tok::Desimal)
            .map_err(|_| "desimal tidak valid".into())
    } else {
        s.parse()
            .map(Tok::Angka)
            .map_err(|_| "angka terlalu besar".into())
    }
}

#[cfg(test)]
mod tests {
    use super::{pindai, Tok};

    #[test]
    fn memindai_kata_kunci_dan_nama() {
        let t = pindai("ubah nilai :: Angka = 12").unwrap();
        assert_eq!(t[0].t, Tok::Kunci("ubah"));
        assert_eq!(t[1].t, Tok::Nama("nilai".into()));
        assert_eq!(t[2].t, Tok::Sim("::"));
        assert_eq!(t[3].t, Tok::Nama("Angka".into()));
        assert_eq!(t[5].t, Tok::Angka(12));
    }

    #[test]
    fn memindai_string_escape_dan_komentar() {
        let t = pindai("cetak(\"baris\\nkedua\") // komentar\n").unwrap();
        assert_eq!(t[2].t, Tok::Teks("baris\nkedua".into()));
        assert_eq!(t[3].t, Tok::Sim(")"));
        assert_eq!(t[3].baris, 1);
    }

    #[test]
    fn memindai_angka_heksa_dan_desimal() {
        let t = pindai("0xFF 12.5").unwrap();
        assert_eq!(t[0].t, Tok::Angka(255));
        assert_eq!(t[1].t, Tok::Desimal(12.5));
    }

    #[test]
    fn menolak_karakter_tidak_dikenal() {
        assert!(pindai("cetak(@)").is_err());
    }
}
