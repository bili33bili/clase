/* ---------- teks & matematika ---------- */
static const char *cl_u8(const char *s, int64_t n) {
    while (*s && n > 0) { s++; while (((unsigned char)*s & 0xC0) == 0x80) s++; n--; }
    return s;
}
static CTeks cl_potong(CTeks s, int64_t mulai, int64_t n) {
    const char *a = cl_u8(s, mulai), *b = cl_u8(a, n);
    return cl_salin_teks(a, (size_t)(b - a));
}
static int64_t cl_cari(CTeks s, CTeks x) {
    const char *p = strstr(s, x);
    if (!p) return -1;
    int64_t n = 0;
    for (const char *q = s; q < p; q++) if (((unsigned char)*q & 0xC0) != 0x80) n++;
    return n;
}
static CTeks cl_ganti(CTeks s, CTeks a, CTeks b) {
    size_t n = strlen(a);
    if (!n) return s;
    CBuf o = {0};
    cl_bufs(&o, "");
    const char *p;
    while ((p = strstr(s, a))) { cl_buf(&o, s, (size_t)(p - s)); cl_bufs(&o, b); s = p + n; }
    cl_bufs(&o, s);
    return o.d;
}
static CTeks cl_ubah_huruf(CTeks s, char dari, char sampai, int geser) {
    char *o = (char *)cl_salin_teks(s, strlen(s));
    for (char *p = o; *p; p++) if (*p >= dari && *p <= sampai) *p = (char)(*p + geser);
    return o;
}
static CTeks cl_huruf_besar(CTeks s) { return cl_ubah_huruf(s, 'a', 'z', -32); }
static CTeks cl_huruf_kecil(CTeks s) { return cl_ubah_huruf(s, 'A', 'Z', 32); }
static CDaftar *cl_pisah(CTeks s, CTeks pemisah) {
    CDaftar *l = cl_daftar(sizeof(CTeks));
    size_t n = strlen(pemisah);
    const char *p;
    while (n && (p = strstr(s, pemisah))) {
        CTeks x = cl_salin_teks(s, (size_t)(p - s));
        cl_tambah(l, &x);
        s = p + n;
    }
    CTeks x = cl_salin_teks(s, strlen(s));
    cl_tambah(l, &x);
    return l;
}
static CTeks cl_env(CTeks n) { const char *v = getenv(n); return v ? cl_salin_teks(v, strlen(v)) : ""; }
static double cl_pangkat(double a, double b) { return pow(a, b); }
static int64_t cl_lantai(double a) { return (int64_t)floor(a); }
static int64_t cl_bulat(double a) { return (int64_t)llround(a); }
static double cl_mutlak(double a) { return fabs(a); }
static int64_t cl_waktu_ms(void) { return (int64_t)(cl_kini() * 1000.0); }

/* kalkulator ekspresi: + - * / % ^ dan kurung */
static const char *cl_h; static int cl_h_dalam;
static double cl_h_tambah(void);
static double cl_h_pangkat(void);
static int cl_h_ambil(char c) { while (*cl_h == ' ') cl_h++; if (*cl_h == c) { cl_h++; return 1; } return 0; }
static double cl_h_dasar(void) {
    double v = NAN;
    if (++cl_h_dalam > 200) return NAN;
    if (cl_h_ambil('-')) v = -cl_h_pangkat();
    else if (cl_h_ambil('+')) v = cl_h_pangkat();
    else if (cl_h_ambil('(')) { v = cl_h_tambah(); if (!cl_h_ambil(')')) v = NAN; }
    else if ((*cl_h >= '0' && *cl_h <= '9') || *cl_h == '.') {
        const char *a = cl_h;
        while ((*cl_h >= '0' && *cl_h <= '9') || *cl_h == '.') cl_h++;
        char t[64];
        size_t n = (size_t)(cl_h - a);
        if (n < sizeof t) {
            memcpy(t, a, n); t[n] = 0;
            char *akhir;
            v = strtod(t, &akhir);
            if (*akhir || akhir == t) v = NAN;
        }
    }
    cl_h_dalam--;
    return v;
}
static double cl_h_pangkat(void) { double v = cl_h_dasar(); return cl_h_ambil('^') ? pow(v, cl_h_pangkat()) : v; }
static double cl_h_kali(void) {
    double v = cl_h_pangkat();
    for (;;) {
        if (cl_h_ambil('*')) v *= cl_h_pangkat();
        else if (cl_h_ambil('/')) v /= cl_h_pangkat();
        else if (cl_h_ambil('%')) v = fmod(v, cl_h_pangkat());
        else return v;
    }
}
static double cl_h_tambah(void) {
    double v = cl_h_kali();
    for (;;) {
        if (cl_h_ambil('+')) v += cl_h_kali();
        else if (cl_h_ambil('-')) v -= cl_h_kali();
        else return v;
    }
}
static double cl_hitung(CTeks s) {
    cl_h = s; cl_h_dalam = 0;
    double v = cl_h_tambah();
    cl_h_ambil(' ');
    return *cl_h ? NAN : v;
}

