/* Runtime Clase (C99, POSIX & Windows). Fungsi yang tak dipakai dibuang linker. */
#define _DEFAULT_SOURCE 1
#define _DARWIN_C_SOURCE 1
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <inttypes.h>
#include <stdbool.h>
#include <string.h>
#include <math.h>
#include <time.h>
#include <signal.h>
#include <setjmp.h>
#include <dirent.h>
#ifdef _WIN32
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <conio.h>
#include <io.h>
#include <process.h>
#define popen _popen
#define pclose _pclose
typedef SOCKET cl_soket;
#define CL_TUTUP closesocket
#else
#include <unistd.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <sys/socket.h>
#include <sys/select.h>
#include <sys/time.h>
#include <sys/ioctl.h>
#include <sys/stat.h>
#include <netinet/in.h>
#include <arpa/inet.h>
#include <netdb.h>
#include <termios.h>
typedef int cl_soket;
#define INVALID_SOCKET (-1)
#define CL_TUTUP close
#endif

typedef const char *CTeks;
typedef struct { const unsigned char *d; int64_t n; } CBiner;
typedef struct { int64_t n, kap; size_t uk; char *d; } CDaftar;

static int cl_argc; static char **cl_argv;

/* coba/tangkap */
static jmp_buf cl_lompat[64]; static int cl_nlompat; static char cl_pesan[512];
static void cl_galat(int baris, const char *pesan);
static int cl_coba_masuk(void) {
    if (cl_nlompat >= 64) { cl_nlompat = 0; cl_galat(0, "coba bersarang terlalu dalam"); }
    return cl_nlompat++;
}
static void cl_galat(int baris, const char *pesan) {
    fflush(stdout);
    if (cl_nlompat) {
        snprintf(cl_pesan, sizeof cl_pesan, "%s", pesan);
        longjmp(cl_lompat[--cl_nlompat], 1);
    }
    (void)baris;
    int warna = isatty(2);
    fprintf(stderr, "%sgalat jalan (baris %d): %s%s\n", warna ? "\033[31m" : "", baris, pesan, warna ? "\033[0m" : "");
    exit(1);
}
/* ---------- pengumpul sampah: tandai-sapu konservatif ----------
   Akar: tumpukan (stack), register, dan variabel global yang didaftarkan. */
typedef struct { char *p; size_t n; char tanda; } CBlok;
typedef struct { const void *p; size_t n; } CAkar;
static CBlok *cl_blok; static size_t cl_nblok, cl_kblok;
static CAkar *cl_akar_d; static size_t cl_nakar, cl_kakar;
static size_t cl_hidup, cl_batas, cl_batas_min;
static char *cl_dasar; /* dasar tumpukan */
static size_t *cl_antre, cl_nantre;

