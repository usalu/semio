import test from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { roomModes } from "./modes.mjs";

const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const math = require("mathjs");
const fixture = JSON.parse(readFileSync(new URL("./modes.fixture.json", import.meta.url)));
const valid = new Ajv().compile(JSON.parse(readFileSync(new URL("./modes.schema.json", import.meta.url))));
const validRequest = new Ajv().compile(JSON.parse(readFileSync(new URL("./modes-request.schema.json", import.meta.url))));

function frequencies(dimensions, temperature, ceiling) {
  const scale = 171.5 * math.sqrt((temperature + 273.15) / 293.15);
  const [xLimit, yLimit, zLimit] = dimensions.map((dimension) => Math.floor(ceiling * dimension / scale));
  const result = [];
  for (let x = 0; x <= xLimit; x++) {
    for (let y = 0; y <= yLimit; y++) {
      for (let z = 0; z <= zLimit; z++) {
        const frequency = scale * math.norm([x / dimensions[0], y / dimensions[1], z / dimensions[2]]);
        if (frequency > 0 && frequency <= ceiling) result.push(frequency);
      }
    }
  }
  return result.sort((first, second) => first - second);
}

test("bounded room modes match the shared fixture and independent mathjs enumeration", () => {
  for (const candidate of fixture.cases) {
    const [width, depth, height] = candidate.dimensions;
    const { temperature, ceilingHz } = candidate;
    assert.ok(validRequest({ width, depth, height, temperature, ceilingHz }), JSON.stringify(validRequest.errors));
    const result = roomModes({ width, depth, height, temperature }, ceilingHz);
    assert.ok(valid(result), JSON.stringify(valid.errors));
    assert.equal(result.ceilingHz, ceilingHz);
    assert.equal(result.truncated, candidate.truncated, candidate.name);
    assert.deepEqual(result.modes[0]?.indices ?? null, candidate.first, candidate.name);
    if (candidate.roundedHz !== null) assert.equal(Number(result.modes[0].frequencyHz.toFixed(1)), candidate.roundedHz);
    const expected = frequencies(candidate.dimensions, temperature, candidate.oracleCeilingHz ?? ceilingHz);
    assert.equal(result.modes.length, Math.min(expected.length, 64));
    const seen = new Set();
    for (const [index, mode] of result.modes.entries()) {
      assert.ok(Math.abs(mode.frequencyHz - expected[index]) < 1e-10, candidate.name + " mode " + index);
      const n = mode.indices.filter(Boolean).length;
      assert.equal(mode.kind, ["axial", "tangential", "oblique"][n - 1]);
      assert.ok(!seen.has(mode.indices.join(",")));
      seen.add(mode.indices.join(","));
    }
  }
});

test("retains tied cube modes and rejects invalid dimensions, temperature and ceilings", () => {
  const room = { width: 4, depth: 4, height: 4, temperature: 20 };
  assert.deepEqual(roomModes(room, 100).modes.slice(0, 3).map((mode) => mode.indices), [[0, 0, 1], [0, 1, 0], [1, 0, 0]]);
  for (const [data, ceiling] of [[{ ...room, width: 0 }, 100], [{ ...room, depth: Infinity }, 100], [{ ...room, temperature: NaN }, 100], [room, 49], [room, 501], [room, NaN]]) {
    assert.throws(() => roomModes(data, ceiling), RangeError);
    if ([data.width, data.depth, data.height, data.temperature, ceiling].every(Number.isFinite)) {
      assert.equal(validRequest({ ...data, ceilingHz: ceiling }), false);
    }
  }
  assert.equal(valid({ ceilingHz: 200, modes: [{ indices: [0, 0, 0], frequencyHz: 1, kind: "axial" }], truncated: false }), false);
});
