#!/usr/bin/env repo
/** 🔮️ Checks the target resize vectors against Three.js bounds. */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { Box3, Vector3 } from "three";

const fixture = JSON.parse(readFileSync(new URL("./🧫️fixtures/🔣️target-resize.json", import.meta.url), "utf8"));
for (const row of fixture.cases) {
  const delta = new Vector3(...row.delta).multiplyScalar(1000);
  const extent = row.kind === "box" ? new Vector3(...row.size) : new Vector3(row.size[0] * 2, row.size[0] * 2, row.size[1]);
  if (row.kind === "cylinder") delta.set(delta.x + delta.y, delta.x + delta.y, delta.z);
  const result = new Box3(new Vector3(), extent.add(delta)).getSize(new Vector3());
  const actual = row.kind === "box" ? result.toArray() : [result.x / 2, result.z];
  assert.ok(actual.every((value, i) => Math.abs(value - row.expected[i]) < 1e-9));
}
