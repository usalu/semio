import { expect, test } from "bun:test";
import { createDriver } from "./bim-editor-driver.ts";
import { fakePage } from "./bim-fake-page.ts";
import { NEW_ENTRY, runSmallHouse, smallHouseSteps } from "./bim-small-house.ts";
import { SMALL, SMALL_ADDS, smallHouseIfc } from "./bim-small-house-plan.ts";

const driverOf = (shows: Parameters<typeof fakePage>[0] = {}) => { const { page, inputs } = fakePage(shows); return { driver: createDriver(page, "http://127.0.0.1:1", "/nowhere"), inputs }; };

test("the drawn outline closes and every step that adds something exists", () => {
  const end = SMALL.outline.reduce(([x, y], { towards, length }) => [x + towards[0] * length, y + towards[1] * length], [0, 0]);
  expect(end).toEqual([0, 0]);
  const names = smallHouseSteps(driverOf().driver, { out: "/nowhere" }, () => ({})).map(([name]) => name);
  expect(Object.keys(SMALL_ADDS).filter((name) => !names.includes(name))).toEqual([]);
  expect(new Set(names).size).toBe(names.length);
});

test("the file must hold what the model holds, with the drawn lengths", () => {
  expect(smallHouseIfc({ storey: 2, wall: 10, space: 2, stair: 1, roof: 1 })).toEqual({ classes: { IfcBuilding: 1, IfcBuildingStorey: 2, IfcWall: 10, IfcDoor: 2, IfcWindow: 4, IfcSpace: 2, IfcStair: 1, IfcRoof: 1 }, wallLengths: [6, 6, 6, 8, 8], storeys: 2, footprint: 48 });
});

test("a failed step is told with its evidence and the steps after it still run", async () => {
  let pictures = 0;
  const { driver, inputs } = driverOf({ rows: {}, drawing: () => `state ${pictures++}` });
  const kept: string[] = [];
  const { results } = await runSmallHouse(driver, { out: "/nowhere", steps: ["new", "outline", "doors", "windows"] }, [], async (step) => { kept.push(step); }, () => undefined);
  expect(results.map((row) => [row.step, row.passed])).toEqual([["new", true], ["outline", false], ["doors", false], ["windows", false]]);
  expect(kept).toEqual(["02-outline", "03-doors", "04-windows"]);
  expect(inputs.filter((input) => /^type [\d.]+$/u.test(input))).toEqual(SMALL.outline.map((side) => `type ${side.length}`));
  expect(inputs).toContain("key d");
  expect(inputs).toContain("key n");
});

test("File > New is found with a row number and a shortcut in its name, and nothing else is taken for it", () => {
  for (const name of ["New", "Neu", "1 New", "1New Alt+N", "Neu ⌥N", "New⌥N"]) expect(NEW_ENTRY.test(name), name).toBe(true);
  for (const name of ["Newsletter", "Neues Fenster", "Open File…", "1 View with…", "Renew"]) expect(NEW_ENTRY.test(name), name).toBe(false);
});