/* ---------- log berwarna ---------- */
static void cl_log(int kode, CTeks s) {
#ifdef _WIN32
    HANDLE h = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD mode;
    if (GetConsoleMode(h, &mode)) SetConsoleMode(h, mode | 0x0004);
    int warna = _isatty(1);
#else
    int warna = isatty(1);
#endif
    if (warna) printf("\033[%dm%s\033[0m\n", kode, s); else puts(s);
    fflush(stdout);
}
static void cl_log_merah(CTeks s) { cl_log(31, s); }
static void cl_log_hijau(CTeks s) { cl_log(32, s); }
static void cl_log_kuning(CTeks s) { cl_log(33, s); }

/* ---------- AI (perlu CLASE_AI_KEY dan program curl) ---------- */
static CTeks cl_json_teks(CTeks s) {
    CBuf o = {0};
    cl_bufs(&o, "\"");
    for (; *s; s++) {
        unsigned char c = (unsigned char)*s;
        if (c == '"' || c == '\\') { cl_buf(&o, "\\", 1); cl_buf(&o, s, 1); }
        else if (c < 32) { char t[8]; snprintf(t, sizeof t, "\\u%04x", c); cl_bufs(&o, t); }
        else cl_buf(&o, s, 1);
    }
    cl_bufs(&o, "\"");
    return o.d;
}
static int cl_berkas_sementara(char *jalur, size_t n, CTeks isi) {
#ifdef _WIN32
    char dir[MAX_PATH];
    (void)n;
    GetTempPathA(MAX_PATH, dir);
    if (!GetTempFileNameA(dir, "cls", 0, jalur)) return 0;
#else
    const char *dir = getenv("TMPDIR");
    snprintf(jalur, n, "%s/claseXXXXXX", dir ? dir : "/tmp");
    int fd = mkstemp(jalur); /* hanya bisa dibaca pemilik */
    if (fd < 0) return 0;
    close(fd);
#endif
    return cl_tulis_berkas(jalur, isi);
}
static CTeks cl_ai_tanya(CTeks tanya) {
    const char *kunci = getenv("CLASE_AI_KEY"), *model = getenv("CLASE_AI_MODEL"), *lokal = getenv("CLASE_AI_URL");
    if (lokal && *lokal) { /* server lokal bergaya OpenAI, mis. Ollama atau llama.cpp */
        CTeks isi = cl_gabung(cl_gabung("{\"model\":", cl_json_teks(model ? model : "llama3.2")),
            cl_gabung(cl_gabung(",\"stream\":false,\"messages\":[{\"role\":\"user\",\"content\":", cl_json_teks(tanya)), "}]}"));
        CTeks j = cl_json_ambil(cl_http_kirim(lokal, isi), "choices.0.message.content");
        if (!*j) cl_log_merah("ai_tanya: server AI lokal tidak menjawab (cek CLASE_AI_URL dan CLASE_AI_MODEL)");
        return j;
    }
    if (!kunci || !*kunci) { cl_log_merah("ai_tanya: isi dulu variabel CLASE_AI_KEY dengan kunci API Anthropic"); return ""; }
    if (!model) model = "claude-sonnet-5-6";
    CTeks kepala = cl_gabung(cl_gabung("x-api-key: ", kunci), "\nanthropic-version: 2023-06-01\ncontent-type: application/json\n");
    CTeks badan = cl_gabung(cl_gabung("{\"model\":", cl_json_teks(model)),
        cl_gabung(cl_gabung(",\"max_tokens\":1024,\"messages\":[{\"role\":\"user\",\"content\":", cl_json_teks(tanya)), "}]}"));
    char fk[1024], fb[1024], perintah[2400];
    if (!cl_berkas_sementara(fk, sizeof fk, kepala)) return "";
    if (!cl_berkas_sementara(fb, sizeof fb, badan)) { remove(fk); return ""; }
    snprintf(perintah, sizeof perintah, "curl -sS --max-time 60 -H \"@%s\" --data-binary \"@%s\" https://api.anthropic.com/v1/messages", fk, fb);
    CTeks r = cl_perintah_keluaran(perintah);
    remove(fk);
    remove(fb);
    for (int i = 0; i < 4; i++) {
        char jalur[32];
        snprintf(jalur, sizeof jalur, "content.%d.text", i);
        CTeks t = cl_json_ambil(r, jalur);
        if (*t) return t;
    }
    CTeks e = cl_json_ambil(r, "error.message");
    cl_log_merah(cl_gabung("ai_tanya gagal: ", *e ? e : "tidak ada jawaban"));
    return "";
}

