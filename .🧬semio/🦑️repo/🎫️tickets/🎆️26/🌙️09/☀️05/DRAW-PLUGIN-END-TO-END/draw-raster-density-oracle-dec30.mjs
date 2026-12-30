import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { test } from "node:test";
import { Box2, Matrix3, Vector2, Vector3 } from "three";

const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
const affine = ([a, b, c, d, x, y]) => new Matrix3().set(a, c, x, b, d, y, 0, 0, 1);
const corners = ([x, y, w, h]) => [[x, y], [x + w, y], [x, y + h], [x + w, y + h]];

for (const row of fixture.cases) test(row.name, () => {
  const owner = affine(row.transform);
  const sampling = row.tile ? owner.clone().multiply(affine(row.tile)) : owner;
  const position = (x, y) => new Vector3(x, y, 1).applyMatrix3(sampling);
  const [w, h] = row.extent;
  const p = position(0, 0);
  const axisLengths = [position(w, 0).distanceTo(p), position(0, h).distanceTo(p)];
  const scale = Math.min(1, fixture.detail / Math.max(...row.source));
  const sharper = row.source.map(axis => Math.max(1, Math.floor(axis * scale)));
  const sourceShown = row.crop ? row.crop.slice(2) : row.source;
  const offscreen = Array.from({ length: row.repeatOffscreen ?? 0 }, () => [5000, 64, 100, 100, 1, 3]);
  const panes = [...offscreen, ...(row.panes ?? [[0, 0, 0, 0, row.zoom, row.dpr ?? 0]])];
  const needsDetail = panes.some(([cx, cy, width, height, zoom, dpr]) => {
    if (zoom <= 0 || dpr <= 0) return false;
    const density = zoom * dpr;
    if (row.panes && !row.unknownBounds) {
      const projection = affine([density, 0, 0, density, width * dpr / 2 - cx * density, height * dpr / 2 - cy * density]);
      const screen = projection.multiply(owner);
      const footprint = new Box2().setFromPoints(corners(row.ownerRect ?? [0, 0, w, h]).map(([x, y]) => {
        const point = new Vector3(x, y, 1).applyMatrix3(screen);
        return new Vector2(point.x, point.y);
      }));
      const clip = new Box2(new Vector2(-1, -1), new Vector2(width * dpr + 1, height * dpr + 1));
      if (!clip.intersectsBox(footprint)) return false;
    }
    return axisLengths.some((length, axis) => {
      const visibleSamples = row.samples[axis] * sourceShown[axis] / row.source[axis];
      return row.samples[axis] < sharper[axis] && length * density > visibleSamples;
    });
  });
  assert.equal(needsDetail ? fixture.detail : fixture.base, row.expected);
});
