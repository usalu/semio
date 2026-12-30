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

test("publication schedules preview, export and recovery gates without diagnostic flags", () => {
  const cases = rasterReleaseScenarioNamesV1(true);
  const database = new Database(":memory:");
  try {
    const count = database.query("select count(*) as count from json_each(?1) where value = ?2");
    expect(fixture.releaseRequired.map(name => count.get(JSON.stringify(cases), name))).toEqual(fixture.releaseRequired.map(() => ({ count: 1 })));
  } finally { database.close(); }
});

for (const { flag, scenario } of fixture.releaseSelectable) test(scenario + " is required for publication and selectable in isolation", () => {
  const prior = process.env[flag];
  const oracle = new Database(":memory:");
  try {
    const count = oracle.query("select count(*) as count from json_each(?1) where value = ?2");
    delete process.env[flag];
    expect(count.get(JSON.stringify(rasterReleaseScenarioNamesV1(true)), scenario)).toEqual({ count: 1 });
    expect(count.get(JSON.stringify(rasterReleaseScenarioNamesV1()), scenario)).toEqual({ count: 0 });
    process.env[flag] = "1";
    expect(count.get(JSON.stringify(rasterReleaseScenarioNamesV1(true)), scenario)).toEqual({ count: 1 });
    expect(count.get(JSON.stringify(rasterReleaseScenarioNamesV1()), scenario)).toEqual({ count: 1 });
  } finally {
    if (prior === undefined) delete process.env[flag];
    else process.env[flag] = prior;
    oracle.close();
  }
});

for (const { flag, scenario } of fixture.diagnostics) test(scenario + " can be selected explicitly", () => {
  const prior = process.env[flag];
  const oracle = new Database(":memory:");
  try {
    const count = oracle.query("select count(*) as count from json_each(?1) where value = ?2");
    delete process.env[flag];
    expect(count.get(JSON.stringify(rasterReleaseScenarioNamesV1(true)), scenario)).toEqual({ count: 0 });
    process.env[flag] = "1";
    expect(count.get(JSON.stringify(rasterReleaseScenarioNamesV1()), scenario)).toEqual({ count: 1 });
  } finally {
    if (prior === undefined) delete process.env[flag];
    else process.env[flag] = prior;
    oracle.close();
  }
});