static void cl_daftar_akar(const void *p, size_t n) {
    if (cl_nakar == cl_kakar) {
        cl_kakar = cl_kakar ? cl_kakar * 2 : 16;
        cl_akar_d = realloc(cl_akar_d, cl_kakar * sizeof *cl_akar_d);
        if (!cl_akar_d) cl_galat(0, "memori habis");
    }
    cl_akar_d[cl_nakar].p = p;
    cl_akar_d[cl_nakar++].n = n;
}
static int cl_urut_blok(const void *a, const void *b) {
    uintptr_t x = (uintptr_t)((const CBlok *)a)->p, y = (uintptr_t)((const CBlok *)b)->p;
    return x < y ? -1 : x > y;
}
static void cl_tandai(uintptr_t v) {
    size_t a = 0, b = cl_nblok;
    while (a < b) { /* blok terakhir yang awalnya <= v */
        size_t t = a + (b - a) / 2;
        if ((uintptr_t)cl_blok[t].p <= v) a = t + 1; else b = t;
    }
    if (!a) return;
    CBlok *k = &cl_blok[a - 1];
    if (v - (uintptr_t)k->p > k->n || k->tanda) return;
    k->tanda = 1;
    cl_antre[cl_nantre++] = a - 1;
}
static void cl_pindai(const char *awal, const char *akhir) {
    awal = (const char *)(((uintptr_t)awal + sizeof(void *) - 1) & ~(uintptr_t)(sizeof(void *) - 1));
    for (; awal + sizeof(void *) <= akhir; awal += sizeof(void *)) {
        uintptr_t v;
        memcpy(&v, awal, sizeof v);
        cl_tandai(v);
    }
}
static void cl_pindai_tumpukan(void) {
    volatile char puncak = 0;
    cl_pindai((const char *)&puncak, cl_dasar);
}
static void (*volatile cl_pindai_tumpukan_p)(void) = cl_pindai_tumpukan;
static void cl_kumpulkan(void) {
    if (!cl_dasar || !cl_nblok) return;
    qsort(cl_blok, cl_nblok, sizeof *cl_blok, cl_urut_blok);
    cl_antre = malloc(cl_nblok * sizeof *cl_antre);
    if (!cl_antre) return;
    cl_nantre = 0;
    jmp_buf r;
#if defined(__GNUC__) || defined(__clang__)
    __builtin_unwind_init(); /* paksa register ke tumpukan */
#endif
    setjmp(r);
    cl_pindai_tumpukan_p();
    for (size_t i = 0; i < cl_nakar; i++) cl_pindai(cl_akar_d[i].p, (const char *)cl_akar_d[i].p + cl_akar_d[i].n);
    while (cl_nantre) {
        CBlok *k = &cl_blok[cl_antre[--cl_nantre]];
        cl_pindai(k->p, k->p + k->n);
    }
    free(cl_antre);
    size_t j = 0;
    cl_hidup = 0;
    for (size_t i = 0; i < cl_nblok; i++) {
        if (cl_blok[i].tanda) {
            cl_blok[i].tanda = 0;
            cl_hidup += cl_blok[i].n;
            cl_blok[j++] = cl_blok[i];
        } else free(cl_blok[i].p);
    }
    cl_nblok = j;
    cl_batas = cl_hidup * 2 > cl_batas_min ? cl_hidup * 2 : cl_batas_min;
}
static void *cl_alok(size_t n) {
    if (!cl_batas) {
        const char *e = getenv("CLASE_GC_KB");
        cl_batas_min = e ? (size_t)strtoul(e, NULL, 10) * 1024 : (size_t)8 << 20;
        if (cl_batas_min < 1024) cl_batas_min = 1024;
        cl_batas = cl_batas_min;
    }
    if (cl_hidup >= cl_batas || cl_nblok >= 200000 + cl_batas / 64) cl_kumpulkan();
    char *p = calloc(n + 1, 1);
    if (!p) { cl_kumpulkan(); p = calloc(n + 1, 1); }
    if (!p) cl_galat(0, "memori habis");
    if (cl_nblok == cl_kblok) {
        cl_kblok = cl_kblok ? cl_kblok * 2 : 256;
        cl_blok = realloc(cl_blok, cl_kblok * sizeof *cl_blok);
        if (!cl_blok) cl_galat(0, "memori habis");
    }
    cl_blok[cl_nblok].p = p;
    cl_blok[cl_nblok].n = n;
    cl_blok[cl_nblok++].tanda = 0;
    cl_hidup += n;
    return p;
}
/* blok lama dibiarkan untuk disapu: mungkin masih dirujuk */
static void *cl_realok(const void *lama, size_t n_lama, size_t n) {
    void *p = cl_alok(n);
    if (n_lama) memcpy(p, lama, n_lama);
    return p;
}
static int64_t cl_memori_terpakai(void) { cl_kumpulkan(); return (int64_t)cl_hidup; }

