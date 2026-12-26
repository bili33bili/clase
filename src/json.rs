//! Pembaca JSON kecil untuk REPL (perilaku sama dengan runtime C).

fn ws(s: &[u8], mut i: usize) -> usize {
    while i < s.len() && s[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

/// `i` menunjuk '"'; mengembalikan isi dan posisi sesudahnya.
fn teks(s: &[u8], mut i: usize) -> (String, usize) {
    let mut o = Vec::new();
    let mut unit: Vec<u16> = Vec::new();
    i += 1;
    while i < s.len() && s[i] != b'"' {
        if s[i] == b'\\' && i + 1 < s.len() {
            i += 1;
            if s[i] == b'u' {
                if let Some(u) = s.get(i + 1..i + 5).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u16::from_str_radix(h, 16).ok()) {
                    unit.push(u);
                    i += 5;
                    continue;
                }
            }
        }
        o.extend(String::from_utf16_lossy(&unit).bytes());
        unit.clear();
        o.push(match s[i - 1] {
            b'\\' => match s[i] {
                b'n' => b'\n',
                b't' => b'\t',
                b'r' => b'\r',
                c => c,
            },
            _ => s[i],
        });
        i += 1;
    }
    o.extend(String::from_utf16_lossy(&unit).bytes());
    (String::from_utf8_lossy(&o).into_owned(), (i + 1).min(s.len()))
}

fn lewati(s: &[u8], mut i: usize) -> usize {
    let mut dalam = 0;
    i = ws(s, i);
    while i < s.len() {
        match s[i] {
            b'"' => {
                i = teks(s, i).1;
                if dalam == 0 {
                    return i;
                }
                continue;
            }
            b'{' | b'[' => dalam += 1,
            b'}' | b']' => {
                if dalam == 0 {
                    return i;
                }
                dalam -= 1;
                if dalam == 0 {
                    return i + 1;
                }
            }
            b',' if dalam == 0 => return i,
            _ => {}
        }
        i += 1;
    }
    i
}

fn cari(s: &[u8], jalur: &str) -> Option<String> {
    let mut i = ws(s, 0);
    for k in jalur.split('.').filter(|k| !k.is_empty()) {
        match *s.get(i)? {
            b'{' => {
                i = ws(s, i + 1);
                loop {
                    if *s.get(i)? != b'"' {
                        return None;
                    }
                    let (kunci, j) = teks(s, i);
                    i = ws(s, j);
                    if *s.get(i)? != b':' {
                        return None;
                    }
                    i = ws(s, i + 1);
                    if kunci == k {
                        break;
                    }
                    i = ws(s, lewati(s, i));
                    if *s.get(i)? != b',' {
                        return None;
                    }
                    i = ws(s, i + 1);
                }
            }
            b'[' => {
                i = ws(s, i + 1);
                for _ in 0..k.parse::<usize>().ok()? {
                    i = ws(s, lewati(s, i));
                    if *s.get(i)? != b',' {
                        return None;
                    }
                    i = ws(s, i + 1);
                }
                if *s.get(i)? == b']' {
                    return None;
                }
            }
            _ => return None,
        }
    }
    if s.get(i) == Some(&b'"') {
        return Some(teks(s, i).0);
    }
    Some(String::from_utf8_lossy(&s[i..lewati(s, i)]).trim_end().to_string())
}

pub fn ambil(json: &str, jalur: &str) -> String {
    cari(json.as_bytes(), jalur).unwrap_or_default()
}

/// Kalkulator ekspresi (perilaku sama dengan runtime C); NaN bila tidak valid.
pub fn hitung(s: &str) -> f64 {
    struct H<'a>(&'a [u8], usize, u32);
    impl H<'_> {
        fn ambil(&mut self, c: u8) -> bool {
            while self.0.get(self.1) == Some(&b' ') {
                self.1 += 1;
            }
            let ya = self.0.get(self.1) == Some(&c);
            if ya {
                self.1 += 1;
            }
            ya
        }
        fn dasar(&mut self) -> f64 {
            self.2 += 1;
            if self.2 > 200 {
                return f64::NAN;
            }
            let v = if self.ambil(b'-') {
                -self.pangkat()
            } else if self.ambil(b'+') {
                self.pangkat()
            } else if self.ambil(b'(') {
                let v = self.tambah();
                if self.ambil(b')') {
                    v
                } else {
                    f64::NAN
                }
            } else {
                let a = self.1;
                while self.0.get(self.1).map_or(false, |c| c.is_ascii_digit() || *c == b'.') {
                    self.1 += 1;
                }
                std::str::from_utf8(&self.0[a..self.1]).ok().and_then(|x| x.parse().ok()).unwrap_or(f64::NAN)
            };
            self.2 -= 1;
            v
        }
        fn pangkat(&mut self) -> f64 {
            let v = self.dasar();
            if self.ambil(b'^') {
                v.powf(self.pangkat())
            } else {
                v
            }
        }
        fn kali(&mut self) -> f64 {
            let mut v = self.pangkat();
            loop {
                if self.ambil(b'*') {
                    v *= self.pangkat();
                } else if self.ambil(b'/') {
                    v /= self.pangkat();
                } else if self.ambil(b'%') {
                    v %= self.pangkat();
                } else {
                    return v;
                }
            }
        }
        fn tambah(&mut self) -> f64 {
            let mut v = self.kali();
            loop {
                if self.ambil(b'+') {
                    v += self.kali();
                } else if self.ambil(b'-') {
                    v -= self.kali();
                } else {
                    return v;
                }
            }
        }
    }
    let mut h = H(s.as_bytes(), 0, 0);
    let v = h.tambah();
    h.ambil(b' ');
    if h.1 == s.len() {
        v
    } else {
        f64::NAN
    }
}
