// Runtime Clase untuk browser
"use strict";
const cl = {
  keluar: null, kanvas: null, ktx: null, tombolAktif: new Set(), ditekan: new Set(), sentuh: null, delta: 0, lalu: 0, fps: 30, aktif: false,
  teks(v, d, dalam) {
    if (d === "d") return Number.isInteger(v) && Math.abs(v) < 1e10 ? v.toFixed(1) : String(Number(v.toPrecision(10)));
    if (d === "b") return v ? "benar" : "salah";
    if (d === "i") return String(v);
    if (d === "s") return dalam ? '"' + v + '"' : v;
    if (d === "bin") return "<Biner " + v.length + " byte>";
    if (d[0] === "D") return "[" + v.map((x) => cl.teks(x, d[1], true)).join(", ") + "]";
    return d[1] + "(" + d[2].map(([k, t]) => k + ": " + cl.teks(v[k], t)).join(", ") + ")";
  },
  cetak(s) {
    console.log(s);
    if (!cl.keluar) {
      cl.keluar = document.getElementById("clase-keluaran") || document.body.appendChild(document.createElement("pre"));
    }
    cl.keluar.textContent += s + "\n";
  },
  salin: (v) => structuredClone(v),
  bagi(a, b) { if (b === 0) throw new Error("pembagian dengan nol"); return Math.trunc(a / b); },
  sisa(a, b) { if (b === 0) throw new Error("pembagian dengan nol"); return a % b; },
  di(l, i) { if (i < 0 || i >= l.length) throw new Error("indeks di luar jangkauan daftar"); return i; },
  angka: (v) => Math.trunc(Number.parseFloat(v)) || 0,
  desimal: (v) => Number.parseFloat(v) || 0,
  panjang: (v) => typeof v === "string" ? new TextEncoder().encode(v).length : v.length,
  akar: Math.sqrt,
  acak_angka(a, b) { if (b < a) [a, b] = [b, a]; return a + Math.floor(Math.random() * (b - a + 1)); },
  baca: () => window.prompt("") || "",
  argumen: (i) => new URLSearchParams(location.search).getAll("arg")[i - 1] || "",
  jeda: (ms) => new Promise((r) => setTimeout(r, ms)),
  keluar_program() { throw new Error("program selesai"); },
  teks_dari: (b) => new TextDecoder().decode(b),
  async http_ambil(u) { try { return await (await fetch(u)).text(); } catch { return ""; } },
  async http_kirim(u, isi) {
    try { return await (await fetch(u, { method: "POST", headers: { "Content-Type": "application/json" }, body: isi })).text(); } catch { return ""; }
  },
  json_ambil(j, jalur) {
    try {
      let v = JSON.parse(j);
      for (const k of jalur.split(".").filter(Boolean)) v = v[k];
      return v === undefined ? "" : typeof v === "string" ? v : JSON.stringify(v);
    } catch { return ""; }
  },
  // server web tidak berlaku di browser: halaman sudah disajikan
  web_rute() {}, web_layani() {}, web_layani_folder() {},
  game_mulai(judul, l, t, fps) {
    document.title = judul;
    const skala = Math.max(1, Math.floor(Math.min(800, innerWidth) / l));
    const k = cl.kanvas || document.body.appendChild(document.createElement("canvas"));
    cl.kanvas = k;
    k.width = l * skala; k.height = t * skala; k.style.maxWidth = "100%";
    cl.ktx = k.getContext("2d");
    cl.ktx.setTransform(skala, 0, 0, skala, 0, 0);
    cl.fps = fps; cl.aktif = true; cl.l = l; cl.t = t;
    const nama = (e) => ({ ArrowUp: "atas", ArrowDown: "bawah", ArrowLeft: "kiri", ArrowRight: "kanan", " ": "spasi", Enter: "enter" })[e.key] || e.key;
    onkeydown = (e) => { cl.ditekan.add(nama(e)); cl.tombolAktif.add(nama(e)); };
    onkeyup = (e) => cl.ditekan.delete(nama(e));
    k.onpointerdown = (e) => {
      const r = k.getBoundingClientRect();
      cl.sentuh = [Math.floor(((e.clientX - r.left) / r.width) * l), Math.floor(((e.clientY - r.top) / r.height) * t)];
    };
  },
  _baru: null, _x: 0, _y: 0, _aktifSentuh: false, _tombol: new Set(),
  async game_berjalan() {
    if (!cl.aktif) return false;
    await cl.jeda(1000 / cl.fps);
    await new Promise(requestAnimationFrame);
    const kini = performance.now();
    cl.delta = cl.lalu ? (kini - cl.lalu) / 1000 : 1 / cl.fps;
    cl.lalu = kini;
    cl._tombol = new Set([...cl.tombolAktif, ...cl.ditekan]);
    cl.tombolAktif.clear();
    cl._aktifSentuh = !!cl.sentuh;
    if (cl.sentuh) [cl._x, cl._y] = cl.sentuh;
    cl.sentuh = null;
    return true;
  },
  game_selesai() { cl.aktif = false; },
  waktu_delta: () => cl.delta,
  tombol: (n) => cl._tombol.has(n),
  sentuh_aktif: () => cl._aktifSentuh,
  sentuh_x: () => cl._x,
  sentuh_y: () => cl._y,
  warna: (w) => "#" + (w & 0xffffff).toString(16).padStart(6, "0"),
  layar_bersih() { if (cl.ktx) { cl.ktx.fillStyle = "#000"; cl.ktx.fillRect(0, 0, cl.l, cl.t); } },
  gambar_kotak(x, y, l, t, w) { if (cl.ktx) { cl.ktx.fillStyle = cl.warna(w); cl.ktx.fillRect(x, y, l, t); } },
  gambar_teks(x, y, s) { if (cl.ktx) { cl.ktx.fillStyle = "#fff"; cl.ktx.font = "1px monospace"; cl.ktx.textBaseline = "top"; cl.ktx.fillText(s, x, y); } },
};
