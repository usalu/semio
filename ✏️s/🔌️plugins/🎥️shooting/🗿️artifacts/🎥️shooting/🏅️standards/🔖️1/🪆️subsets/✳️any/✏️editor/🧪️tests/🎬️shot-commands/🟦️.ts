/** 🎬️ Third-party checks of the neutral shot command cases: fast-json-patch for the shot list, mathjs for sheet lengths, lodash for style presets. */
import { describe, expect, test } from "bun:test";
import { applyPatch, type Operation } from "fast-json-patch";
import merge from "lodash/merge";
import { unit } from "mathjs";
import cases from "../🧫️fixtures/🧫️shot-commands/🔣️.json";
import verbs from "../🧫️fixtures/🧫️offered-verbs/🔣️.json";
import { COMMAND_CATEGORY_LABELS_V1, menuBarV1 } from "../../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🍔️menu-bar/🟦️.ts";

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

describe("sheet sizes", () => {
  const iso = [[841, 1189]];
  for (let size = 1; size <= 4; size++) iso.push([Math.floor(iso[size - 1]![1]! / 2), iso[size - 1]![0]!]);
  const inches = (width: number, height: number) => [width, height].map(side => unit(side, "inch").toNumber("mm"));
  const papers: Record<string, number[]> = { a0: iso[0]!, a1: iso[1]!, a2: iso[2]!, a3: iso[3]!, a4: iso[4]!, letter: inches(8.5, 11), tabloid: inches(11, 17) };
  const pixels = (sheet: string, resolution: number) => {
    const [paper, orientation] = sheet.split("-") as [string, string];
    const sides = papers[paper]!.map(side => Math.round(unit(side, "mm").toNumber("inch") * resolution));
    return orientation === "portrait" ? sides : sides.reverse();
  };
  test("choosing a sheet sets its rounded pixel size", () => {
    for (const row of cases.sheetSizes.choose) expect([row.width, row.height]).toEqual(pixels(row.sheet, row.resolution));
  });
  test("a size within one pixel of a sheet shows it", () => {
    for (const row of cases.sheetSizes.match) {
      const near = Object.keys(papers).flatMap(paper => [`${paper}-portrait`, `${paper}-landscape`]).filter(sheet => pixels(sheet, row.resolution).every((side, axis) => Math.abs(side - [row.width, row.height][axis]!) <= 1));
      expect(near[0] ?? "custom").toBe(row.sheet);
    }
  });
  test("shown numbers carry at most three decimals", () => {
    for (const row of cases.shownNumbers) expect(String(Number(unit(row.value, "m").toNumber("m").toFixed(3)) || 0)).toBe(row.shown);
  });
});

describe("offered verbs", () => {
  const entries = Object.entries(verbs.offered).flatMap(([category, ids]) => ids.map(id => ({ id, category })));
  test("no verb is both offered and unoffered", () => {
    expect(entries.filter(entry => verbs.unoffered.includes(entry.id))).toEqual([]);
  });
  test("exports sit in the File menu and every section of the Actions menu is named", () => {
    const menus = menuBarV1(entries);
    const file = menus.find(menu => menu.id === "file")!.sections.flat();
    expect(entries.filter(entry => entry.id.startsWith("export")).every(entry => file.includes(entry.id))).toBe(true);
    for (const category of ["camera", "shots", "models", "style", "section"]) expect(COMMAND_CATEGORY_LABELS_V1[category]?.de).toBeTruthy();
    expect(menus.find(menu => menu.id === "actions")!.sections).toHaveLength(5);
  });
});
