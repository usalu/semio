import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { analyzeBinauralCorrelation } from "./binaural-correlation.mjs";
import { csvParse } from "d3-dsv";
import { binauralCorrelationCsv } from "./spectrum.mjs";

const require = createRequire(import.meta.url);
const math = require("mathjs");
const Ajv = require("ajv");
const read = (file) => JSON.parse(readFileSync(new URL(file, import.meta.url)));
const validate = new Ajv().compile(read("./binaural-correlation.schema.json"));
const { cases } = read("./binaural-correlation.fixture.json");

function samples(length, points) {
  const values = new Float64Array(length);
  for (const [index, value] of points) values[index] = value;
  return values;
}

function oracle(input, sampleRate, start, end, after) {
  const window = input.map((channel) => {
    const peak = Math.max(...channel.map(Math.abs));
    return Array.from(channel.slice(start, end), value => peak ? value / peak : 0);
  });
  const segment = window.map((channel) => channel.slice(after[0] - start, after[1] - start));
  const energies = segment.map(channel => channel.length ? math.dot(channel, channel) : 0);
  const totals = window.map((channel) => math.dot(channel, channel));
  if (energies.some((energy, index) => energy <= totals[index] * 1e-12)) return null;
  const [left, right] = segment;
  const scale = math.sqrt(energies[0]) * math.sqrt(energies[1]);
  const lags = [0];
  for (let distance = 1; distance <= Math.floor(sampleRate / 1000); distance++) lags.push(-distance, distance);
  let best;
  for (const lag of lags) {
    const slid = Array.from({length: right.length}, (_, index) => right[index + lag] ?? 0);
    const score = Math.min(1, Math.abs(math.dot(left, slid)) / scale);
    if (!best || score > best.coefficient + 1e-12) best = {coefficient: score, lagSeconds: lag / sampleRate};
  }
  return best;
}

test("broadband IACC agrees with independent shifted-vector dot products and the shared contract", () => {
  for (const item of cases) {
    const channels = [samples(item.frames,item.left), samples(item.frames,item.right)];
    const {sampleRate, onsetSeconds} = item;
    const start = Math.round(onsetSeconds * sampleRate);
    const split = Math.min(item.frames, start + Math.round(0.08 * sampleRate));
    const actual = analyzeBinauralCorrelation(...channels, sampleRate, onsetSeconds);
    assert.ok(validate(actual), JSON.stringify(validate.errors));
    assert.equal(actual.onsetSeconds, start / sampleRate);
    assert.equal(actual.durationSeconds, (item.frames - start) / sampleRate);
    assert.deepEqual(actual.bands.map(band => band.frequencyHz), sampleRate === 8000 ? [null,125,250,500,1000,2000] : [null,125,250,500,1000,2000,4000]);
    for (const [key, a, b] of [["early", start, split], ["late", split, item.frames], ["full", start, item.frames]]) {
      const expected = oracle(channels, sampleRate, start, item.frames, [a,b]);
      const value = actual.bands[0][key];
      if (!expected) assert.equal(value,null,item.id + " " + key);
      else {
        assert.ok(Math.abs(value.coefficient - expected.coefficient) < 1e-11, item.id + " " + key);
        assert.equal(value.lagSeconds,expected.lagSeconds,item.id + " " + key);
      }
    }
  }
});

test("correlation validates sample shape, rate and modeled onset", () => {
  for (const input of [[[1],[1],48000,0], [[1,0],[1,0,0],48000,0], [[1,0],[1,0],7999,0], [[1,0],[1,0],192001,0], [[1,NaN],[1,0],48000,0], [[1,0],[1,0],48000,-1], [[1,0],[1,0],48000,1]]) {
    assert.throws(() => analyzeBinauralCorrelation(...input), RangeError);
  }
  const exact = analyzeBinauralCorrelation([0,1], [1,0], 8000, 0).bands[0];
  assert.deepEqual(exact.early,{coefficient:1,lagSeconds:-1/8000});
  assert.equal(exact.late,null);
});

test("correlation CSV identifies its broadband row independently of frequency", () => {
  const result = analyzeBinauralCorrelation([0, 1], [1, 0], 8000, 0);
  const rows = csvParse(binauralCorrelationCsv(result));
  assert.equal(rows.length, result.bands.length);
  assert.equal(rows[0].band, "broadband");
  assert.equal(rows[0].frequency_hz, "");
  assert.equal(rows[0].early_iacc, "1");
  assert.equal(rows[0].early_lag_ms, "-0.125");
  assert.equal(rows[0].late_iacc, "");
  assert.equal(rows[0].late_lag_ms, "");
  assert.deepEqual(rows.slice(1).map(row => [row.band, Number(row.frequency_hz)]), result.bands.slice(1).map(band => ["octave", band.frequencyHz]));
});

test("portable correlation CSV preserves unavailable values and signed lags", () => {
  const { result, csv } = read("./binaural-correlation-export.fixture.json");
  assert.ok(validate(result), JSON.stringify(validate.errors));
  assert.equal(binauralCorrelationCsv(result), csv);
  const rows = csvParse(csv);
  assert.equal(rows[0].early_lag_ms, "-0.25");
  assert.equal(rows[0].late_iacc, "");
  assert.equal(rows[0].full_iacc, "0");
  assert.equal(rows[1].late_lag_ms, "-1");
});
