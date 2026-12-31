import test from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { analyzeFrequencyResponse } from "./frequency-response.mjs";
import { frequencyResponseCsv } from "./spectrum.mjs";

const require = createRequire(import.meta.url);
const math = require("mathjs");
const Ajv = require("ajv");
const valid = new Ajv().compile(JSON.parse(readFileSync(new URL("./frequency-response.schema.json", import.meta.url))));
const { cases } = JSON.parse(readFileSync(new URL("./frequency-response.fixture.json", import.meta.url)));

function signal(length, taps) {
  const values = Array(length).fill(0);
  for (const { index, value } of taps) values[index] = value;
  return values;
}

function independentBands(channels, sampleRate) {
  const size = 2 ** Math.ceil(Math.log2(channels[0].length));
  const spectra = channels.map((channel) => {
    const peak = Math.max(...channel.map(Math.abs));
    const input = Array.from({ length: size }, (_, i) => peak > 0 ? (channel[i] ?? 0) / peak : 0);
    return { fft: math.fft(input), peak };
  });
  const result = [];
  for (let index = -30; index <= 24; index++) {
    const frequencyHz = 1000 * 2 ** (index / 6);
    const low = frequencyHz / 2 ** (1 / 12), high = frequencyHz * 2 ** (1 / 12);
    if (low > sampleRate / 2) break;
    const values = spectra.map(({ fft, peak }) => {
      if (!peak) return null;
      const magnitudes = [];
      for (let bin = 1; bin <= size / 2; bin++) {
        const frequency = bin * sampleRate / size;
        if (frequency >= low && frequency < high) {
          const { re, im } = fft[bin];
          magnitudes.push(Math.hypot(re, im));
        }
      }
      const maximum = Math.max(0, ...magnitudes);
      return maximum > 0 ? 20 * Math.log10(maximum * peak) + 10 * Math.log10(math.mean(magnitudes.map((value) => (value / maximum) ** 2))) : null;
    });
    result.push({ frequencyHz, leftDb: values[0], rightDb: values[1] });
  }
  return result;
}

test("full stereo impulse frequency response matches an independent FFT and the shared fixtures", () => {
  for (const item of cases) {
    const left = signal(item.frames, item.left), right = signal(item.frames, item.right);
    const expected = independentBands([left, right], item.sampleRate);
    const actual = analyzeFrequencyResponse(left, right, item.sampleRate);
    assert.ok(valid(actual), JSON.stringify(valid.errors));
    assert.equal(actual.sampleRate, item.sampleRate);
    assert.equal(actual.resolutionHz, item.sampleRate / 2 ** Math.ceil(Math.log2(item.frames)));
    assert.equal(actual.bands.length, expected.length, item.id);
    for (const [index, band] of actual.bands.entries()) {
      assert.equal(band.frequencyHz, expected[index].frequencyHz);
      for (const field of ["leftDb", "rightDb"]) {
        const reference = expected[index][field];
        if (reference === null) assert.equal(band[field], null);
        else assert.ok(Math.abs(band[field] - reference) < 1e-8, item.id + " " + band.frequencyHz + " " + field);
      }
    }
  }
});

test("rejects invalid input lengths and stops at Nyquist", () => {
  for (const [left, right, rate] of [[[1], [1], 48000], [[1, 0], [1, 0, 0], 48000], [[Infinity, 0], [1, 0], 48000], [[1, 0], [1, 0], NaN], [[1, 0], [1, 0], 7000]]) {
    assert.throws(() => analyzeFrequencyResponse(left, right, rate), RangeError);
  }
  const exact = analyzeFrequencyResponse([1, -1], [0, 0], 8000);
  const last = exact.bands.at(-1);
  assert.equal(last.frequencyHz, 4000);
  assert.ok(Math.abs(last.leftDb - 20 * Math.log10(2)) < 1e-10);
  assert.equal(last.rightDb, null);
});

test("frequency response CSV preserves full precision and leaves unavailable levels blank", async () => {
  const { csvParse } = await import("d3-dsv");
  const result = analyzeFrequencyResponse([1, 0, 0, 0], [0, 0, 0, 0], 8000);
  const csv = csvParse(frequencyResponseCsv(result));
  assert.deepEqual(csv.columns, ["frequency_hz", "left_db_re_unity", "right_db_re_unity", "sample_rate_hz", "fft_resolution_hz"]);
  assert.equal(csv.length, result.bands.length);
  for (const [index, row] of csv.entries()) {
    const band = result.bands[index];
    assert.equal(Number(row.frequency_hz), band.frequencyHz);
    assert.equal(row.left_db_re_unity, band.leftDb === null ? "" : String(band.leftDb));
    assert.equal(row.right_db_re_unity, "");
    assert.equal(Number(row.sample_rate_hz), result.sampleRate);
    assert.equal(Number(row.fft_resolution_hz), result.resolutionHz);
  }
});

test("the Acoustic room artifact advertises the same frequency response schema as Studio", () => {
  const declaration = new URL("../../🔨️modules/🚪️room/🗿️room-artifact.rs", import.meta.url);
  const source = readFileSync(declaration, "utf8");
  const include = source.match(/const HEADPHONE_FREQUENCY_RESPONSE: &str = include_str!\("([^"]+)"\);/);
  assert.ok(include, "native artifact includes the published result schema");
  assert.match(source, /SchemaExport \{ id: "headphone-frequency-response", leaves: facet\("", "", HEADPHONE_FREQUENCY_RESPONSE\) \}/);
  const native = readFileSync(new URL(include[1], declaration), "utf8");
  assert.equal(native, readFileSync(new URL("./frequency-response.schema.json", import.meta.url), "utf8"));
});

test("frequency response export follows the shared CSV interchange fixture", async () => {
  const { csvParse } = await import("d3-dsv");
  const fixture = JSON.parse(readFileSync(new URL("./frequency-response-export.fixture.json", import.meta.url), "utf8"));
  assert.ok(valid(fixture.result), JSON.stringify(valid.errors));
  const output = frequencyResponseCsv(fixture.result);
  assert.equal(output, fixture.csv);
  const rows = csvParse(output);
  assert.equal(rows[0].left_db_re_unity, "-3.125");
  assert.equal(rows[0].right_db_re_unity, "");
  assert.equal(rows[1].left_db_re_unity, "");
  assert.equal(rows[1].right_db_re_unity, "0");
});
