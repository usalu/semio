import { expect, test } from "bun:test";
import { ADDS, HOUSE, calibrate, countDifferences, expectedCounts, ifcExpectations, ledger, parseScenarioOptions, shownNumber } from "./bim-model-from-scratch-plan.ts";

test("options come from the flags or the runner environment and unknown flags are refused", () => {
  expect(parseScenarioOptions([], { BIM_SMOKE_URL: "http://127.0.0.1:6307/", BIM_SMOKE_OUTPUT_DIR: "/tmp/out" })).toEqual({ url: "http://127.0.0.1:6307", out: "/tmp/out", steps: null });
  expect(parseScenarioOptions(["--url", "http://localhost:1", "--out", "/tmp/o", "--steps", "grid,roof"], {}).steps).toEqual(["grid", "roof"]);
  expect(() => parseScenarioOptions(["--nope", "1"], {})).toThrow();
  expect(() => parseScenarioOptions([], {})).toThrow();
});

test("counts add up and differ by name", () => {
  const after = expectedCounts({ wall: 4 }, ADDS["inner-walls"]!);
  expect(after).toEqual({ wall: 6 });
  expect(countDifferences(after, { wall: 6 })).toEqual([]);
  expect(countDifferences(after, { wall: 5, slab: 1 })).toEqual(["slab: expected 0, found 1", "wall: expected 6, found 5"]);
});

test("shown quantities are read in both notations", () => {
  expect(shownNumber("10.00 m")).toBe(10);
  expect(shownNumber("59,5 m²")).toBe(59.5);
  expect(shownNumber("none")).toBeNull();
});

test("the drawn outline gives a transform that maps its corners back and refuses another shape", () => {
  const scale = 50;
  const toPage = calibrate({ left: 100, top: 200, width: (HOUSE.width + HOUSE.wallThickness) * scale, height: (HOUSE.depth + HOUSE.wallThickness) * scale });
  const half = (HOUSE.wallThickness / 2) * scale;
  expect(toPage(0, 0)).toEqual([100 + half, 200 + (HOUSE.depth + HOUSE.wallThickness) * scale - half]);
  expect(toPage(HOUSE.width, HOUSE.depth)[1]).toBeCloseTo(200 + half);
  expect(() => calibrate({ left: 0, top: 0, width: 100, height: 400 })).toThrow();
});

test("the ledger totals the effort and names failed and heaviest steps", () => {
  const row = { ms: 10, passed: true, screenshot: null, wheel: 0, findings: [] as string[] };
  const summary = ledger([{ ...row, step: "a", clicks: 1, keys: 2 }, { ...row, step: "b", clicks: 5, keys: 9, passed: false, findings: ["no control"] }]);
  expect(summary.total).toEqual({ clicks: 6, keys: 11, wheel: 0, ms: 20 });
  expect(summary.failed).toEqual(["b"]);
  expect(summary.heaviest[0]!.step).toBe("b");
  expect(summary.findings).toEqual(["b: no control"]);
});

test("the IFC expectation follows the model and the drawn openings", () => {
  expect(ifcExpectations({ building: 1, storey: 2, wall: 12, slab: 1, grid: 5 })).toMatchObject({ IfcBuildingStorey: 2, IfcWall: 12, IfcDoor: 2, IfcWindow: 4, IfcRoof: 0, IfcGrid: 1 });
});

test("the first tool brings the containers once and the storey button brings them without a wall type", () => {
  expect(ADDS["first-tool"]).toEqual({ site: 1, building: 1, storey: 1, view: 1, material: 1, "wall-type": 1, wall: 1 });
  expect(expectedCounts({}, ADDS.storeys!)).toMatchObject({ site: 1, building: 1, storey: HOUSE.storeys });
  expect(expectedCounts(ADDS.storeys!, ADDS["outer-walls"]!)).toMatchObject({ "wall-type": 1, wall: 4 });
});
