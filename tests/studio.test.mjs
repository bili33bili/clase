import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { buildDictionary, translateKeywords, validateCustomDictionary, runPreview } from "../studio/core.js";

const vocab = JSON.parse(await readFile(new URL("../studio/kosakata.json", import.meta.url), "utf8"));

test("delapan paket kosakata tersedia", () => {
  assert.equal(Object.keys(vocab.bahasa).length, 8);
  for (const pack of Object.values(vocab.bahasa)) assert.ok(pack.fungsi.length > 0);
});
test("terjemahan hanya mengubah token di luar string dan komentar", () => {
  const d = buildDictionary(vocab.bahasa.English);
  const src = 'function hello() { // function comment\n cetak("function if"); if (true) {} }';
  const got = translateKeywords(src, d);
  assert.match(got, /^fungsi hello\(\)/);
  assert.match(got, /\/\/ function comment/);
  assert.match(got, /"function if"/);
  assert.match(got, / jika \(benar\)/);
});
test("kamus kustom hanya menerima kata kunci kanonis", () => {
  assert.deepEqual(validateCustomDictionary({ fn: "fungsi" }), { fn: "fungsi" });
  assert.throws(() => validateCustomDictionary({ fn: "eval" }));
  assert.throws(() => validateCustomDictionary(["fungsi"]));
});
test("pratinjau mendukung cetak string dan aritmetika", () => {
  assert.deepEqual(runPreview('cetak("Halo")\ncetak(4 + 8)').output, ["Halo", "12"]);
  assert.equal(runPreview('cetak(1 + 2 * 3)').error, null);
});
test("pratinjau menolak kode yang belum didukung", () => {
  assert.match(runPreview('ubah x :: Angka = 2').error, /belum didukung/);
  assert.match(runPreview('cetak(window.location)').error, /belum didukung/);
});

test("penerjemah menjaga escape sequence dalam string", () => {
  const d = buildDictionary(vocab.bahasa.English);
  const src = 'cetak("kutip \\"function\\" dan \\\\ path") // if tetap';
  const got = translateKeywords(src, d);
  assert.equal(got, src);
});

// WebGL geometry tests are in webgl.test.mjs and picked up by the CI glob.
