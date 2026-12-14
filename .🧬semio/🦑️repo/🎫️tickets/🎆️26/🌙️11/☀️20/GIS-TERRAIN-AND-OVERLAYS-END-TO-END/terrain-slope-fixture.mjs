import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { terrainElevationFixture } from "./terrain-browser-fixtures.mjs";

const source = new URL("../../../../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-elevation/🧪️tests/🧫️fixtures/🔼️slope.asc", import.meta.url);

export async function terrainSlopeBrowserRaster() {
  const { side } = await terrainElevationFixture("🔣️.json");
  const lines = (await readFile(source, "utf8")).trim().split(/\r?\n/), header = Object.fromEntries(lines.slice(0, 6).map(line => line.trim().split(/\s+/)));
  const width = Number(header.NCOLS), height = Number(header.NROWS), pitch = Number(header.CELLSIZE);
  assert.equal(width, 3); assert.equal(height, 3); assert(Number.isInteger((side - 1) / (width - 1)));
  const rows = lines.slice(6).map(line => line.trim().split(/\s+/).map(Number));
  assert.equal(rows.length, height); assert(rows.every(row => row.length === width && row.every(Number.isFinite)));
  const factor = (side - 1) / (width - 1), result = [];
  for (let y = 0; y < side; y++) {
    const yy = y / factor, y0 = Math.floor(yy), y1 = Math.min(y0 + 1, height - 1), fy = yy - y0, row = [];
    for (let x = 0; x < side; x++) {
      const xx = x / factor, x0 = Math.floor(xx), x1 = Math.min(x0 + 1, width - 1), fx = xx - x0;
      row.push((rows[y0][x0] * (1 - fx) + rows[y0][x1] * fx) * (1 - fy) + (rows[y1][x0] * (1 - fx) + rows[y1][x1] * fx) * fy);
    }
    result.push(row.join(" "));
  }
  const output = [`NCOLS ${side}`, `NROWS ${side}`, `XLLCENTER ${Number(header.XLLCORNER) + pitch / 2}`, `YLLCENTER ${Number(header.YLLCORNER) + pitch / 2}`, `CELLSIZE ${pitch / factor}`, `NODATA_VALUE ${header.NODATA_VALUE}`, ...result, ""].join("\n");
  return { name: "slope-33.asc", mimeType: "text/plain", buffer: Buffer.from(output) };
}
