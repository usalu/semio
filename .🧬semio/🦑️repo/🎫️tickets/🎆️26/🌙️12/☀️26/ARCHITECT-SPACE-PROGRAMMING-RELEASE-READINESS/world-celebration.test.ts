import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "./world-celebration.json";
import { createWorldInstanceCelebrations } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🎊️instance-celebration/🟦️.ts";

test("per-world drop celebrates only new instances and retires", () => {
  globalThis.window = globalThis as unknown as Window & typeof globalThis;
  const first = createWorldInstanceCelebrations(), other = createWorldInstanceCelebrations();
  first.begin(fixture.baseline); first.observe(fixture.unchanged);
  expect([...first.snapshot()]).toEqual([]);
  first.observe(fixture.added);
  const db = new Database(":memory:");
  const oracle = db.query("select value from json_each(?) except select value from json_each(?)").all(JSON.stringify(fixture.added.map(x => x.id)), JSON.stringify(fixture.baseline.map(x => x.id))).map((row: any) => row.value);
  expect(oracle).toEqual(fixture.expected);
  expect([...first.snapshot()]).toEqual(oracle);
  db.close();
  expect([...other.snapshot()]).toEqual([]);
  first.retire(); expect([...first.snapshot()]).toEqual([]);
});

test("pointer and scene use the same local celebration owner", () => {
  const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/";
  const pointer = readFileSync(root + "👆️pointer-and-drop/🔸️handle-pointer-up/🟦️.ts", "utf8");
  const scene = readFileSync(root + "🟦️.tsx", "utf8");
  expect(pointer).toContain("useWorldDropCelebrations(node.controllerId, node.surfaceId)");
  expect(pointer).toContain("celebrations.begin(instancesRef.current)");
  expect(pointer).toContain("celebrations.observe(instances)");
  expect(scene).toContain("WorldInstanceCelebrationsContext.Provider value={core.celebrations}");
});
