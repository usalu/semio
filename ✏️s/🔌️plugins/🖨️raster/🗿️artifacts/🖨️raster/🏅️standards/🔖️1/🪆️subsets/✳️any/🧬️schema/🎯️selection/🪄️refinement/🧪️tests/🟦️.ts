import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./🧫️fixtures/🔣️.json";

const { width, height } = fixture;
const decode = (spans: number[][]) => {
  const coverage = new Uint8Array(width * height);
  for (const [start, length, alpha] of spans) coverage.fill(alpha, start, start + length);
  return coverage;
};
const image = (coverage: Uint8Array) => sharp(coverage, { raw: { width, height, channels: 1 } });
const bytes = async (pipeline: sharp.Sharp) => new Uint8Array(await pipeline.toColourspace("b-w").raw().toBuffer());
const source = decode(fixture.selection);

// libvips morphology is binary and treats dark as foreground: `erode` is the maximum, `dilate` the minimum. A grayscale
// maximum or minimum is exact exactly when every threshold of the result equals the binary morphology of that threshold.
for (const row of fixture.cases.filter((row) => row.method === "grow" || row.method === "shrink")) {
  test(`${row.method} ${row.radius} equals libvips morphology at every coverage level`, async () => {
    const expected = decode(row.spans);
    const levels = new Set([...source, ...expected].filter(Boolean));
    for (const level of levels) {
      const binary = source.map((value) => (value >= level ? 255 : 0));
      const oracle = await bytes(row.method === "grow" ? image(binary).erode(row.radius) : image(binary).dilate(row.radius));
      expect(oracle).toEqual(expected.map((value) => (value >= level ? 255 : 0)));
    }
  });
}

// Border is the grown coverage minus the shrunk coverage, both taken per threshold level from libvips.
for (const row of fixture.cases.filter((row) => row.method === "border")) {
  test(`border ${row.radius} equals libvips dilation minus erosion`, async () => {
    const sum = async (erode: boolean) => {
      const total = new Uint8Array(width * height);
      for (const level of [...new Set(source.filter(Boolean))].sort((a, b) => a - b)) {
        const binary = image(source.map((value) => (value >= level ? 255 : 0)));
        const morphed = await bytes(erode ? binary.erode(row.radius) : binary.dilate(row.radius));
        morphed.forEach((value, index) => value && (total[index] = level));
      }
      return total;
    };
    const [grown, shrunk] = [await sum(true), await sum(false)];
    expect(decode(row.spans)).toEqual(grown.map((value, index) => value - shrunk[index]));
  });
}

// Feather is three box passes, libvips a sampled and truncated Gaussian rounded to 8 bits per axis.
for (const row of fixture.cases.filter((row) => row.method === "feather")) {
  test(`feather ${row.radius} stays within the tolerance of a libvips Gaussian`, async () => {
    const expected = decode(row.spans);
    const oracle = await bytes(image(source).blur({ sigma: row.radius / 2, precision: "float", minAmplitude: 0.001 }));
    expect(oracle.length).toBe(expected.length);
    expect(Math.max(...expected.map((value, index) => Math.abs(value - oracle[index])))).toBeLessThanOrEqual(fixture.featherTolerance);
  });
}

test("colour range equals libvips per-channel thresholds", async () => {
  const { colourRange } = fixture;
  const count = colourRange.width * colourRange.height;
  const within = new Uint8Array(count).fill(255);
  for (let channel = 0; channel < 4; channel++) {
    const plane = Uint8Array.from({ length: count }, (_, index) => colourRange.rgba[index * 4 + channel]);
    const read = () => sharp(plane, { raw: { width: colourRange.width, height: colourRange.height, channels: 1 } });
    const wanted = colourRange.reference[channel];
    const low = wanted - colourRange.tolerance;
    const high = wanted + colourRange.tolerance + 1;
    const atLeastLow = low <= 0 ? new Uint8Array(count).fill(255) : await bytes(read().threshold(low));
    const aboveHigh = high > 255 ? new Uint8Array(count) : await bytes(read().threshold(high));
    within.forEach((value, index) => (within[index] = value & atLeastLow[index] & ~aboveHigh[index]));
  }
  expect(Array.from(within)).toEqual(colourRange.matched);
});

// Smooth is a box mean steepened around one half; libvips computes the same mean as a normalised convolution.
for (const row of fixture.cases.filter((row) => row.method === "smooth")) {
  test(`smooth ${row.radius} equals a steepened libvips box mean within rounding`, async () => {
    const side = 2 * row.radius + 1;
    const mean = await bytes(image(source).convolve({ width: side, height: side, kernel: new Array(side * side).fill(1) }));
    const expected = decode(row.spans);
    const steep = (value: number) => Math.min(255, Math.max(0, (value - 127.5) * (row.radius + 1) + 127.5));
    expect(Math.max(...expected.map((value, index) => Math.abs(value - steep(mean[index]))))).toBeLessThanOrEqual(row.radius + 1);
  });
}

for (const row of fixture.cases.filter((row) => row.method === "contrast")) {
  test(`contrast ${row.radius} equals a libvips line through one half`, async () => {
    const slope = 100 / (101 - Math.min(row.radius, 100));
    const oracle = await bytes(image(source).linear(slope, 127.5 * (1 - slope)));
    const expected = decode(row.spans);
    expect(Math.max(...expected.map((value, index) => Math.abs(value - oracle[index])))).toBeLessThanOrEqual(1);
  });
}
