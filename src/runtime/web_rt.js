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
  argumen: (i) => (window.CLASE_ARG || new URLSearchParams(location.search).getAll("arg"))[i - 1] || "",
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
    cl.buatPad();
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
    cl.siram();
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
  game_selesai() { cl.aktif = false; if (cl.pad) { cl.pad.remove(); cl.pad = null; } },
  // tombol layar untuk HP
  pad: null,
  buatPad() {
    if (cl.pad) return;
    cl.pad = document.body.appendChild(document.createElement("div"));
    cl.pad.style.cssText = "display:flex;gap:8px;justify-content:center;padding:12px;user-select:none;touch-action:none";
    for (const [label, nama] of [["\u25C0", "kiri"], ["\u25B2", "atas"], ["\u25BC", "bawah"], ["\u25B6", "kanan"], ["OK", "spasi"]]) {
      const b = cl.pad.appendChild(document.createElement("button"));
      b.textContent = label;
      b.style.cssText = "font-size:22px;min-width:56px;min-height:56px;border-radius:12px";
      b.onpointerdown = (e) => { e.preventDefault(); cl.ditekan.add(nama); cl.tombolAktif.add(nama); };
      b.onpointerup = b.onpointerleave = b.onpointercancel = () => cl.ditekan.delete(nama);
    }
  },
  // ---- teks & matematika ----
  potong: (s, m, n) => Array.from(s).slice(Math.max(0, m), Math.max(0, m) + Math.max(0, n)).join(""),
  cari: (s, x) => { const i = s.indexOf(x); return i < 0 ? -1 : Array.from(s.slice(0, i)).length; },
  ganti: (s, a, b) => (a ? s.split(a).join(b) : s),
  huruf_besar: (s) => s.replace(/[a-z]/g, (c) => c.toUpperCase()),
  huruf_kecil: (s) => s.replace(/[A-Z]/g, (c) => c.toLowerCase()),
  pisah: (s, p) => (p ? s.split(p) : [s]),
  json_teks: (s) => JSON.stringify(s),
  lempar(s) { throw new Error(s); },
  latar_d: [],
  async tunggu_semua() { await Promise.all(cl.latar_d.splice(0)); },
  // hanya di APK yang dibuat dengan --izinkan-perintah
  perintah_sistem(c) { if (!window.ClaseHP) throw new Error("perintah sistem butuh APK --izinkan-perintah"); return window.ClaseHP.sistem(c); },
  perintah_keluaran(c) { if (!window.ClaseHP) throw new Error("perintah sistem butuh APK --izinkan-perintah"); return window.ClaseHP.keluaran(c); },
  // di browser/APK berkas disimpan di penyimpanan lokal
  baca_berkas(p) { try { return localStorage.getItem("clase:" + p) || ""; } catch { return ""; } },
  tulis_berkas(p, s) { try { localStorage.setItem("clase:" + p, s); return true; } catch { return false; } },
  hapus_berkas(p) { try { localStorage.removeItem("clase:" + p); return true; } catch { return false; } },
  env: () => "",
  ai_tanya: () => "AI tidak tersedia di browser/APK (kunci API tidak boleh ditanam)",
  pangkat: Math.pow, lantai: Math.floor, bulat: Math.round, mutlak: Math.abs,
  waktu_ms: () => Date.now(),
  hitung(s) {
    let i = 0, dalam = 0;
    const lewati = () => { while (s[i] === " ") i++; };
    const ambil = (c) => { lewati(); if (s[i] === c) { i++; return true; } return false; };
    const dasar = () => {
      if (++dalam > 200) return NaN;
      let v;
      if (ambil("-")) v = -pangkat();
      else if (ambil("+")) v = pangkat();
      else if (ambil("(")) { v = tambah(); if (!ambil(")")) v = NaN; }
      else {
        const m = /^(\d+(\.\d*)?|\.\d+)/.exec(s.slice(i));
        if (m) { i += m[0].length; v = Number(m[0]); } else v = NaN;
      }
      dalam--;
      return v;
    };
    const pangkat = () => { const v = dasar(); return ambil("^") ? Math.pow(v, pangkat()) : v; };
    const kali = () => {
      let v = pangkat();
      for (;;) { if (ambil("*")) v *= pangkat(); else if (ambil("/")) v /= pangkat(); else if (ambil("%")) v %= pangkat(); else return v; }
    };
    const tambah = () => { let v = kali(); for (;;) { if (ambil("+")) v += kali(); else if (ambil("-")) v -= kali(); else return v; } };
    const v = tambah();
    lewati();
    return i === s.length ? v : NaN;
  },
  log(s, warna) {
    cl.cetak("");
    const e = cl.keluar.appendChild(document.createElement("span"));
    e.style.color = warna; e.textContent = s + "\n";
  },
  log_merah: (s) => cl.log(s, "#e53935"), log_hijau: (s) => cl.log(s, "#43a047"), log_kuning: (s) => cl.log(s, "#f9a825"),
  // ---- antarmuka aplikasi ----
  klik: [], kini: new Set(), bangun: null,
  elemen(id, jenis) {
    let e = document.getElementById("cl-" + id);
    if (!e) {
      let akar = document.getElementById("clase-aplikasi");
      if (!akar) {
        akar = document.body.appendChild(document.createElement("div"));
        akar.id = "clase-aplikasi";
        akar.style.cssText = "display:flex;flex-direction:column;gap:10px;max-width:420px;margin:16px auto;padding:0 12px;font:18px system-ui";
      }
      e = akar.appendChild(document.createElement(jenis));
      e.id = "cl-" + id;
    }
    return e;
  },
  judul_aplikasi(s) { document.title = s; cl.elemen("judul", "h2").textContent = s; },
  buat_teks(id, s) { cl.elemen(id, "div").textContent = s; },
  buat_input(id, label) { cl.elemen(id, "input").placeholder = label; },
  buat_tombol(id, label, w) {
    const b = cl.elemen(id, "button");
    b.textContent = label;
    b.style.cssText = "padding:14px;border:0;border-radius:10px;font-size:18px;color:#fff;background:" + cl.warna(w);
    b.onclick = () => { cl.klik.push(id); cl.bangun?.(); };
  },
  ubah_teks(id, s) { const e = document.getElementById("cl-" + id); if (e) { if ("value" in e && e.tagName === "INPUT") e.value = s; else e.textContent = s; } },
  isi(id) { const e = document.getElementById("cl-" + id); return e ? (e.tagName === "INPUT" ? e.value : e.textContent) : ""; },
  async aplikasi_berjalan() {
    if (!cl.klik.length) await new Promise((r) => { cl.bangun = r; setTimeout(r, 100); });
    cl.kini = new Set(cl.klik.splice(0, 1));
    return true;
  },
  diklik: (id) => cl.kini.has(id),
  gaya_css(s) { document.head.appendChild(document.createElement("style")).textContent = s; },
  html(s) { const d = cl.elemen("html" + document.body.children.length, "div"); d.innerHTML = s; },
  jalankan_js(s) { new Function(s)(); },
  sinus: Math.sin, kosinus: Math.cos, memori_terpakai: () => 0,
  kam: [0, 0, 0, 0, 0], z: null, img: null, lapis: null, kotor: false,
  kamera3d(...k) { cl.kam = k; },
  siapkan3d() {
    const w = cl.kanvas.width, h = cl.kanvas.height;
    if (cl.lapis && cl.lapis.width === w && cl.lapis.height === h) return;
    cl.lapis = Object.assign(document.createElement("canvas"), { width: w, height: h });
    cl.img = cl.lapis.getContext("2d").createImageData(w, h);
    cl.z = new Float32Array(w * h);
  },
  siram() {
    if (!cl.kotor) return;
    cl.kotor = false;
    cl.lapis.getContext("2d").putImageData(cl.img, 0, 0);
    cl.ktx.save(); cl.ktx.setTransform(1, 0, 0, 1, 0, 0); cl.ktx.drawImage(cl.lapis, 0, 0); cl.ktx.restore();
    cl.img.data.fill(0);
  },
  segitiga3d(ax, ay, az, bx, by, bz, cx, cy, cz, warna) {
    cl.gambar3d([[ax, ay, az, 0, 0], [bx, by, bz, 0, 0], [cx, cy, cz, 0, 0]], warna, null);
  },
  segitiga3d_tekstur(ax, ay, az, bx, by, bz, cx, cy, cz, au, av, bu, bv, cu, cv, b) {
    cl.gambar3d([[ax, ay, az, au, av], [bx, by, bz, bu, bv], [cx, cy, cz, cu, cv]], 0xff00ff, cl.bmp(b));
  },
  bmp(b) {
    if (b.length < 54 || b[0] !== 66 || b[1] !== 77) return null;
    const d = new DataView(b.buffer, b.byteOffset, b.byteLength);
    const awal = d.getUint32(10, true), w = d.getInt32(18, true), h0 = d.getInt32(22, true), bpp = d.getUint16(28, true) / 8, h = Math.abs(h0);
    const baris = Math.floor((w * bpp * 8 + 31) / 32) * 4;
    if ((bpp !== 3 && bpp !== 4) || w < 1 || h < 1 || awal + baris * h > b.length) return null;
    return { b, awal, w, h, bpp, baris, atas: h0 < 0 };
  },
  gambar3d(v, warna, tk) {
    if (!cl.aktif) return;
    cl.siapkan3d();
    const e = v[1].map((x, i) => x - v[0][i]), g = v[2].map((x, i) => x - v[0][i]);
    const n = [e[1] * g[2] - e[2] * g[1], e[2] * g[0] - e[0] * g[2], e[0] * g[1] - e[1] * g[0]];
    const pj = Math.hypot(...n);
    if (!(pj > 0)) return;
    const terang = Math.min(1, 0.35 + 0.65 * Math.abs((n[0] * 0.4 + n[1] * 0.82 - n[2] * 0.41) / pj));
    const rgb = [16, 8, 0].map((s) => ((warna >> s) & 255) * terang);
    const [kx, ky, kz, hadap, dongak] = cl.kam;
    const sh = Math.sin(hadap), ch = Math.cos(hadap), sd = Math.sin(dongak), cd = Math.cos(dongak);
    v = v.map((p) => {
      const x = p[0] - kx, y = p[1] - ky, z = p[2] - kz, rz = x * sh + z * ch;
      return [x * ch - z * sh, y * cd - rz * sd, y * sd + rz * cd, p[3], p[4]];
    });
    const q = [];
    for (let i = 0; i < 3; i++) {
      const p = v[i], r = v[(i + 1) % 3];
      if (p[2] >= 0.1) q.push(p);
      if (p[2] >= 0.1 !== r[2] >= 0.1) { const k = (0.1 - p[2]) / (r[2] - p[2]); q.push(p.map((x, j) => x + (r[j] - x) * k)); }
    }
    for (let i = 2; i < q.length; i++) cl.raster(q[0], q[i - 1], q[i], rgb, tk, terang);
  },
  raster(a, b, c, rgb, tk, terang) {
    const w = cl.lapis.width, h = cl.lapis.height, d = cl.img.data;
    const p = [a, b, c].map((v) => [w / 2 + (v[0] / v[2]) * h, h / 2 - (v[1] / v[2]) * h, 1 / v[2], v[3] / v[2], v[4] / v[2]]);
    const [p0, p1, p2] = p;
    const luas = (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p1[1] - p0[1]) * (p2[0] - p0[0]);
    if (Math.abs(luas) < 1e-9) return;
    const xs = p.map((v) => v[0]), ys = p.map((v) => v[1]);
    for (let y = Math.max(0, Math.floor(Math.min(...ys))); y <= Math.min(h - 1, Math.ceil(Math.max(...ys))); y++) {
      for (let x = Math.max(0, Math.floor(Math.min(...xs))); x <= Math.min(w - 1, Math.ceil(Math.max(...xs))); x++) {
        const px = x + 0.5, py = y + 0.5;
        const u = ((p1[0] - px) * (p2[1] - py) - (p1[1] - py) * (p2[0] - px)) / luas;
        const s = ((p2[0] - px) * (p0[1] - py) - (p2[1] - py) * (p0[0] - px)) / luas;
        const t = 1 - u - s;
        if (u < 0 || s < 0 || t < 0) continue;
        const z = u * p0[2] + s * p1[2] + t * p2[2], i = y * w + x;
        if (z <= cl.z[i]) continue;
        cl.z[i] = z;
        if (tk) {
          let tu = (u * p0[3] + s * p1[3] + t * p2[3]) / z, tv = (u * p0[4] + s * p1[4] + t * p2[4]) / z;
          tu -= Math.floor(tu); tv -= Math.floor(tv);
          const ix = Math.min(tk.w - 1, Math.floor(tu * tk.w));
          let iy = Math.min(tk.h - 1, Math.floor(tv * tk.h));
          if (!tk.atas) iy = tk.h - 1 - iy;
          const q = tk.awal + iy * tk.baris + ix * tk.bpp;
          d.set([tk.b[q + 2] * terang, tk.b[q + 1] * terang, tk.b[q] * terang, 255], i * 4);
        } else d.set([rgb[0], rgb[1], rgb[2], 255], i * 4);
        cl.kotor = true;
      }
    }
  },
  model_obj(data, px, py, pz, skala, hadap, warna) {
    const v = [], s = Math.sin(hadap), c = Math.cos(hadap);
    for (const baris of data.split("\n")) {
      const k = baris.trim().split(/\s+/);
      if (k[0] === "v") {
        const [x, y, z] = k.slice(1, 4).map((n) => Number(n) * skala);
        v.push([px + x * c + z * s, py + y, pz - x * s + z * c]);
      } else if (k[0] === "f") {
        const i = k.slice(1).map((n) => { const a = parseInt(n, 10); return a < 0 ? v.length + a : a - 1; });
        for (let j = 2; j < i.length; j++) {
          if (v[i[0]] && v[i[j - 1]] && v[i[j]]) cl.segitiga3d(...v[i[0]], ...v[i[j - 1]], ...v[i[j]], warna);
        }
      }
    }
  },
  audio: null,
  bunyi(frek, ms) {
    cl.audio ||= new AudioContext();
    const o = cl.audio.createOscillator(), g = cl.audio.createGain();
    o.type = "square"; o.frequency.value = frek; g.gain.value = 0.08;
    o.connect(g).connect(cl.audio.destination);
    o.start(); o.stop(cl.audio.currentTime + ms / 1000);
  },
  putar_wav(b) { new Audio(URL.createObjectURL(new Blob([b], { type: "audio/wav" }))).play().catch(() => {}); },
  waktu_delta: () => cl.delta,
  tombol: (n) => cl._tombol.has(n),
  sentuh_aktif: () => cl._aktifSentuh,
  sentuh_x: () => cl._x,
  sentuh_y: () => cl._y,
  warna: (w) => "#" + (w & 0xffffff).toString(16).padStart(6, "0"),
  layar_bersih() { if (cl.z) { cl.z.fill(0); cl.img.data.fill(0); cl.kotor = false; } if (cl.ktx) { cl.ktx.fillStyle = "#000"; cl.ktx.fillRect(0, 0, cl.l, cl.t); } },
  gambar_kotak(x, y, l, t, w) { cl.siram(); if (cl.ktx) { cl.ktx.fillStyle = cl.warna(w); cl.ktx.fillRect(x, y, l, t); } },
  gambar_teks(x, y, s) { cl.siram(); if (cl.ktx) { cl.ktx.fillStyle = "#fff"; cl.ktx.font = "1px monospace"; cl.ktx.textBaseline = "top"; cl.ktx.fillText(s, x, y); } },
};
// batas RAM 500 MB (heap JavaScript, bila WebView/Chrome melaporkannya): muat ulang
setInterval(() => { if (performance.memory && performance.memory.usedJSHeapSize > 500 * 1048576) location.reload(); }, 2000);
