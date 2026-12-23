/** 🧪️ The view-aid command vectors against the config JSON Schema, checked by Ajv. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { parseRasterViewAids } from "../../../🎚️config/🧬️schema/🟦️.ts";
import schema from "../../../🎚️config/🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import jsonPatch from "fast-json-patch";

test("every settings value the command writes satisfies the schema", () => {
  const validate = new Ajv({ strict: false }).compile(schema.$defs.RasterViewAids);
  for (const settings of [fixture.before, ...fixture.accepted.map((row) => row.after)]) {
    expect(validate(settings)).toBe(true);
    expect(parseRasterViewAids(settings)).toEqual(settings);
  }
  for (const row of fixture.refused.filter((row) => row.field === "gridSpacing")) {
    expect(validate({ ...fixture.before, gridSpacing: Number(row.value) })).toBe(false);
  }
});

test("each accepted guide edit is the one change RFC 6902 applies to the list", () => {
  for (const row of fixture.guides.accepted) {
    const patch = row.edit === "add" ? { op: "add" as const, path: "/-", value: { axis: row.axis, position: row.value } }
      : row.edit === "move" ? { op: "replace" as const, path: `/${row.index}/position`, value: row.value }
      : { op: "remove" as const, path: `/${row.index}` };
    expect(jsonPatch.applyPatch(structuredClone(fixture.guides.before), [patch]).newDocument).toEqual(row.after);
  }
});
