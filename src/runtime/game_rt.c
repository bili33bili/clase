/* ---------- mesin game: terminal ANSI, atau SDL2 bila CLASE_GRAFIS ---------- */
static int cl_g_l = 40, cl_g_t = 20, cl_g_fps = 30, cl_g_aktif, cl_g_keluar;
static double cl_g_delta, cl_g_lalu;
static char cl_g_tombol[32][12];
static int cl_g_ntombol, cl_g_sentuh;
static int64_t cl_g_sx, cl_g_sy;

static double cl_kini(void) {
#ifdef _WIN32
    LARGE_INTEGER f, c;
    QueryPerformanceFrequency(&f);
    QueryPerformanceCounter(&c);
    return (double)c.QuadPart / (double)f.QuadPart;
#else
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec + (double)t.tv_nsec / 1e9;
#endif
}
static void cl_g_tekan(const char *n) {
    if (cl_g_ntombol < 32) snprintf(cl_g_tombol[cl_g_ntombol++], 12, "%s", n);
}
static bool cl_tombol(CTeks n) {
    for (int i = 0; i < cl_g_ntombol; i++) if (!strcmp(cl_g_tombol[i], n)) return true;
    return false;
}
static double cl_waktu_delta(void) { return cl_g_delta; }
static bool cl_sentuh_aktif(void) { return cl_g_sentuh != 0; }
static int64_t cl_sentuh_x(void) { return cl_g_sx; }
static int64_t cl_sentuh_y(void) { return cl_g_sy; }

