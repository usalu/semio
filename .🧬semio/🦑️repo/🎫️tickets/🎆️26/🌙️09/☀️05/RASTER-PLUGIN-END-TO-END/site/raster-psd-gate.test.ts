import { expect, test } from "bun:test";
import { inflateSync } from "node:zlib";
import { rasterPsdFixturePixelsV1, rasterPsdFlatFixtureV1, rasterPsdZipFixtureV1 } from "./raster-psd-gate.ts";
import { rasterReleaseScenarioNamesV1 } from "./raster-release-browser.ts";

test("the neutral PSD composite occupies its exact centred extent", async () => {
  const pixels = await rasterPsdFixturePixelsV1();
  expect(pixels.length).toBe(512 * 512 * 4);
  expect(await rasterPsdFixturePixelsV1("psb")).toEqual(pixels);
  const rgba = (x: number, y: number) => [...pixels.subarray((512 * y + x) * 4, (512 * y + x) * 4 + 4)];
  expect(rgba(253, 254)).toEqual([24, 31, 38, 255]);
  expect(rgba(258, 257)).toEqual([21, 28, 35, 255]);
  expect(rgba(252, 254)).toEqual([0, 0, 0, 0]);
  expect(rgba(258, 258)).toEqual([0, 0, 0, 0]);
  expect(pixels.filter((value, index) => index % 4 === 3 && value > 0).length).toBe(24);
});

test("the packed PSD probe can be selected", () => {
  const old = process.env.RASTER_PSD_GATE;
  try {
    process.env.RASTER_PSD_GATE = "1";
    const cases = rasterReleaseScenarioNamesV1();
    for (const name of ["Flattened PSD chooser and history", "Flattened PackBits PSB chooser and history", "Flattened ZIP PSD chooser and history", "Flattened ZIP-prediction PSB chooser and history", "Editable layered PSD import and visibility history", "Layered PSD Open, export and reopen"]) {
      expect(cases.filter(caseName => caseName === name)).toHaveLength(1);
      expect(rasterReleaseScenarioNamesV1(true).filter(caseName => caseName === name)).toHaveLength(1);
    }
  } finally {
    if (old === undefined) delete process.env.RASTER_PSD_GATE;
    else process.env.RASTER_PSD_GATE = old;
  }
});

test("ZIP PSD and ZIP-prediction PSB encode the neutral RGB composite", async () => {
  const rgba = await rasterPsdFixturePixelsV1();
  for (const [kind, version, method, dataAt] of [
    ["zip", 1, 2, 40],
    ["prediction", 2, 3, 44],
  ] as const) {
    const file = rasterPsdZipFixtureV1(kind);
    expect(file.subarray(0, 4).toString()).toBe("8BPS");
    expect([file.readUInt16BE(4), file.readUInt16BE(12), file.readUInt16BE(dataAt - 2)]).toEqual([version, 3, method]);
    const width = file.readUInt32BE(18), height = file.readUInt32BE(14);
    expect([width, height]).toEqual([6, 4]);
    const decoded = inflateSync(file.subarray(dataAt));
    expect(decoded.length).toBe(width * height * 3);
    const expected = Buffer.alloc(decoded.length);
    for (let channel = 0; channel < 3; channel++) {
      for (let y = 0; y < height; y++) {
        const row = (channel * height + y) * width;
        for (let x = 0; x < width; x++) {
          if (method === 3 && x > 0) decoded[row + x] = (decoded[row + x]! + decoded[row + x - 1]!) & 255;
          expected[row + x] = rgba[((254 + y) * 512 + 253 + x) * 4 + channel]!;
        }
      }
    }
    expect(decoded).toEqual(expected);
  }
});

test("the flattened PSD and PSB inputs contain their merged pixels without layered records", async () => {
  for (const [format, compression] of [["psd", 0], ["psb", 1]] as const) {
    const file = await rasterPsdFlatFixtureV1(format);
    const section = format === "psd" ? 4 : 8;
    let offset = 26;
    for (let i = 0; i < 2; i++) offset += 4 + file.readUInt32BE(offset);
    expect(file.subarray(offset, offset + section)).toEqual(Buffer.alloc(section));
    expect(file.readUInt16BE(offset + section)).toEqual(compression);
    expect(file.length).toBeGreaterThan(offset + section + 2);
  }
});
