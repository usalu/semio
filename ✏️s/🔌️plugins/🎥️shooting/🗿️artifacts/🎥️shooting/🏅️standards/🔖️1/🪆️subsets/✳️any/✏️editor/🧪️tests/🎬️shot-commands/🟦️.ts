/** 🎬️ Third-party checks of the neutral shot command cases: fast-json-patch for the shot list, mathjs for sheet lengths, lodash for style presets. */
import { describe, expect, test } from "bun:test";
import { applyPatch, type Operation } from "fast-json-patch";
import merge from "lodash/merge";
import { unit } from "mathjs";
import cases from "../🧫️fixtures/🧫️shot-commands/🔣️.json";

describe("shot command cases", () => {
  for (const group of ["delete", "move", "duplicate"] as const) {
    for (const row of cases[group]) {
      test(`${group}: ${row.name}`, () => {
        expect(applyPatch([...cases.shots], row.patch as Operation[], true, false).newDocument).toEqual(row.order);
      });
    }
  }
  test("the active shot stays one of the list", () => {
    for (const row of cases.delete) expect(row.expectActive === "" ? row.order.length === 0 : row.order.includes(row.expectActive)).toBe(true);
  });
  for (const row of cases.sheet.cases) {
    test(`sheet: ${row.name}`, () => {
      const dpi = 96, start = cases.sheet.start;
      const pixels = (millimetres: number, resolution: number) => Math.round(unit(millimetres, "mm").toNumber("inch") * resolution);
      const millimetres = (count: number) => unit(count / dpi, "inch").toNumber("mm");
      const value = Number(row.value);
      const expected = {
        widthMm: [pixels(value, dpi), start.height],
        heightMm: [start.width, pixels(value, dpi)],
        resolution: [pixels(millimetres(start.width), value), pixels(millimetres(start.height), value)],
        scale: [start.width, start.height],
      }[row.field as "widthMm" | "heightMm" | "resolution" | "scale"];
      expect([row.width, row.height]).toEqual(expected);
    });
  }
  test("presets keep the default controls they do not set", () => {
    const defaults = { fill: true, fillStyle: "shaded", fillOpacity: 1, visibleLines: true, hiddenLines: false };
    for (const row of cases.styles) expect(merge({}, defaults, row.sets).fillStyle).toBe(row.fillStyle);
  });
});