/* ---------- 3D: raster perangkat lunak dengan z-buffer ---------- */
static float *cl3_z; static int cl3_w, cl3_h;
static double cl3_kx, cl3_ky, cl3_kz, cl3_hadap, cl3_dongak;
static void cl3_titik(int x, int y, int32_t warna);
static double cl_sinus(double a) { return sin(a); }
static double cl_kosinus(double a) { return cos(a); }
static void cl_kamera3d(double x, double y, double z, double hadap, double dongak) {
    cl3_kx = x; cl3_ky = y; cl3_kz = z; cl3_hadap = hadap; cl3_dongak = dongak;
}
static void cl3_siapkan(int w, int h) {
    cl3_w = w; cl3_h = h;
    free(cl3_z);
    cl3_z = calloc((size_t)w * (size_t)h, sizeof *cl3_z);
    if (!cl3_z) cl_galat(0, "memori habis");
}
static void cl3_bersih(void) { memset(cl3_z, 0, (size_t)cl3_w * (size_t)cl3_h * sizeof *cl3_z); }
/* tekstur: BMP 24/32-bit tanpa kompresi */
typedef struct { const unsigned char *px; int w, h, bpp, baris, atas; } CTekstur;
static uint32_t cl3_u32(const unsigned char *p) { return p[0] | p[1] << 8 | p[2] << 16 | (uint32_t)p[3] << 24; }
static int cl3_bmp(CBiner b, CTekstur *t) {
    if (b.n < 54 || b.d[0] != 'B' || b.d[1] != 'M') return 0;
    uint32_t awal = cl3_u32(b.d + 10);
    int32_t w = (int32_t)cl3_u32(b.d + 18), h = (int32_t)cl3_u32(b.d + 22);
    int bpp = b.d[28] | b.d[29] << 8;
    t->atas = h < 0;
    if (h < 0) h = -h;
    if ((bpp != 24 && bpp != 32) || w < 1 || h < 1 || w > 4096 || h > 4096) return 0;
    t->w = w; t->h = h; t->bpp = bpp / 8; t->baris = (w * bpp + 31) / 32 * 4;
    if ((uint64_t)awal + (uint64_t)t->baris * (uint64_t)h > (uint64_t)b.n) return 0;
    t->px = b.d + awal;
    return 1;
}
static int32_t cl3_gelap(int32_t w, double terang) {
    return (int32_t)((int)(((w >> 16) & 255) * terang) << 16 | (int)(((w >> 8) & 255) * terang) << 8 | (int)((w & 255) * terang));
}
/* titik = {x, y, z, u, v} di ruang kamera */
static void cl3_raster(const double *a, const double *b, const double *c, int32_t warna, const CTekstur *tk, double terang) {
    double f = cl3_h, p[3][5];
    const double *v[3] = { a, b, c };
    for (int i = 0; i < 3; i++) {
        double iz = 1.0 / v[i][2];
        p[i][0] = cl3_w / 2.0 + v[i][0] * iz * f;
        p[i][1] = cl3_h / 2.0 - v[i][1] * iz * f;
        p[i][2] = iz;
        p[i][3] = v[i][3] * iz;
        p[i][4] = v[i][4] * iz;
    }
    double luas = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
    if (fabs(luas) < 1e-9) return;
    double x0 = fmin(p[0][0], fmin(p[1][0], p[2][0])), x1 = fmax(p[0][0], fmax(p[1][0], p[2][0]));
    double y0 = fmin(p[0][1], fmin(p[1][1], p[2][1])), y1 = fmax(p[0][1], fmax(p[1][1], p[2][1]));
    if (x1 < 0 || y1 < 0 || x0 >= cl3_w || y0 >= cl3_h) return;
    int ax = x0 < 0 ? 0 : (int)x0, bx = x1 >= cl3_w - 1 ? cl3_w - 1 : (int)x1 + 1;
    int ay = y0 < 0 ? 0 : (int)y0, by = y1 >= cl3_h - 1 ? cl3_h - 1 : (int)y1 + 1;
    for (int y = ay; y <= by; y++)
        for (int x = ax; x <= bx; x++) {
            double px = x + 0.5, py = y + 0.5;
            double u = ((p[1][0] - px) * (p[2][1] - py) - (p[1][1] - py) * (p[2][0] - px)) / luas;
            double s = ((p[2][0] - px) * (p[0][1] - py) - (p[2][1] - py) * (p[0][0] - px)) / luas;
            double t = 1.0 - u - s;
            if (u < 0 || s < 0 || t < 0) continue;
            double iz = u * p[0][2] + s * p[1][2] + t * p[2][2];
            if ((float)iz <= cl3_z[y * cl3_w + x]) continue;
            cl3_z[y * cl3_w + x] = (float)iz;
            int32_t w = warna;
            if (tk) {
                double tu = (u * p[0][3] + s * p[1][3] + t * p[2][3]) / iz, tv = (u * p[0][4] + s * p[1][4] + t * p[2][4]) / iz;
                tu -= floor(tu); tv -= floor(tv);
                int ix = (int)(tu * tk->w), iy = (int)(tv * tk->h);
                if (ix >= tk->w) ix = tk->w - 1;
                if (iy >= tk->h) iy = tk->h - 1;
                if (!tk->atas) iy = tk->h - 1 - iy;
                const unsigned char *q = tk->px + (size_t)iy * (size_t)tk->baris + (size_t)ix * (size_t)tk->bpp;
                w = cl3_gelap((int32_t)(q[2] << 16 | q[1] << 8 | q[0]), terang);
            }
            cl3_titik(x, y, w);
        }
}
static void cl3_gambar(double v[3][5], int64_t warna, const CTekstur *tk) {
    if (!cl_g_aktif || !cl3_z) return;
    /* cahaya datar dari arah tetap, dua sisi */
    double e1[3], e2[3], n[3];
    for (int i = 0; i < 3; i++) { e1[i] = v[1][i] - v[0][i]; e2[i] = v[2][i] - v[0][i]; }
    n[0] = e1[1] * e2[2] - e1[2] * e2[1]; n[1] = e1[2] * e2[0] - e1[0] * e2[2]; n[2] = e1[0] * e2[1] - e1[1] * e2[0];
    double pj = sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]);
    if (!(pj > 0)) return;
    double terang = 0.35 + 0.65 * fabs((n[0] * 0.40 + n[1] * 0.82 - n[2] * 0.41) / pj);
    if (terang > 1) terang = 1;
    int32_t w = cl3_gelap((int32_t)(warna & 0xFFFFFF), terang);
    double sh = sin(cl3_hadap), ch = cos(cl3_hadap), sd = sin(cl3_dongak), cd = cos(cl3_dongak);
    for (int i = 0; i < 3; i++) {
        double x = v[i][0] - cl3_kx, y = v[i][1] - cl3_ky, z = v[i][2] - cl3_kz;
        double rx = x * ch - z * sh, rz = x * sh + z * ch;
        v[i][0] = rx; v[i][1] = y * cd - rz * sd; v[i][2] = y * sd + rz * cd;
    }
    /* potong terhadap bidang dekat */
    double q[4][5];
    int m = 0;
    const double dekat = 0.1;
    for (int i = 0; i < 3; i++) {
        const double *p = v[i], *r = v[(i + 1) % 3];
        if (p[2] >= dekat) { memcpy(q[m], p, sizeof q[0]); m++; }
        if ((p[2] >= dekat) != (r[2] >= dekat)) {
            double k = (dekat - p[2]) / (r[2] - p[2]);
            for (int j = 0; j < 5; j++) q[m][j] = p[j] + (r[j] - p[j]) * k;
            m++;
        }
    }
    for (int i = 2; i < m; i++) cl3_raster(q[0], q[i - 1], q[i], w, tk, terang);
}
static void cl_segitiga3d(double ax, double ay, double az, double bx, double by, double bz, double cx, double cy, double cz, int64_t warna) {
    double v[3][5] = { { ax, ay, az, 0, 0 }, { bx, by, bz, 0, 0 }, { cx, cy, cz, 0, 0 } };
    cl3_gambar(v, warna, NULL);
}
static void cl_segitiga3d_tekstur(double ax, double ay, double az, double bx, double by, double bz, double cx, double cy, double cz,
                                  double au, double av, double bu, double bv, double cu, double cv, CBiner gambar) {
    double v[3][5] = { { ax, ay, az, au, av }, { bx, by, bz, bu, bv }, { cx, cy, cz, cu, cv } };
    CTekstur t;
    int ada = cl3_bmp(gambar, &t);
    cl3_gambar(v, 0xFF00FF, ada ? &t : NULL); /* magenta = BMP tidak didukung */
}
/* model Wavefront OBJ: baris `v` dan `f` */
static void cl_model_obj(CTeks data, double px, double py, double pz, double skala, double hadap, int64_t warna) {
    double *v = NULL;
    size_t n = 0, kap = 0;
    double s = sin(hadap), c = cos(hadap);
    for (const char *p = data; *p;) {
        double x, y, z;
        if (p[0] == 'v' && p[1] == ' ' && sscanf(p + 2, "%lf %lf %lf", &x, &y, &z) == 3) {
            if (n == kap) {
                kap = kap ? kap * 2 : 64;
                v = realloc(v, kap * 3 * sizeof *v);
                if (!v) cl_galat(0, "memori habis");
            }
            x *= skala; y *= skala; z *= skala;
            v[n * 3] = px + x * c + z * s; v[n * 3 + 1] = py + y; v[n * 3 + 2] = pz - x * s + z * c;
            n++;
        } else if (p[0] == 'f' && p[1] == ' ') {
            const char *q = p + 2;
            long awal = -1, lalu = -1;
            for (;;) {
                while (*q == ' ' || *q == '\t') q++;
                char *akhir;
                long i = strtol(q, &akhir, 10);
                if (akhir == q) break;
                i = i < 0 ? (long)n + i : i - 1;
                q = akhir;
                while (*q && *q != ' ' && *q != '\t' && *q != '\n' && *q != '\r') q++;
                if (i < 0 || i >= (long)n) break;
                if (awal < 0) awal = i;
                else if (lalu < 0) lalu = i;
                else {
                    double *a = v + awal * 3, *b = v + lalu * 3, *d = v + i * 3;
                    cl_segitiga3d(a[0], a[1], a[2], b[0], b[1], b[2], d[0], d[1], d[2], warna);
                    lalu = i;
                }
            }
        }
        while (*p && *p != '\n') p++;
        if (*p) p++;
    }
    free(v);
}