/* ---------- antarmuka aplikasi (versi terminal; di web/APK jadi elemen HTML) ---------- */
typedef struct { CTeks id, isi, label; int jenis; int64_t warna; } CWidget; /* 0 teks, 1 input, 2 tombol */
static CWidget *cl_w; static int cl_nw; static CTeks cl_judul, cl_klik;
static void cl_w_akar(void) {
    static int sudah;
    if (sudah) return;
    sudah = 1;
    cl_daftar_akar(&cl_w, sizeof cl_w);
    cl_daftar_akar(&cl_judul, sizeof cl_judul);
    cl_daftar_akar(&cl_klik, sizeof cl_klik);
}
static CWidget *cl_w_cari(CTeks id) {
    for (int i = 0; i < cl_nw; i++) if (!strcmp(cl_w[i].id, id)) return &cl_w[i];
    return NULL;
}
static void cl_w_pasang(CTeks id, CTeks isi, int jenis, int64_t warna) {
    cl_w_akar();
    CWidget *w = cl_w_cari(id);
    if (!w) {
        cl_w = cl_realok(cl_w, sizeof(CWidget) * (size_t)cl_nw, sizeof(CWidget) * (size_t)(cl_nw + 1));
        w = &cl_w[cl_nw++];
    }
    CWidget baru = { id, isi, id, jenis, warna };
    *w = baru;
}
static void cl_judul_aplikasi(CTeks s) { cl_w_akar(); cl_judul = s; }
static void cl_buat_teks(CTeks id, CTeks s) { cl_w_pasang(id, s, 0, 0); }
static void cl_buat_input(CTeks id, CTeks label) { cl_w_pasang(id, "", 1, 0); cl_w_cari(id)->label = label; }
static void cl_buat_tombol(CTeks id, CTeks label, int64_t warna) { cl_w_pasang(id, label, 2, warna); }
static void cl_ubah_teks(CTeks id, CTeks s) { CWidget *w = cl_w_cari(id); if (w) w->isi = s; }
static CTeks cl_isi(CTeks id) { CWidget *w = cl_w_cari(id); return w ? w->isi : ""; }
static bool cl_diklik(CTeks id) { return cl_klik && !strcmp(cl_klik, id); }
static void cl_gaya_css(CTeks s) { (void)s; }
static void cl_html(CTeks s) { (void)s; }
static void cl_jalankan_js(CTeks s) { (void)s; }
static bool cl_aplikasi_berjalan(void) {
    cl_w_akar();
    cl_klik = "";
    printf("\n== %s ==\n", cl_judul ? cl_judul : "Clase");
    int no = 0;
    for (int i = 0; i < cl_nw; i++) {
        CWidget *w = &cl_w[i];
        if (w->jenis == 0) printf("   %s\n", w->isi);
        else if (w->jenis == 1) printf("%2d) %s: %s\n", ++no, w->label, w->isi);
        else printf("%2d) \033[48;2;%d;%d;%dm\033[97m %s \033[0m\n", ++no,
                    (int)((w->warna >> 16) & 255), (int)((w->warna >> 8) & 255), (int)(w->warna & 255), w->isi);
    }
    printf("pilih nomor (0 keluar): ");
    fflush(stdout);
    CTeks baris = cl_baca();
    int64_t pilih = cl_angka_s(baris);
    if (!*baris && feof(stdin)) return false;
    if (!strcmp(baris, "0")) return false;
    no = 0;
    for (int i = 0; i < cl_nw; i++) {
        if (cl_w[i].jenis == 0 || ++no != pilih) continue;
        if (cl_w[i].jenis == 2) cl_klik = cl_w[i].id;
        else {
            printf("%s> ", cl_w[i].label);
            fflush(stdout);
            CTeks v = cl_baca();
            cl_w[i].isi = v;
        }
        break;
    }
    return true;
}
