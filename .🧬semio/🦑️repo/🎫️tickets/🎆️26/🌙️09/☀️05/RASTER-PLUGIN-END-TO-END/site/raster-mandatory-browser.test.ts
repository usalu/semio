import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./raster-mandatory-browser.json" with { type: "json" };
import { rasterReleaseScenarioNamesV1 } from "./raster-release-browser.ts";

test("the default packed release always schedules required editor scenarios exactly once", () => {
  const cases = rasterReleaseScenarioNamesV1();
  expect(cases.filter(name => fixture.required.includes(name))).toEqual(expect.arrayContaining(fixture.required));
  const database = new Database(":memory:");
  try {
    const count = database.query("select count(*) as count from json_each(?1) where value = ?2");
    expect(fixture.required.map(name => count.get(JSON.stringify(cases), name))).toEqual(fixture.required.map(() => ({ count: 1 })));
  } finally { database.close(); }
});