#ifdef CLASE_GRAFIS
#define SDL_MAIN_HANDLED
#include <SDL.h>
static SDL_Window *cl_jendela; static SDL_Renderer *cl_gambar; static int cl_skala = 1;
static SDL_Texture *cl3_tekstur; static uint32_t *cl3_px; static int cl3_kotor;
static SDL_AudioDeviceID cl_suara;
static void cl3_titik(int x, int y, int32_t w) {
    cl3_px[y * cl3_w + x] = 0xFF000000u | (uint32_t)w;
    cl3_kotor = 1;
}
/* tempel lapisan 3D sebelum gambar 2D berikutnya */
static void cl3_siram(void) {
    if (!cl3_kotor) return;
    cl3_kotor = 0;
    SDL_UpdateTexture(cl3_tekstur, NULL, cl3_px, cl3_w * 4);
    SDL_RenderSetScale(cl_gambar, 1, 1);
    SDL_RenderCopy(cl_gambar, cl3_tekstur, NULL, NULL);
    SDL_RenderSetScale(cl_gambar, (float)cl_skala, (float)cl_skala);
    memset(cl3_px, 0, (size_t)cl3_w * (size_t)cl3_h * 4);
}
static int cl_audio_siap(void) {
    if (cl_suara) return 1;
    if (SDL_InitSubSystem(SDL_INIT_AUDIO)) return 0;
    SDL_AudioSpec s;
    memset(&s, 0, sizeof s);
    s.freq = 44100; s.format = AUDIO_S16SYS; s.channels = 1; s.samples = 1024;
    cl_suara = SDL_OpenAudioDevice(NULL, 0, &s, NULL, 0);
    if (cl_suara) SDL_PauseAudioDevice(cl_suara, 0);
    return cl_suara != 0;
}
static void cl_bunyi(int64_t frek, int64_t ms) {
    if (frek < 20 || frek > 20000 || ms <= 0 || !cl_audio_siap()) return;
    if (ms > 5000) ms = 5000;
    int n = (int)(44100 * ms / 1000), periode = (int)(44100 / frek);
    int16_t *d = malloc((size_t)n * 2);
    if (!d) return;
    for (int i = 0; i < n; i++) d[i] = (i % periode) * 2 < periode ? 3000 : -3000;
    SDL_QueueAudio(cl_suara, d, (Uint32)n * 2);
    free(d);
}
static void cl_putar_wav(CBiner wav) {
    SDL_AudioSpec s;
    Uint8 *d;
    Uint32 n;
    if (wav.n <= 0 || !cl_audio_siap() || !SDL_LoadWAV_RW(SDL_RWFromConstMem(wav.d, (int)wav.n), 1, &s, &d, &n)) return;
    SDL_AudioCVT c;
    if (SDL_BuildAudioCVT(&c, s.format, s.channels, s.freq, AUDIO_S16SYS, 1, 44100) >= 0) {
        c.len = (int)n;
        c.buf = malloc((size_t)n * (size_t)c.len_mult);
        if (c.buf) {
            memcpy(c.buf, d, n);
            if (!c.needed) SDL_QueueAudio(cl_suara, c.buf, n);
            else if (!SDL_ConvertAudio(&c)) SDL_QueueAudio(cl_suara, c.buf, (Uint32)c.len_cvt);
            free(c.buf);
        }
    }
    SDL_FreeWAV(d);
}
static void cl_game_selesai(void) {
    if (!cl_g_aktif) return;
    cl_g_aktif = 0;
    cl_suara = 0;
    SDL_Quit();
}
static void cl_game_mulai(CTeks judul, int64_t l, int64_t t, int64_t fps) {
    cl_g_l = l < 1 ? 1 : (int)l; cl_g_t = t < 1 ? 1 : (int)t; cl_g_fps = fps < 1 ? 30 : (int)fps;
    cl_skala = 800 / cl_g_l > 1 ? 800 / cl_g_l : 1;
    if (SDL_Init(SDL_INIT_VIDEO)) cl_galat(0, SDL_GetError());
    cl_jendela = SDL_CreateWindow(judul, SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED, cl_g_l * cl_skala, cl_g_t * cl_skala, 0);
    cl_gambar = cl_jendela ? SDL_CreateRenderer(cl_jendela, -1, 0) : NULL;
    if (!cl_gambar) cl_galat(0, SDL_GetError());
    SDL_RenderSetScale(cl_gambar, (float)cl_skala, (float)cl_skala);
    cl3_siapkan(cl_g_l * cl_skala, cl_g_t * cl_skala);
    free(cl3_px);
    cl3_px = calloc((size_t)cl3_w * (size_t)cl3_h, 4);
    cl3_tekstur = SDL_CreateTexture(cl_gambar, SDL_PIXELFORMAT_ARGB8888, SDL_TEXTUREACCESS_STREAMING, cl3_w, cl3_h);
    if (!cl3_px || !cl3_tekstur) cl_galat(0, "tidak bisa menyiapkan 3D");
    SDL_SetTextureBlendMode(cl3_tekstur, SDL_BLENDMODE_BLEND);
    cl_g_aktif = 1;
    cl_g_keluar = 0;
    cl_g_lalu = cl_kini();
    atexit(cl_game_selesai);
}
static void cl_g_warna(int64_t w) { SDL_SetRenderDrawColor(cl_gambar, (w >> 16) & 255, (w >> 8) & 255, w & 255, 255); }
static void cl_layar_bersih(void) {
    if (!cl_g_aktif) return;
    cl_g_warna(0);
    SDL_RenderClear(cl_gambar);
    cl3_bersih();
    memset(cl3_px, 0, (size_t)cl3_w * (size_t)cl3_h * 4);
    cl3_kotor = 0;
}
static void cl_gambar_kotak(int64_t x, int64_t y, int64_t l, int64_t t, int64_t w) {
    if (!cl_g_aktif) return;
    cl3_siram();
    SDL_Rect r = { (int)x, (int)y, (int)l, (int)t };
    cl_g_warna(w);
    SDL_RenderFillRect(cl_gambar, &r);
}
/* font 3x5 bawaan (tanpa SDL_ttf) */
static void cl_gambar_teks(int64_t x, int64_t y, CTeks s) {
    static const unsigned short angka[10] = {075557,026227,071747,071717,055711,074717,074757,071111,075757,075717};
    static const unsigned short huruf[26] = {025755,065656,034443,065556,074647,074644,034553,055755,072227,011152,055655,044447,057755,
        065555,025552,065644,025573,065655,034216,072222,055557,055552,055775,055255,055222,071247};
    if (!cl_g_aktif) return;
    cl3_siram();
    cl_g_warna(0xFFFFFF);
    for (; *s; s++, x += 4) {
        char c = *s;
        unsigned short g = c >= '0' && c <= '9' ? angka[c - '0'] : c >= 'a' && c <= 'z' ? huruf[c - 'a'] :
            c >= 'A' && c <= 'Z' ? huruf[c - 'A'] : c == ':' ? 002020 : c == '-' ? 000700 : c == '.' ? 000002 : c == '!' ? 022202 : 0;
        for (int i = 0; i < 15; i++)
            if (g & (1 << (14 - i))) SDL_RenderDrawPoint(cl_gambar, (int)x + i % 3, (int)y + i / 3);
    }
}
static void cl_g_tampil(void) { cl3_siram(); SDL_RenderPresent(cl_gambar); }
static void cl_g_input(void) {
    SDL_Event e;
    while (SDL_PollEvent(&e)) {
        if (e.type == SDL_QUIT) cl_g_keluar = 1;
        if (e.type == SDL_MOUSEBUTTONDOWN) { cl_g_sentuh = 1; cl_g_sx = e.button.x / cl_skala; cl_g_sy = e.button.y / cl_skala; }
        if (e.type == SDL_KEYDOWN) {
            SDL_Keycode k = e.key.keysym.sym;
            if (k == SDLK_UP) cl_g_tekan("atas"); else if (k == SDLK_DOWN) cl_g_tekan("bawah");
            else if (k == SDLK_LEFT) cl_g_tekan("kiri"); else if (k == SDLK_RIGHT) cl_g_tekan("kanan");
            else if (k == SDLK_SPACE) cl_g_tekan("spasi"); else if (k == SDLK_RETURN) cl_g_tekan("enter");
            else if (k > 32 && k < 127) { char s[2] = { (char)k, 0 }; cl_g_tekan(s); }
        }
    }
    /* tombol yang ditahan */
    const Uint8 *t = SDL_GetKeyboardState(NULL);
    if (t[SDL_SCANCODE_UP]) cl_g_tekan("atas");
    if (t[SDL_SCANCODE_DOWN]) cl_g_tekan("bawah");
    if (t[SDL_SCANCODE_LEFT]) cl_g_tekan("kiri");
    if (t[SDL_SCANCODE_RIGHT]) cl_g_tekan("kanan");
}
#else
typedef struct { char c[5]; int32_t depan, latar; } CSel;
static CSel *cl_layar;
/* dua piksel per sel memakai setengah blok */
static void cl3_titik(int x, int y, int32_t w) {
    CSel *s = &cl_layar[(y / 2) * cl_g_l + x];
    if (strcmp(s->c, "\xe2\x96\x80")) {
        s->depan = s->latar = s->latar < 0 ? 0 : s->latar;
        strcpy(s->c, "\xe2\x96\x80");
    }
    if (y & 1) s->latar = w; else s->depan = w;
}
static void cl_bunyi(int64_t frek, int64_t ms) {
    if (frek > 0 && ms > 0 && cl_g_aktif) { fputc('\a', stdout); fflush(stdout); }
}
static void cl_putar_wav(CBiner wav) { (void)wav; } /* hanya dengan --grafis */
#ifndef _WIN32
static struct termios cl_asli; static int cl_termios_ada;
#endif
static void cl_g_pulih(void) {
    fputs("\033[0m\033[?7h\033[?25h\033[?1000l\033[?1006l\033[?1049l", stdout);
    fflush(stdout);
#ifndef _WIN32
    if (cl_termios_ada) tcsetattr(0, TCSANOW, &cl_asli);
#endif
}
static void cl_g_sinyal(int s) { cl_g_pulih(); _exit(128 + s); }
static void cl_game_selesai(void) {
    if (!cl_g_aktif) return;
    cl_g_aktif = 0;
    cl_g_pulih();
}
static void cl_layar_bersih(void) {
    if (!cl_g_aktif) return;
    cl3_bersih();
    for (int i = 0; i < cl_g_l * cl_g_t; i++) {
        strcpy(cl_layar[i].c, " ");
        cl_layar[i].depan = 0xFFFFFF;
        cl_layar[i].latar = -1;
    }
}
static void cl_game_mulai(CTeks judul, int64_t l, int64_t t, int64_t fps) {
    static int terpasang;
    cl_g_l = l < 1 ? 1 : l > 400 ? 400 : (int)l;
    cl_g_t = t < 1 ? 1 : t > 200 ? 200 : (int)t;
    cl_g_fps = fps < 1 ? 30 : (int)fps;
    free(cl_layar);
    cl_layar = calloc((size_t)(cl_g_l * cl_g_t), sizeof(CSel));
    if (!cl_layar) cl_galat(0, "memori habis");
    cl3_siapkan(cl_g_l, cl_g_t * 2);
#ifdef _WIN32
    HANDLE h = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD mode;
    if (GetConsoleMode(h, &mode)) SetConsoleMode(h, mode | 0x0004);
    SetConsoleOutputCP(CP_UTF8);
#else
    if (!cl_termios_ada && !tcgetattr(0, &cl_asli)) {
        struct termios r = cl_asli;
        r.c_lflag &= ~(tcflag_t)(ICANON | ECHO);
        r.c_cc[VMIN] = 0;
        r.c_cc[VTIME] = 0;
        tcsetattr(0, TCSANOW, &r);
        cl_termios_ada = 1;
    }
#endif
    printf("\033]0;%s\007\033[?1049h\033[?7l\033[?25l\033[?1000h\033[?1006h\033[2J", judul);
    cl_g_aktif = 1;
    cl_g_keluar = 0;
    cl_g_lalu = cl_kini();
    if (!terpasang) {
        terpasang = 1;
        atexit(cl_game_selesai);
        signal(SIGINT, cl_g_sinyal);
        signal(SIGTERM, cl_g_sinyal);
    }
    cl_layar_bersih();
}
static void cl_g_sel(int64_t x, int64_t y, const char *c, size_t n, int32_t depan, int32_t latar) {
    if (x < 0 || y < 0 || x >= cl_g_l || y >= cl_g_t) return;
    CSel *s = &cl_layar[y * cl_g_l + x];
    memcpy(s->c, c, n);
    s->c[n] = 0;
    if (depan >= 0) s->depan = depan;
    if (latar >= 0) s->latar = latar;
}
static void cl_gambar_kotak(int64_t x, int64_t y, int64_t l, int64_t t, int64_t w) {
    if (!cl_g_aktif) return;
    int64_t x2 = x + l > cl_g_l ? cl_g_l : x + l, y2 = y + t > cl_g_t ? cl_g_t : y + t;
    for (int64_t j = y < 0 ? 0 : y; j < y2; j++)
        for (int64_t i = x < 0 ? 0 : x; i < x2; i++) cl_g_sel(i, j, " ", 1, -1, (int32_t)(w & 0xFFFFFF));
}
static void cl_gambar_teks(int64_t x, int64_t y, CTeks s) {
    if (!cl_g_aktif) return;
    while (*s) {
        size_t n = 1;
        while (n < 4 && ((unsigned char)s[n] & 0xC0) == 0x80) n++;
        cl_g_sel(x++, y, s, n, 0xFFFFFF, -1);
        s += n;
    }
}
static void cl_g_ukuran(int *kolom, int *baris) {
    *kolom = cl_g_l;
    *baris = cl_g_t;
#ifdef _WIN32
    CONSOLE_SCREEN_BUFFER_INFO i;
    if (GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &i)) {
        *kolom = i.srWindow.Right - i.srWindow.Left + 1;
        *baris = i.srWindow.Bottom - i.srWindow.Top + 1;
    }
