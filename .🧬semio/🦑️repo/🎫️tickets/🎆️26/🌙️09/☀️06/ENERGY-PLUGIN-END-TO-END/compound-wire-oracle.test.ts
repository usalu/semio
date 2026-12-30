import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const mutationRoot = join(process.cwd(), "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations");
const schema = JSON.parse(readFileSync(join(mutationRoot, "🧱️surface/🪟️compound-vertices/🧬️schema/🔣️.json"), "utf8"));
const aggregate = JSON.parse(readFileSync(join(mutationRoot, "🔣️.json"), "utf8"));
const ring = [[0, 0, 0], [0, 2, 0], [0, 2, 2], [0, 0, 2]];

test("the authored schema accepts an ordered aperture array and rejects malformed rings", () => {
  const branches = aggregate.oneOf.filter((entry: {$ref: string}) => entry.$ref === schema.$id);
  expect(branches).toHaveLength(1);
  const validate = new Ajv().addSchema(schema).compile({oneOf: branches});
  const payload = { mutation: "replaceSurfaceWithApertures", id: 1, newVerticesM: ring, apertures: Array.from({ length: 300 }, (_, id) => ({ id, newVerticesM: ring })) };
  expect(validate(payload)).toBe(true);
  expect(payload.apertures.map(row => row.id)).toEqual(Array.from({ length: 300 }, (_, id) => id));
  expect(validate({ ...payload, apertures: [{ id: 2, newVerticesM: ring.slice(0, 2) }] })).toBe(false);
  expect(validate({ ...payload, apertures: [{ id: 2, newVerticesM: [] }] })).toBe(true);
  const fixtures = join(process.cwd(), "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices");
  for (const name of ["✅️moves", "⛔️missing"]) {
    const mutation = JSON.parse(readFileSync(join(fixtures, name, "🦠️mutation/🔣️.json"), "utf8"));
    expect(validate(mutation)).toBe(true);
  }
});
