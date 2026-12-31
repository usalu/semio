import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Box3, Vector3 } from "three";
const data = JSON.parse(readFileSync(new URL("./🧫️fixtures/🔣️subset.json", import.meta.url), "utf8"));
const bin = new Box3(new Vector3(0, 0, 0), new Vector3(100, 80, 60));
for (const name of ["inside", "outside"]) {
  const item = new Box3(new Vector3(data[name].x, 0, 0), new Vector3(data[name].x + 20, 10, 30));
  const size = item.intersect(bin).getSize(new Vector3());
  assert.equal(size.x * size.y * size.z, data[name].packed ?? data[name].clipped);
}
