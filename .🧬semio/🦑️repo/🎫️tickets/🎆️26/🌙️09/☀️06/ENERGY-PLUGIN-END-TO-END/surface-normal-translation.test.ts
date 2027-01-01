import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Triangle, Vector3 } from "three";
import schema from "./surface-normal-translation.schema.json";
import fixture from "./surface-normal-translation.fixture.json";

test("local and translated oblique surfaces keep the same winding and normal", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const origin of [new Vector3(), new Vector3().fromArray(fixture.origin)]) {
    const u = new Vector3().fromArray(fixture.u).add(origin);
    const v = new Vector3().fromArray(fixture.v).add(origin);
    const expected = new Vector3().fromArray(fixture.normal);
    expect(new Triangle(origin, u, v).getNormal(new Vector3()).distanceTo(expected)).toBeLessThan(1e-14);
    expect(new Triangle(origin, v, u).getNormal(new Vector3()).distanceTo(expected.negate())).toBeLessThan(1e-14);
  }
});
