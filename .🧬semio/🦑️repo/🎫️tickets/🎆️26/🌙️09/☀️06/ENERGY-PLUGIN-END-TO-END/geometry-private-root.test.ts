import {readFileSync} from "node:fs";
import {expect, test} from "bun:test";
import Ajv from "ajv";
import {produce} from "immer";
import data from "./compound-glazed-fixture.json" with {type: "json"};
import schema from "./compound-glazed.schema.json" with {type: "json"};

const path = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native/🧱️row/🌐️geometry/🦀️.rs";

test("private surface and repeated aperture replacements publish one geometry branch", () => {
  expect(new Ajv().validate(schema, data)).toBe(true);
  const original = {geometry: {surface: data.before.surface, apertures: data.before.apertures}, schedules: {name: "unchanged"}};
  const source = structuredClone(original);
  const surfaces = produce(original.geometry.surface, draft => {draft.splice(0, draft.length, ...data.after.surface);});
  let apertures = original.geometry.apertures;
  for (const [rank, replacement] of data.after.apertures.entries()) {
    apertures = produce(apertures, draft => {draft[rank] = replacement;});
    expect(original).toEqual(source);
  }
  const next = produce(original, draft => {draft.geometry.surface = surfaces; draft.geometry.apertures = apertures;});
  expect(next.geometry).toEqual({surface: data.after.surface, apertures: data.after.apertures});
  expect(next.schedules).toBe(original.schedules);
  expect(original).toEqual(source);
  const code = readFileSync(path, "utf8");
  const surfaceExchange = code.indexOf("value.surfaces, next_surfaces.slot()");
  const apertureExchange = code.indexOf("value.fenestrations, next_apertures.slot()");
  const seal = code.indexOf("begin_seal()?", apertureExchange);
  const output = code.indexOf("diff.model.geometry = Some(value)", seal);
  expect(surfaceExchange).toBeGreaterThan(0);
  expect(apertureExchange).toBeGreaterThan(surfaceExchange);
  expect(seal).toBeGreaterThan(apertureExchange);
  expect(output).toBeGreaterThan(seal);
  expect(code).toContain("row.reference_identity() != identity");
  expect(code).toContain("Some(None) if aperture.is_some()");
});
