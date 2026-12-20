import { expect, test } from "bun:test";
import plan from "../🔣️.json";
import { puzzle5dWorldSelectionIsClearV1, readPuzzle5dWorldSelectionV1 } from "../🎯️selection.ts";
import { timeTravelScenarioV1 as scenario } from "../🟦️.ts";

test("5d lifecycle names its own surfaces and executable browser step", () => {
  expect(plan.schema).toBe("s.puzzle5d.lifecycle.v1");
  expect([plan.boardWindow, plan.worldWindow]).toEqual(["puzzle5d-2d", "puzzle5d-3d"]);
  expect(scenario.variant).toBe("puzzle5d");
  expect(scenario.bootWindowPrefix).toBe("puzzle5d-");
  expect(scenario.order).toEqual([1]);
  expect(typeof scenario.steps[1]).toBe("function");
});


test("5d world clearing requires a complete painted selection", () => {
  for (const value of [null, "", "{", "{}", "null", '{"selectedIds":[]}', '{"selectedIds":[1],"activeObjectId":null}', '{"selectedIds":[],"activeObjectId":3}']) {
    expect(puzzle5dWorldSelectionIsClearV1(readPuzzle5dWorldSelectionV1(value))).toBe(false);
  }
  expect(puzzle5dWorldSelectionIsClearV1(readPuzzle5dWorldSelectionV1('{"selectedIds":[],"activeObjectId":null}'))).toBe(true);
  expect(puzzle5dWorldSelectionIsClearV1(readPuzzle5dWorldSelectionV1('{"selectedIds":["part"],"activeObjectId":null}'))).toBe(false);
  for (const id of ["part", ""]) expect(puzzle5dWorldSelectionIsClearV1(readPuzzle5dWorldSelectionV1(JSON.stringify({ selectedIds: [], activeObjectId: id })))).toBe(false);
});
