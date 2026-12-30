import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";

const note = "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any";
const shared = "🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference";
const read = (file) => JSON.parse(readFileSync(file, "utf8"));
const { parseNoteTextChild } = await import(resolve(note, "🧬️schema/🟦️.ts"));

test("Note accepts only its declared text child dialect", () => {
  const ajv = new Ajv({ strict: false });
  for (const path of ["🔣️.json", "🪆️child/🧬️schema/🔣️.json", "🔗️link/🧬️schema/🔣️.json", "📦️blob/🧬️schema/🔣️.json"]) {
    ajv.addSchema(read(`${shared}/${path}`));
  }
  const schema = read(`${note}/🧬️schema/🔣️.json`);
  ajv.addSchema(schema);
  const validate = ajv.compile({ $ref: `${schema.$id}#/$defs/NoteTextChild` });
  const cases = read(`${note}/🧪️tests/🧫️fixtures/📦️paged-hydration.json`).cases.filter((row) => row.artifactKind);
  expect(cases).toHaveLength(4);
  for (const { artifactKind, standard, subset, valid, id } of cases) {
    const child = { handle: { childId: "note-text-fixture", target: { artifactId: "text", dialect: { artifactKind, standard, subset } } }, paragraphs: [] };
    expect(validate(child), id).toBe(valid);
    if (valid) expect(parseNoteTextChild(child), id).toEqual(child);
    else expect(() => parseNoteTextChild(child), id).toThrow("artifact dialect mismatch");
  }
});