#else
    struct winsize w;
    if (!ioctl(1, TIOCGWINSZ, &w) && w.ws_col && w.ws_row) { *kolom = w.ws_col; *baris = w.ws_row; }
#endif
}
static void cl_g_tampil(void) {
    static int lama_k, lama_b;
    int kolom, baris;
    cl_g_ukuran(&kolom, &baris);
    int lebar = kolom < cl_g_l ? kolom : cl_g_l, tinggi = baris < cl_g_t ? baris : cl_g_t;
    CBuf b = {0};
    cl_bufs(&b, "");
    if (kolom != lama_k || baris != lama_b) cl_bufs(&b, "\033[2J");
    lama_k = kolom;
    lama_b = baris;
    for (int y = 0; y < tinggi; y++) {
        char posisi[24];
        snprintf(posisi, sizeof posisi, "\033[%d;1H", y + 1);
        cl_bufs(&b, posisi); /* tanpa baris baru: layar tidak pernah menggulung */
        int32_t d = -2, l = -2;
        for (int x = 0; x < lebar; x++) {
            CSel *s = &cl_layar[y * cl_g_l + x];
            char e[64];
            if (s->depan != d) {
                d = s->depan;
                snprintf(e, sizeof e, "\033[38;2;%d;%d;%dm", (d >> 16) & 255, (d >> 8) & 255, d & 255);
                cl_bufs(&b, e);
            }
            if (s->latar != l) {
                l = s->latar;
                if (l < 0) cl_bufs(&b, "\033[49m");
                else {
                    snprintf(e, sizeof e, "\033[48;2;%d;%d;%dm", (l >> 16) & 255, (l >> 8) & 255, l & 255);
                    cl_bufs(&b, e);
                }
            }
            cl_bufs(&b, s->c);
        }
        cl_bufs(&b, "\033[0m");
    }
    fwrite(b.d, 1, b.n, stdout);
    fflush(stdout);
}
static void cl_g_input(void) {
#ifdef _WIN32
    while (_kbhit()) {
        int c = _getch();
        if (c == 0 || c == 224) {
            c = _getch();
            if (c == 72) cl_g_tekan("atas"); else if (c == 80) cl_g_tekan("bawah");
            else if (c == 75) cl_g_tekan("kiri"); else if (c == 77) cl_g_tekan("kanan");
        } else if (c == ' ') cl_g_tekan("spasi");
        else if (c == '\r') cl_g_tekan("enter");
        else { char s[2] = { (char)c, 0 }; cl_g_tekan(s); }
    }
#else
    char m[256];
    fd_set f;
    struct timeval nol = { 0, 0 };
    FD_ZERO(&f);
    FD_SET(0, &f);
    if (select(1, &f, NULL, NULL, &nol) <= 0) return;
    int n = (int)read(0, m, sizeof m - 1);
    for (int i = 0; i < n; i++) {
        m[n] = 0;
        if (m[i] == '\033' && i + 2 < n && m[i + 1] == '[') {
            int b, x, y, pakai = 0;
            char jenis;
            if (m[i + 2] == '<' && sscanf(m + i + 3, "%d;%d;%d%c%n", &b, &x, &y, &jenis, &pakai) == 4) {
                if (jenis == 'M') { cl_g_sentuh = 1; cl_g_sx = x - 1; cl_g_sy = y - 1; }
                i += 2 + pakai;
                continue;
            }
            const char *a = m[i + 2] == 'A' ? "atas" : m[i + 2] == 'B' ? "bawah" : m[i + 2] == 'C' ? "kanan" : m[i + 2] == 'D' ? "kiri" : NULL;
            if (a) cl_g_tekan(a);
            i += 2;
        } else if (m[i] == ' ') cl_g_tekan("spasi");
        else if (m[i] == '\n' || m[i] == '\r') cl_g_tekan("enter");
        else { char s[2] = { m[i], 0 }; cl_g_tekan(s); }
    }
#endif
}
#endif

static bool cl_game_berjalan(void) {
    static int pertama = 1;
    if (!cl_g_aktif) return false;
    if (!pertama) cl_g_tampil();
    pertama = 0;
    double sisa = 1.0 / cl_g_fps - (cl_kini() - cl_g_lalu);
    if (sisa > 0) cl_jeda((int64_t)(sisa * 1000.0));
    double kini = cl_kini();
    cl_g_delta = kini - cl_g_lalu;
    cl_g_lalu = kini;
    cl_g_ntombol = 0;
    cl_g_sentuh = 0;
    cl_g_input();
    if (cl_g_keluar) { cl_game_selesai(); pertama = 1; return false; }
    return true;
}