/* ---------- teks & angka ---------- */
typedef struct { char *d; size_t n, kap; } CBuf;
static void cl_buf(CBuf *b, const void *s, size_t n) {
    if (b->n + n + 1 > b->kap) {
        b->kap = (b->n + n + 1) * 2;
        b->d = cl_realok(b->d, b->n, b->kap);
    }
    memcpy(b->d + b->n, s, n);
    b->n += n;
    b->d[b->n] = 0;
}
static void cl_bufs(CBuf *b, const char *s) { cl_buf(b, s, strlen(s)); }
static CTeks cl_salin_teks(const char *s, size_t n) {
    char *p = cl_alok(n + 1);
    memcpy(p, s, n);
    return p;
}
static CTeks cl_gabung(CTeks a, CTeks b) {
    size_t x = strlen(a), y = strlen(b);
    char *p = cl_alok(x + y + 1);
    memcpy(p, a, x);
    memcpy(p + x, b, y);
    return p;
}
static bool cl_sama(CTeks a, CTeks b) { return strcmp(a, b) == 0; }
static CTeks cl_ts_i(int64_t v) {
    char s[32];
    snprintf(s, sizeof s, "%" PRId64, v);
    return cl_salin_teks(s, strlen(s));
}
static CTeks cl_ts_d(double v) {
    char s[64];
    snprintf(s, sizeof s - 3, "%.10g", v);
    if (!strpbrk(s, ".eni")) strcat(s, ".0");
    return cl_salin_teks(s, strlen(s));
}
static CTeks cl_ts_b(bool v) { return v ? "benar" : "salah"; }
static CTeks cl_ts_s(CTeks v) { return v; }
static CTeks cl_ts_bin(CBiner v) {
    char s[48];
    snprintf(s, sizeof s, "<Biner %" PRId64 " byte>", v.n);
    return cl_salin_teks(s, strlen(s));
}
/* latar: proses terpisah (memori tidak dibagi); di Windows dijalankan langsung */
static int cl_latar(void) {
#ifndef _WIN32
    fflush(stdout);
    pid_t p = fork();
    if (p == 0) { cl_nlompat = 0; return 2; }
    if (p > 0) return 0;
#endif
    return 1;
}
static void cl_latar_selesai(int mode) {
    fflush(stdout);
#ifndef _WIN32
    if (mode == 2) _exit(0);
#else
    (void)mode;
#endif
}
static void cl_tunggu_semua(void) {
#ifndef _WIN32
    while (wait(NULL) > 0) {}
#endif
}
static void cl_lempar(CTeks s) { cl_galat(0, s); }
static void cl_cetak(CTeks s) { fputs(s, stdout); fputc('\n', stdout); fflush(stdout); }
static CTeks cl_baca(void) {
    CBuf b = {0};
    int c;
    cl_bufs(&b, "");
    while ((c = getchar()) != EOF && c != '\n') {
        char x = (char)c;
        if (x != '\r') cl_buf(&b, &x, 1);
    }
    return b.d;
}
static CTeks cl_argumen(int64_t i) { return i >= 0 && i < cl_argc ? cl_argv[i] : ""; }
static void cl_keluar_program(int64_t k) { exit((int)k); }
static int64_t cl_angka_s(CTeks s) { return (int64_t)strtoll(s, NULL, 10); }
static int64_t cl_angka_d(double d) { return (int64_t)d; }
static int64_t cl_angka_i(int64_t v) { return v; }
static double cl_desimal_i(int64_t v) { return (double)v; }
static double cl_desimal_d(double v) { return v; }
static double cl_desimal_s(CTeks s) { return strtod(s, NULL); }
static int64_t cl_bagi(int64_t a, int64_t b, int baris) {
    if (b == 0) cl_galat(baris, "pembagian dengan nol");
    if (b == -1) return (int64_t)(0 - (uint64_t)a);
    return a / b;
}
static int64_t cl_sisa(int64_t a, int64_t b, int baris) {
    if (b == 0) cl_galat(baris, "pembagian dengan nol");
    return b == -1 ? 0 : a % b;
}
static double cl_akar(double x) { return sqrt(x); }
static int64_t cl_acak_angka(int64_t a, int64_t b) {
    static uint64_t s;
    if (!s) s = ((uint64_t)time(NULL) << 20) ^ (uint64_t)clock() ^ 0x9E3779B97F4A7C15ULL;
    s ^= s << 13; s ^= s >> 7; s ^= s << 17;
    if (b < a) { int64_t t = a; a = b; b = t; }
    uint64_t lebar = (uint64_t)b - (uint64_t)a + 1;
    return (int64_t)((uint64_t)a + (lebar ? s % lebar : s));
}

