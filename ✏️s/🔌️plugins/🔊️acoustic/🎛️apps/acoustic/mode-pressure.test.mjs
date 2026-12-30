import test from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { modePressureSlice } from "./modes.mjs";

const require = createRequire(import.meta.url);
const math = require("mathjs");
const Ajv = require("ajv");
const valid = new Ajv().compile(JSON.parse(readFileSync(new URL("./mode-pressure.schema.json", import.meta.url))));
const { cases } = JSON.parse(readFileSync(new URL("./mode-pressure.fixture.json", import.meta.url)));
const near = (a, b) => assert.ok(Math.abs(a - b) < 1e-12, a + " != " + b);

test("signed pressure slices include the room boundaries and match the independent cosine oracle", () => {
  for (const fixture of cases) {
    const [width, depth, height] = fixture.dimensions;
    const { indices, columns, rows } = fixture;
    const [nx, ny, nz] = indices;
    const plane = modePressureSlice({ width, depth, height }, indices, fixture.height, columns, rows);
    assert.ok(valid(plane), JSON.stringify(valid.errors));
    assert.deepEqual(plane.indices, indices);
    assert.notEqual(plane.indices, indices);
    assert.equal(plane.height, fixture.height);
    assert.equal(plane.columns, columns);
    assert.equal(plane.rows, rows);
    assert.equal(plane.values.length, rows * columns);

    for (let y = 0; y < rows; y++) {
      for (let x = 0; x < columns; x++) {
        const independent = math.prod([
          math.cos(math.pi * nx * x / (columns - 1)),
          math.cos(math.pi * ny * y / (rows - 1)),
          math.cos(math.pi * nz * fixture.height / height),
        ]);
        near(plane.values[y * columns + x], independent);
      }
    }
    for (const sample of fixture.samples) near(plane.values[sample.y * columns + sample.x], sample.value);
  }
});

test("validates the mode, height, geometry and bounded grid", () => {
  const room = { width: 10, depth: 8, height: 3 };
  for (const invalid of [[0, 0, 0], [1, , 0], [1, -1, 0], [1, 0.1, 0], [1, 321, 0], [1, 0], null]) {
    assert.throws(() => modePressureSlice(room, invalid, 1.5), RangeError);
  }
  for (const height of [-1, 3.01, NaN, Infinity]) assert.throws(() => modePressureSlice(room, [1, 0, 0], height), RangeError);
  for (const [columns, rows] of [[1, 3], [3, 130], [2.5, 5], [NaN, 5]]) {
    assert.throws(() => modePressureSlice(room, [1, 0, 0], 1.5, columns, rows), RangeError);
  }
  assert.throws(() => modePressureSlice({ ...room, depth: 0 }, [1, 0, 0], 1.5), RangeError);
  assert.throws(() => modePressureSlice(null, [1, 0, 0], 1.5), RangeError);
  const largest = modePressureSlice(room, [0, 0, 1], 0, 129, 129);
  assert.ok(valid(largest));
  assert.equal(largest.values.length, 16641);
  assert.ok(largest.values.every((value) => value === 1));
});
