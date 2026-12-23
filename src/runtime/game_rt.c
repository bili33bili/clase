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

#ifdef CLASE_GRAFIS
#include <SDL.h>
static SDL_Window *cl_jendela; static SDL_Renderer *cl_gambar; static int cl_skala = 1;
static void cl_game_selesai(void) {
    if (!cl_g_aktif) return;
    cl_g_aktif = 0;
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
    cl_g_aktif = 1;
    cl_g_keluar = 0;
    cl_g_lalu = cl_kini();
    atexit(cl_game_selesai);
}
static void cl_g_warna(int64_t w) { SDL_SetRenderDrawColor(cl_gambar, (w >> 16) & 255, (w >> 8) & 255, w & 255, 255); }
static void cl_layar_bersih(void) { if (cl_g_aktif) { cl_g_warna(0); SDL_RenderClear(cl_gambar); } }
static void cl_gambar_kotak(int64_t x, int64_t y, int64_t l, int64_t t, int64_t w) {
    if (!cl_g_aktif) return;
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
    cl_g_warna(0xFFFFFF);
    for (; *s; s++, x += 4) {
        char c = *s;
        unsigned short g = c >= '0' && c <= '9' ? angka[c - '0'] : c >= 'a' && c <= 'z' ? huruf[c - 'a'] :
            c >= 'A' && c <= 'Z' ? huruf[c - 'A'] : c == ':' ? 002020 : c == '-' ? 000700 : c == '.' ? 000002 : c == '!' ? 022202 : 0;
        for (int i = 0; i < 15; i++)
            if (g & (1 << (14 - i))) SDL_RenderDrawPoint(cl_gambar, (int)x + i % 3, (int)y + i / 3);
    }
}
static void cl_g_tampil(void) { SDL_RenderPresent(cl_gambar); }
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
#ifndef _WIN32
static struct termios cl_asli; static int cl_termios_ada;
#endif
static void cl_g_pulih(void) {
    fputs("\033[0m\033[?25h\033[?1000l\033[?1006l\033[?1049l", stdout);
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
    cl_layar = cl_alok(sizeof(CSel) * (size_t)(cl_g_l * cl_g_t));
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
    printf("\033]0;%s\007\033[?1049h\033[?25l\033[?1000h\033[?1006h\033[2J", judul);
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
static void cl_g_tampil(void) {
    CBuf b = {0};
    cl_bufs(&b, "\033[H");
    for (int y = 0; y < cl_g_t; y++) {
        int32_t d = -2, l = -2;
        for (int x = 0; x < cl_g_l; x++) {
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
        cl_bufs(&b, "\033[0m\r\n");
    }
    fwrite(b.d, 1, b.n, stdout);
    fflush(stdout);
    free(b.d);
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
