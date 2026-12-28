/** 🧪️ The shared large-drawing cases, checked against three.js matrix composition. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Matrix3 } from "three";
import schema from "./🧬️schema/🔣️.json";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🐘️large/🔣️.json";

const matrix = (t: { x: number; y: number; scaleX: number; scaleY: number }) => new Matrix3().set(t.scaleX, 0, t.x, 0, t.scaleY, t.y, 0, 0, 1);

test("large preparation cases are schema valid", () => {
  expect(new Ajv({ strict: false }).validate(schema, fixture)).toBe(true);
});

for (const row of fixture.cases) test(`three.js composes the last layer of ${row.name}`, () => {
  const at = row.layers - 1;
  const local = matrix({ x: at % 1000, y: Math.floor(at / 1000), scaleX: 1, scaleY: 1 });
  const world = (row.groupSize === 0 ? new Matrix3() : matrix(fixture.group)).multiply(local).elements;
  expect([world[0], world[1], world[3], world[4], world[6], world[7]]).toEqual(row.last);
  expect(row.nodes).toBe(row.layers + (row.groupSize === 0 ? 0 : Math.ceil(row.layers / row.groupSize)));
});