/* ---------- daftar ---------- */
static CDaftar *cl_daftar(size_t uk) {
    CDaftar *l = cl_alok(sizeof *l);
    l->uk = uk;
    return l;
}
static void cl_tambah(CDaftar *l, const void *v) {
    if (l->n == l->kap) {
        l->kap = l->kap ? l->kap * 2 : 4;
        l->d = cl_realok(l->d, (size_t)l->n * l->uk, (size_t)l->kap * l->uk);
    }
    memcpy(l->d + (size_t)l->n++ * l->uk, v, l->uk);
}
static void *cl_di(CDaftar *l, int64_t i, int baris) {
    if (i < 0 || i >= l->n) cl_galat(baris, "indeks di luar jangkauan daftar");
    return l->d + (size_t)i * l->uk;
}

/* ---------- sistem & berkas ---------- */
static void cl_jeda(int64_t ms) {
    if (ms <= 0) return;
#ifdef _WIN32
    Sleep((DWORD)ms);
#else
    struct timespec t = { ms / 1000, (ms % 1000) * 1000000L };
    nanosleep(&t, NULL);
#endif
}
static int64_t cl_perintah_sistem(CTeks c) {
    fflush(stdout);
    int r = system(c);
#ifndef _WIN32
    if (r != -1 && WIFEXITED(r)) return WEXITSTATUS(r);
    if (r != -1 && WIFSIGNALED(r)) return 128 + WTERMSIG(r);
#endif
    return r;
}
static CTeks cl_baca_aliran(FILE *f) {
    CBuf b = {0};
    char s[4096];
    size_t n;
    cl_bufs(&b, "");
    while ((n = fread(s, 1, sizeof s, f)) > 0) cl_buf(&b, s, n);
    return b.d;
}
static CTeks cl_perintah_keluaran(CTeks c) {
    fflush(stdout);
    FILE *f = popen(c, "r");
    if (!f) return "";
    CTeks r = cl_baca_aliran(f);
    pclose(f);
    return r;
}
static CBiner cl_baca_biner(CTeks p) {
    CBiner r = { (const unsigned char *)"", 0 };
    FILE *f = fopen(p, "rb");
    if (!f) return r;
    CBuf b = {0};
    char s[4096];
    size_t n;
    cl_bufs(&b, "");
    while ((n = fread(s, 1, sizeof s, f)) > 0) cl_buf(&b, s, n);
    fclose(f);
    r.d = (const unsigned char *)b.d;
    r.n = (int64_t)b.n;
    return r;
}
static CTeks cl_baca_berkas(CTeks p) { return (CTeks)cl_baca_biner(p).d; }
static bool cl_tulis_biner(CTeks p, CBiner v) {
    FILE *f = fopen(p, "wb");
    if (!f) return false;
    bool ok = fwrite(v.d, 1, (size_t)v.n, f) == (size_t)v.n;
    return fclose(f) == 0 && ok;
}
static bool cl_tulis_berkas(CTeks p, CTeks s) {
    CBiner v = { (const unsigned char *)s, (int64_t)strlen(s) };
    return cl_tulis_biner(p, v);
}
static bool cl_hapus_berkas(CTeks p) { return remove(p) == 0; }
static CTeks cl_teks_dari(CBiner b) { return (CTeks)b.d; } /* selalu diakhiri NUL */
static int cl_banding(const void *a, const void *b) { return strcmp(*(CTeks const *)a, *(CTeks const *)b); }
static CDaftar *cl_daftar_berkas(CTeks p) {
    CDaftar *l = cl_daftar(sizeof(CTeks));
    DIR *d = opendir(p);
    if (!d) return l;
    struct dirent *e;
    while ((e = readdir(d))) {
        if (!strcmp(e->d_name, ".") || !strcmp(e->d_name, "..")) continue;
        CTeks n = cl_salin_teks(e->d_name, strlen(e->d_name));
        cl_tambah(l, &n);
    }
    closedir(d);
    if (l->n) qsort(l->d, (size_t)l->n, sizeof(CTeks), cl_banding);
    return l;
}

