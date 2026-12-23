import test from "node:test";
import assert from "node:assert/strict";
import { createCubeGeometry } from "../studio/webgl.js";

test("geometri kubus WebGL memiliki 24 vertex dan 36 indeks", () => {
  const { vertices, indices } = createCubeGeometry();
  assert.equal(vertices.length, 24 * 6);
  assert.equal(indices.length, 36);
  assert.ok([...indices].every(i => i < 24));
  assert.ok([...vertices].every(Number.isFinite));
});
