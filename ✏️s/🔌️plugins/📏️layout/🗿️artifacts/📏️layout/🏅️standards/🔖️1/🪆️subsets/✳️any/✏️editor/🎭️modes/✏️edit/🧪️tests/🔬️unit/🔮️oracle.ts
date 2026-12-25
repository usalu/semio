/** 🔮️ Independent oracle for the shared tools fixture: app tools never double as Blueprint utilities. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/tools.json";

test("tools are app scoped, keyed and absent from the Blueprint utilities", () => {
  expect(fixture.tools.map((row) => [row.id, row.keys, row.scope])).toEqual([["select", "v", "app"], ["transform", "t", "app"], ["drawRectangle", "r", "app"], ["drawText", "shift+t", "app"], ["drawImage", "i", "app"]]);
  expect(fixture.blueprintUtilityExcludes).toEqual(fixture.tools.map((row) => row.id));
});
