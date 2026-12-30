import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Ray, Vector3 } from "three";

const rows = JSON.parse(await readFile(process.argv[2], "utf8"));
const vector = values => new Vector3(values[0], values[1], 0);
for (const row of rows) {
  const raw = vector(row.raw);
  const target = vector(row.raw.map(value => Math.round(value / 10) * 10));
  if (row.ray) {
    const start = vector(row.from);
    const ray = new Ray(start, vector(row.ray).normalize());
    const direction = ray.closestPointToPoint(raw, new Vector3());
    if (row.mode === "polar") assert.ok(direction.distanceTo(raw) <= 8);
    target.copy(ray.closestPointToPoint(target, new Vector3()));
  } else if (row.mode === "polar") {
    const start = vector(row.from);
    const nearest = Math.min(...Array.from({ length: 8 }, (_, index) => {
      const angle = index * Math.PI / 4;
      const ray = new Ray(start, new Vector3(Math.cos(angle), Math.sin(angle), 0));
      return ray.distanceToPoint(raw);
    }));
    assert.ok(nearest > 8);
  }
  assert.ok(target.distanceTo(vector(row.point)) < 1e-8, row.mode);
}
console.log("Three.js verified " + rows.length + " grid and direction fixtures");