/* ---------- JSON ---------- */
static const char *cl_j_ws(const char *p) { while (*p == ' ' || *p == '\t' || *p == '\n' || *p == '\r') p++; return p; }
static int cl_heks(const char *p, unsigned *u) {
    *u = 0;
    for (int i = 0; i < 4; i++) {
        char c = p[i];
        int v = c >= '0' && c <= '9' ? c - '0' : c >= 'a' && c <= 'f' ? c - 'a' + 10 : c >= 'A' && c <= 'F' ? c - 'A' + 10 : -1;
        if (v < 0) return 0;
        *u = *u * 16 + (unsigned)v;
    }
    return 1;
}
static const char *cl_j_teks(const char *p, CBuf *b) { /* p menunjuk '"' */
    for (p++; *p && *p != '"'; p++) {
        char c = *p;
        if (c == '\\' && p[1]) {
            c = *++p;
            if (c == 'n') c = '\n'; else if (c == 't') c = '\t'; else if (c == 'r') c = '\r';
            else if (c == 'b') c = '\b'; else if (c == 'f') c = '\f';
            else if (c == 'u') {
                unsigned u, v;
                if (!cl_heks(p + 1, &u)) continue;
                p += 4;
                if (u >= 0xD800 && u < 0xDC00 && p[1] == '\\' && p[2] == 'u' && cl_heks(p + 3, &v)) {
                    u = 0x10000 + ((u - 0xD800) << 10) + (v - 0xDC00);
                    p += 6;
                }
                char o[4];
                int n;
                if (u < 0x80) { o[0] = (char)u; n = 1; }
                else if (u < 0x800) { o[0] = (char)(0xC0 | (u >> 6)); o[1] = (char)(0x80 | (u & 63)); n = 2; }
                else if (u < 0x10000) { o[0] = (char)(0xE0 | (u >> 12)); o[1] = (char)(0x80 | ((u >> 6) & 63)); o[2] = (char)(0x80 | (u & 63)); n = 3; }
                else { o[0] = (char)(0xF0 | (u >> 18)); o[1] = (char)(0x80 | ((u >> 12) & 63)); o[2] = (char)(0x80 | ((u >> 6) & 63)); o[3] = (char)(0x80 | (u & 63)); n = 4; }
                if (b) cl_buf(b, o, (size_t)n);
                continue;
            }
        }
        if (b) cl_buf(b, &c, 1);
    }
    return *p == '"' ? p + 1 : p;
}
static const char *cl_j_lewati(const char *p) {
    int dalam = 0;
    p = cl_j_ws(p);
    while (*p) {
        if (*p == '"') { p = cl_j_teks(p, NULL); if (!dalam) return p; continue; }
        if (*p == '{' || *p == '[') dalam++;
        else if (*p == '}' || *p == ']') { if (!dalam) return p; if (!--dalam) return p + 1; }
        else if (*p == ',' && !dalam) return p;
        p++;
    }
    return p;
}
static CTeks cl_json_ambil(CTeks json, CTeks jalur) {
    const char *p = cl_j_ws(json), *k = jalur;
    while (*k) {
        const char *t = strchr(k, '.');
        size_t n = t ? (size_t)(t - k) : strlen(k);
        if (*p == '{') {
            p = cl_j_ws(p + 1);
            for (;;) {
                if (*p != '"') return "";
                CBuf b = {0};
                cl_bufs(&b, "");
                p = cl_j_ws(cl_j_teks(p, &b));
                if (*p++ != ':') return "";
                int cocok = b.n == n && !memcmp(b.d, k, n);
                p = cl_j_ws(p);
                if (cocok) break;
                p = cl_j_ws(cl_j_lewati(p));
                if (*p++ != ',') return "";
                p = cl_j_ws(p);
            }
        } else if (*p == '[') {
            long i = strtol(k, NULL, 10);
            p = cl_j_ws(p + 1);
            while (i-- > 0) {
                p = cl_j_ws(cl_j_lewati(p));
                if (*p++ != ',') return "";
                p = cl_j_ws(p);
            }
            if (*p == ']') return "";
        } else return "";
        k += n;
        if (*k == '.') k++;
    }
    if (*p == '"') {
        CBuf b = {0};
        cl_bufs(&b, "");
        cl_j_teks(p, &b);
        return b.d;
    }
    const char *u = cl_j_lewati(p);
    while (u > p && strchr(" \t\r\n", u[-1])) u--;
    return cl_salin_teks(p, (size_t)(u - p));
}

