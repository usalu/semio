import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🧫️fixtures/⌨️grid-selection.json";
import Ajv2020 from "ajv/dist/2020";
import rendererSchema from "../../../../🧬️schema/🔣️.json";
import { gridTargets, gridKeyIndex } from "../⌨️keyboard/🟦️";

test("world grid keyboard sequence matches the shared fixture and SQLite target order", () => {
  const db = new Database(":memory:");
  db.run("CREATE TABLE instance(ordinal INTEGER, target TEXT, label TEXT)");
  fixture.instances.forEach((instance, i) => db.run("INSERT INTO instance VALUES(?,?,?)", [i, instance.interactionId, instance.label]));
  const oracle = db.query("SELECT target AS id, label FROM instance GROUP BY target ORDER BY min(ordinal)").all();
  const targets = gridTargets(fixture.instances, fixture.granularity);
  expect(targets.map(({id, label}) => ({id, label}))).toEqual(oracle);
  let index = 0;
  for (const row of fixture.keyboardSequence) {
    index = gridKeyIndex(index, targets.length, row.key) ?? index;
    expect(index).toBe(row.index);
  }
  expect(gridTargets([{ id: "x", disabled: true }, { id: "y", provisional: true }, { id: "z", interactionGranularityId: "part" }], fixture.granularity)).toEqual([{ id: "z", granularity: "part", label: "z" }]);
  expect(gridKeyIndex(0, 0, "ArrowRight")).toBeNull();
  expect(gridKeyIndex(0, targets.length, "Tab")).toBeNull();
  db.close();
});

test("world grid keyboard labels match the renderer interaction schema", () => {
  const validate = new Ajv2020().compile(rendererSchema.$defs.World3dInstanceInteractionV1);
  expect(fixture.instances.every((instance) => validate(instance))).toBe(true);
  expect(validate(fixture.malformedLabel)).toBe(false);
});
