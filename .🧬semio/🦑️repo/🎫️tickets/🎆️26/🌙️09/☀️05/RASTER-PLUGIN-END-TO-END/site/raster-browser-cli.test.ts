/** 🧭 Checks the release and alternate browser smoke command-line modes. */
import { expect, test } from "bun:test";
import cases from "./raster-browser-cli.json" with { type: "json" };
import { parseRasterBrowserArgs } from "./raster-browser-cli.ts";

test("🧭 parses only supported browser modes", () => {
  for (const row of cases) {
    if (row.error) expect(() => parseRasterBrowserArgs(row.args)).toThrow();
    else expect(parseRasterBrowserArgs(row.args)).toEqual({ folder: row.folder, mode: row.mode });
  }
});