/* ---------- jaringan ---------- */
static void cl_net_siap(void) {
    static int sudah;
    if (sudah) return;
    sudah = 1;
#ifdef _WIN32
    WSADATA w;
    WSAStartup(MAKEWORD(2, 2), &w);
#else
    signal(SIGPIPE, SIG_IGN);
#endif
}
static void cl_batas_waktu(cl_soket s, int detik) {
#ifdef _WIN32
    DWORD t = (DWORD)detik * 1000;
#else
    struct timeval t = { detik, 0 };
#endif
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (const char *)&t, sizeof t);
    setsockopt(s, SOL_SOCKET, SO_SNDTIMEO, (const char *)&t, sizeof t);
}
static int cl_kirim_semua(cl_soket s, const void *d, size_t n) {
    const char *p = d;
    while (n) {
        int k = (int)send(s, p, n > 65536 ? 65536 : (int)n, 0);
        if (k <= 0) return 0;
        p += k;
        n -= (size_t)k;
    }
    return 1;
}
/* https diserahkan ke program `curl` tanpa melewati shell */
static CTeks cl_https(CTeks url, CTeks isi) {
#ifdef _WIN32
    if (strpbrk(url, "\"%&|<>^ ")) return "";
    CBuf c = {0};
    char sementara[MAX_PATH] = "";
    cl_bufs(&c, "curl -sSL --max-time 30 ");
    if (isi) {
        char dir[MAX_PATH];
        GetTempPathA(MAX_PATH, dir);
        GetTempFileNameA(dir, "cls", 0, sementara);
        cl_tulis_berkas(sementara, isi);
        cl_bufs(&c, "-H \"Content-Type: application/json\" --data-binary \"@");
        cl_bufs(&c, sementara);
        cl_bufs(&c, "\" ");
    }
    cl_bufs(&c, "\""); cl_bufs(&c, url); cl_bufs(&c, "\"");
    CTeks r = cl_perintah_keluaran(c.d);
    if (isi) remove(sementara);
    return r;
#else
    int p[2];
    if (pipe(p)) return "";
    fflush(stdout);
    pid_t anak = fork();
    if (anak == 0) {
        dup2(p[1], 1);
        close(p[0]); close(p[1]);
        if (isi)
            execlp("curl", "curl", "-sSL", "--max-time", "30", "-H", "Content-Type: application/json", "--data-raw", isi, "--", url, (char *)NULL);
        else
            execlp("curl", "curl", "-sSL", "--max-time", "30", "--", url, (char *)NULL);
        _exit(127);
    }
    close(p[1]);
    FILE *f = fdopen(p[0], "r");
    CTeks r = f ? cl_baca_aliran(f) : "";
    if (f) fclose(f); else close(p[0]);
    if (anak > 0) waitpid(anak, NULL, 0);
    return r;
#endif
}
static CTeks cl_http(CTeks url, CTeks isi) {
    if (!strncmp(url, "https://", 8)) return cl_https(url, isi);
    if (strncmp(url, "http://", 7) || strpbrk(url, " \r\n")) return "";
    const char *h = url + 7, *jalur = strchr(h, '/');
    size_t n = jalur ? (size_t)(jalur - h) : strlen(h);
    if (!jalur) jalur = "/";
    char host[256], port[8] = "80";
    if (n >= sizeof host) return "";
    memcpy(host, h, n); host[n] = 0;
    char *titik = strrchr(host, ':');
    if (titik) { *titik = 0; snprintf(port, sizeof port, "%s", titik + 1); }
    cl_net_siap();
    struct addrinfo petunjuk, *hasil, *a;
    memset(&petunjuk, 0, sizeof petunjuk);
    petunjuk.ai_socktype = SOCK_STREAM;
    if (getaddrinfo(host, port, &petunjuk, &hasil)) return "";
    cl_soket s = INVALID_SOCKET;
    for (a = hasil; a; a = a->ai_next) {
        s = socket(a->ai_family, a->ai_socktype, a->ai_protocol);
        if (s == INVALID_SOCKET) continue;
        cl_batas_waktu(s, 30);
        if (!connect(s, a->ai_addr, (int)a->ai_addrlen)) break;
        CL_TUTUP(s);
        s = INVALID_SOCKET;
    }
    freeaddrinfo(hasil);
    if (s == INVALID_SOCKET) return "";
    CBuf m = {0};
    cl_bufs(&m, isi ? "POST " : "GET ");
    cl_bufs(&m, jalur);
    cl_bufs(&m, " HTTP/1.0\r\nHost: "); cl_buf(&m, h, n);
    cl_bufs(&m, "\r\nUser-Agent: clase\r\nConnection: close\r\n");
    if (isi) {
        char t[96];
        snprintf(t, sizeof t, "Content-Type: application/json\r\nContent-Length: %zu\r\n", strlen(isi));
        cl_bufs(&m, t);
    }
    cl_bufs(&m, "\r\n");
    if (isi) cl_bufs(&m, isi);
    CBuf r = {0};
    cl_bufs(&r, "");
    if (cl_kirim_semua(s, m.d, m.n)) {
        char t[4096];
        int k;
        while ((k = (int)recv(s, t, sizeof t, 0)) > 0) cl_buf(&r, t, (size_t)k);
    }
    CL_TUTUP(s);
    char *badan = strstr(r.d, "\r\n\r\n");
    return badan ? badan + 4 : "";
}
static CTeks cl_http_ambil(CTeks url) { return cl_http(url, NULL); }
static CTeks cl_http_kirim(CTeks url, CTeks isi) { return cl_http(url, isi); }

