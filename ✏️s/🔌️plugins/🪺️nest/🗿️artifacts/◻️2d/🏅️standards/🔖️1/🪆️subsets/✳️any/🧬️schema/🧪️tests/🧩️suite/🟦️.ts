/** 🧪️ Ajv, a third-party JSON Schema implementation, accepts every committed vector and refuses broken ones. */
import Ajv from "ajv";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "bun:test";
import snapshotSchema from "../../📸️snapshot/🔣️.json";
import mutationSchema from "../../🧬️mutations/🔣️.json";
import diffSchema from "../../🔺️diff/🔣️.json";
import { NEST_2D_MUTATION_KINDS } from "../../🧬️mutations/🟦️.ts";

const root = join(import.meta.dirname, "../../../🧪️tests/🧫️fixtures/🧬️mutations");
const read = (...parts: string[]) => JSON.parse(readFileSync(join(...parts, "🔣️.json"), "utf8"));
const validate = (schema: object) => new Ajv({ strict: false, allErrors: true }).compile(schema);
const snapshot = validate(snapshotSchema);
const mutation = validate(mutationSchema);
const diff = validate(diffSchema);
const cases = readdirSync(root).flatMap((kind) => readdirSync(join(root, kind)).map((name) => join(root, kind, name)));

describe("nest2d vectors", () => {
  it("cover every mutation kind", () => {
    for (const kind of NEST_2D_MUTATION_KINDS) expect(cases.some((path) => path.includes(kind))).toBe(true);
  });

  it.each(cases)("validate %s", (path) => {
    for (const side of ["⬅️before", "➡️after"]) expect(snapshot(read(path, "📸️snapshot", side)), JSON.stringify(snapshot.errors)).toBe(true);
    expect(mutation(read(path, "🦠️mutation")), JSON.stringify(mutation.errors)).toBe(true);
    expect(diff(read(path, "🔺️diff")), JSON.stringify(diff.errors)).toBe(true);
  });

  it("refuses documents outside the schema", () => {
    const document = read(cases[0], "📸️snapshot", "⬅️before");
    expect(snapshot({ ...document, extra: 1 })).toBe(false);
    expect(snapshot({ ...document, rules: { ...document.rules, objective: "MinimiseLength" } })).toBe(false);
    expect(snapshot({ ...document, parts: [{ ...document.parts[0], quantity: 0 }] })).toBe(false);
  });
});
