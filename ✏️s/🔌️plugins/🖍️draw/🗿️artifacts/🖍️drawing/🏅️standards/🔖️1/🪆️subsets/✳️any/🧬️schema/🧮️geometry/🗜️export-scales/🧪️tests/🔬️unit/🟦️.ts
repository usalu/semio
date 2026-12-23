/** 🧪️ Scale sets, file names and pixel sizes against the shared cases; the ordering is cross-checked with lodash. */
import { describe, expect, test } from "bun:test";
import { sortBy, uniq } from "lodash";
import fixture from "../🧫️fixtures/🔣️.json";
import { parseScales, scaledFileName, scaledPixelSize } from "../../🟦️";

describe("export scales", () => {
  test("typed scale sets", () => {
    for (const row of fixture.parse) expect<unknown>(parseScales(row.text)).toEqual(row.scales ? { scales: row.scales } : { refusal: row.refusal });
    expect<unknown>(parseScales("3 1 2 1")).toEqual({ scales: sortBy(uniq([3, 1, 2, 1])) });
  });
  test("file names and pixel sizes", () => {
    for (const row of fixture.names) expect(scaledFileName(row.stem, row.scale, row.extension)).toBe(row.name);
    for (const row of fixture.sizes) expect<unknown>(scaledPixelSize(row.width, row.height, row.scale, row.maximum)).toEqual(row.size);
  });
});
