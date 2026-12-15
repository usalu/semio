import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020.js";
import law from "./🧫️fixtures/📈️hydration-progress/🔣️.json";
import schema from "./🧫️fixtures/📈️hydration-progress/🔣️.schema.json";

test("hydration progress counts open-ended phase steps and keeps total above completed while they run, by an independent oracle", () => {
  expect(new Ajv({ strict: true }).validate(schema, law)).toBe(true);
  for (const row of law.cases) {
    const completed = Math.max(row.highWater, row.fold + row.record + row.steps);
    const total = Math.max(completed, row.fold + row.history, completed + (row.openEnded ? 1 : 0));
    expect([row.name, completed, total]).toEqual([row.name, row.completed, row.total]);
  }
  for (const row of law.batch) expect([row.name, row.ran && !row.stopped && row.itemsLeft >= law.maximumItems && row.fuelLeft > 0]).toEqual([row.name, row.continues]);
  for (const row of law.ran) expect([row.name, row.itemsAfter > row.itemsBefore || row.fuelAfter < row.fuelBefore]).toEqual([row.name, row.ran]);
});
