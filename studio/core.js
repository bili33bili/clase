// Core browser utilities for Clase Studio. No dependencies.
export function buildDictionary(pack, custom = {}) {
  const merged = {};
  for (const [canonical, aliases] of Object.entries(pack || {})) {
    for (const alias of aliases) {
      if (typeof alias === "string" && alias && alias !== canonical) merged[alias] = canonical;
    }
  }
  for (const [alias, canonical] of Object.entries(custom || {})) {
    if (typeof alias === "string" && alias.trim() && typeof canonical === "string" && canonical.trim()) {
      merged[alias.trim()] = canonical.trim();
    }
  }
  return merged;
}

// Replace identifiers only. Strings, escaped characters, and // comments remain byte-for-byte unchanged.
export function translateKeywords(source, dictionary) {
  let out = "", i = 0;
  const isStart = c => /[A-Za-z_]/.test(c || "");
  const isPart = c => /[A-Za-z0-9_]/.test(c || "");
  while (i < source.length) {
    const c = source[i];
    if (c === '"' || c === "'") {
      const quote = c, start = i++;
      while (i < source.length) {
        if (source[i] === "\\\\") { i += 2; continue; }
        if (source[i] === quote) { i++; break; }
        i++;
      }
      out += source.slice(start, i);
    } else if (c === "/" && source[i + 1] === "/") {
      const start = i;
      while (i < source.length && source[i] !== "\n") i++;
      out += source.slice(start, i);
    } else if (isStart(c)) {
      const start = i++;
      while (i < source.length && isPart(source[i])) i++;
      const word = source.slice(start, i);
      out += dictionary[word] || word;
    } else {
      out += c; i++;
    }
  }
  return out;
}

export function validateCustomDictionary(value) {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("Kamus khusus harus berupa objek JSON.");
  const valid = new Set(["ruang","pakai","aset","bentuk","fungsi","kembali","tetap","ubah","jika","lain","cocok","ulang","kali","selama","benar","salah","dan","atau","bukan","hentikan","lanjut"]);
  for (const [alias, canonical] of Object.entries(value)) {
    if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(alias) || !valid.has(canonical)) throw new Error("Entri tidak valid: " + alias + ". Nilai harus kata kunci kanonis Clase.");
  }
  return value;
}

export function runPreview(source) {
  // Deliberately limited preview runner: supports cetak("literal") and simple numeric expressions.
  // It is not a replacement for the Rust compiler or a security sandbox.
  const lines = source.split(/\r?\n/), output = [];
  for (let n = 0; n < lines.length; n++) {
    const line = lines[n].trim();
    if (!line || line.startsWith("//")) continue;
    const m = line.match(/^cetak\((.*)\)\s*;?$/);
    if (!m) return { output, error: "Pratinjau terbatas: baris " + (n + 1) + " belum didukung. Gunakan kompiler Rust untuk menjalankan program lengkap." };
    const expr = m[1].trim();
    if (/^"(?:[^"\\]|\\.)*"$/.test(expr)) {
      try { output.push(JSON.parse(expr)); } catch { return { output, error: "String tidak valid pada baris " + (n + 1) }; }
    } else if (/^[0-9+*/%(). \t-]+$/.test(expr)) {
      // Numeric-only arithmetic parser; no identifiers, calls, or property access.
      try {
        const tokens = expr.match(/\d+(?:\.\d+)?|[()+*/%-]/g) || [];
        if (tokens.join("") !== expr.replace(/\s/g, "")) throw new Error();
        const value = parseArithmetic(tokens);
        if (!Number.isFinite(value)) throw new Error();
        output.push(String(value));
      } catch { return { output, error: "Ekspresi angka tidak valid pada baris " + (n + 1) }; }
    } else return { output, error: "Pratinjau terbatas: ekspresi pada baris " + (n + 1) + " belum didukung." };
  }
  return { output, error: null };
}
function parseArithmetic(tokens) {
  let i = 0;
  function atom() {
    if (tokens[i] === "(") { i++; const v = sum(); if (tokens[i++] !== ")") throw new Error(); return v; }
    const t = tokens[i++]; if (!t || !/^\d/.test(t)) throw new Error(); return Number(t);
  }
  function product() { let v = atom(); while (["*","/","%"].includes(tokens[i])) { const op=tokens[i++], r=atom(); v=op==="*" ? v*r : op==="/" ? v/r : v%r; } return v; }
  function sum() { let v=product(); while (["+","-"].includes(tokens[i])) { const op=tokens[i++], r=product(); v=op==="+" ? v+r : v-r; } return v; }
  const v=sum(); if (i !== tokens.length) throw new Error(); return v;
}
