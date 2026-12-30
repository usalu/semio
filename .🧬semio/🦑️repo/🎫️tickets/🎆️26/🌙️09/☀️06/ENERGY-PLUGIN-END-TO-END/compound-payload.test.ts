import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./compound-payload.fixture.json" with { type: "json" };
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧬️schema/🔣️.json" with { type: "json" };

test("the compound payload keeps all rings and rejects malformed geometry", () => {
  const validate = new Ajv().compile(schema);
  expect(validate(fixture)).toBe(true);
  expect(validate({ ...fixture, newVerticesM: fixture.newVerticesM.slice(0, 2) })).toBe(false);
  expect(validate({ ...fixture, apertures: [{ id: 11, newVerticesM: [[0, 0, 0]] }] })).toBe(false);
  expect(validate({ ...fixture, apertures: [{ id: 11, newVerticesM: [] }] })).toBe(true);
  expect(validate({ ...fixture, apertures: [{ id: 11, newVerticesM: [], host: 10 }] })).toBe(false);
  expect(validate({ ...fixture, apertures: [{ id: 11, newVerticesM: [[0, 3, 0], [1, 3, 0], [1, 3, 1]] }] })).toBe(true);
});
