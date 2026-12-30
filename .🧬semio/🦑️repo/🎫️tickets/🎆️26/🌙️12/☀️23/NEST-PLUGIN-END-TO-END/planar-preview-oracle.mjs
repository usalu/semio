import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { polygonContains } from "d3-polygon";
const data = JSON.parse(readFileSync(new URL("./planar-preview-projection.json", import.meta.url)));

test("projection keeps committed sheets and freezes the gesture mapping", () => {
  const [a, b, candidate] = data.sheets;
  assert.equal(a.x, 0);
  assert.equal(b.x, a.x + a.width + data.gap);
  assert.equal(candidate.x, b.x + b.width + data.gap);
  const scale = data.canvasExtent / (candidate.x + candidate.width);
  const canvas = p => [(p[0] - 136) * scale, (25 - p[1]) * scale];
  const layout = p => [p[0] / scale + 136, 25 - p[1] / scale];
  const hit = p => data.sheets.find(s => polygonContains([[s.x, 0], [s.x + s.width, 0], [s.x + s.width, s.height], [s.x, s.height]], p));
  assert.deepEqual(data.preview[0].local.map((v, i) => v + (i === 0 ? candidate.x : 0)), data.candidateWorld);
  assert.equal(hit(layout(canvas(data.dropWorld)))?.copy, 1);
  assert.deepEqual(layout(canvas(data.dropWorld)).map((v, i) => Math.round(v - (i === 0 ? candidate.x : 0))), data.dropLocal);
  assert.notEqual(data.nextPreview[0].stockCopy, candidate.copy);
});