/* ---------- server web ---------- */
typedef struct { CTeks rute, mime; const unsigned char *d; int64_t n; } CRute;
static CRute *cl_rute_d; static int cl_rute_n;
static void cl_web_rute(CTeks rute, const void *d, int64_t n, CTeks mime) {
    int i;
    for (i = 0; i < cl_rute_n; i++) if (!strcmp(cl_rute_d[i].rute, rute)) break;
    if (i == cl_rute_n) {
        if (!cl_rute_d) cl_daftar_akar(&cl_rute_d, sizeof cl_rute_d);
        cl_rute_d = cl_realok(cl_rute_d, sizeof(CRute) * (size_t)cl_rute_n, sizeof(CRute) * (size_t)(cl_rute_n + 1));
        cl_rute_n++;
    }
    CRute r = { rute, mime, d, n };
    cl_rute_d[i] = r;
}
static void cl_layani_satu(cl_soket c) {
    char m[8192];
    size_t ada = 0;
    int k;
    cl_batas_waktu(c, 3);
    while (ada < sizeof m - 1 && (k = (int)recv(c, m + ada, (int)(sizeof m - 1 - ada), 0)) > 0) {
        ada += (size_t)k;
        m[ada] = 0;
        if (strstr(m, "\r\n\r\n")) break;
    }
    if (!ada) return;
    m[ada] = 0;
    char metode[8] = "", jalur[2048] = "";
    if (sscanf(m, "%7s %2047s", metode, jalur) != 2) return;
    jalur[strcspn(jalur, "?#")] = 0;
    const CRute *r = NULL;
    const char *cari = jalur;
    for (int putaran = 0; putaran < 2 && !r; putaran++) {
        for (int i = 0; i < cl_rute_n; i++)
            if (!strcmp(cl_rute_d[i].rute, cari)) { r = &cl_rute_d[i]; break; }
        if (!strcmp(jalur, "/")) cari = "/index.html"; else break;
    }
    const char *status = r ? "200 OK" : "404 Not Found";
    const char *mime = r ? r->mime : "text/plain";
    const void *d = r ? (const void *)r->d : "404 tidak ditemukan";
    size_t n = r ? (size_t)r->n : strlen("404 tidak ditemukan");
    char kepala[512];
    snprintf(kepala, sizeof kepala,
             "HTTP/1.1 %s\r\nContent-Type: %s%s\r\nContent-Length: %zu\r\nConnection: close\r\n\r\n",
             status, mime, strncmp(mime, "text/", 5) && strcmp(mime, "application/javascript") ? "" : "; charset=utf-8", n);
    if (cl_kirim_semua(c, kepala, strlen(kepala)) && strcmp(metode, "HEAD")) cl_kirim_semua(c, d, n);
    fprintf(stderr, "%s %s -> %.3s\n", metode, jalur, status);
}
static void cl_web_jalankan(int64_t port) {
    cl_net_siap();
    cl_soket s = socket(AF_INET, SOCK_STREAM, 0);
    if (s == INVALID_SOCKET) cl_galat(0, "tidak bisa membuat soket");
    int ya = 1;
#ifndef _WIN32
    setsockopt(s, SOL_SOCKET, SO_REUSEADDR, &ya, sizeof ya);
#endif
    (void)ya;
    const char *host = getenv("CLASE_HOST"); /* 0.0.0.0 agar bisa diakses jaringan */
    if (!host) host = "127.0.0.1";
    struct sockaddr_in a;
    memset(&a, 0, sizeof a);
    a.sin_family = AF_INET;
    a.sin_port = htons((uint16_t)port);
    a.sin_addr.s_addr = inet_addr(host);
    if (bind(s, (struct sockaddr *)&a, sizeof a) || listen(s, 64)) cl_galat(0, "port tidak bisa dipakai");
#ifndef _WIN32
    signal(SIGCHLD, SIG_IGN);
#endif
    printf("melayani http://%s:%d (Ctrl+C untuk berhenti)\n", host, (int)port);
    fflush(stdout);
    for (;;) {
        cl_soket c = accept(s, NULL, NULL);
        if (c == INVALID_SOCKET) continue;
#ifndef _WIN32
        pid_t anak = fork(); /* satu proses per koneksi */
        if (anak > 0) { close(c); continue; }
        if (anak == 0) close(s);
        cl_layani_satu(c);
        CL_TUTUP(c);
        if (anak == 0) _exit(0);
#else
        cl_layani_satu(c);
        CL_TUTUP(c);
#endif
    }
}
static void cl_web_layani(int64_t port, CTeks rute, const void *d, int64_t n, CTeks mime) {
    cl_web_rute(rute, d, n, mime);
    cl_web_jalankan(port);
}
static void cl_web_layani_folder(int64_t port) { cl_web_jalankan(port); }
