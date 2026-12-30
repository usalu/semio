
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import Ajv from "ajv";
import { pagedNoteFixture } from "./🐍️note-json-delivery.mjs";
import { scaleNoteSnapshot, scaleArchiveRecipe } from "./🐍️archive-5000.mjs";
import { workspace } from "./🐍️journey-lib.mjs";

const framework = join(workspace, "🧰️framework/🔨️modules");
const reference = join(framework, "🧬️schema/🗿️artifact-reference");
const note = join(workspace, "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json");
const read = (file) => JSON.parse(readFileSync(file, "utf8"));

function noteValidator() {
  const ajv = new Ajv({ strict: false });
  for (const relative of ["🔣️.json", "📦️blob/🧬️schema/🔣️.json", "🪆️child/🧬️schema/🔣️.json", "🔗️link/🧬️schema/🔣️.json"]) {
    ajv.addSchema(read(join(reference, relative)));
  }
  return ajv.compile(read(note));
}

test("the paged browser Note fixture satisfies its canonical wire schema", () => {
  const validate = noteValidator();
  const { buffer, recipe } = pagedNoteFixture();
  const data = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(buffer));
  assert.equal(validate(data), true, JSON.stringify(validate.errors?.slice(0, 3)));
  const ceiling = read(join(framework, "⏱️trace/🧮️memory/🧬️schema/🔣️.json")).properties.hostAnswerCeilingBytes.const;
  assert.ok(buffer.length > ceiling);
  assert.equal(new Set(data.blocks.map(block => block.id)).size, recipe.blockCount);
  assert.equal(new Set(data.blocks.map(block => block.content.handle.childId)).size, recipe.blockCount);
  delete data.blocks[0].content.handle;
  assert.equal(validate(data), false);
  assert.ok(validate.errors.some(error => error.keyword === "required" && error.params.missingProperty === "handle"));
});

test("the archive fallback submits the shared 5,000-block Note recipe", () => {
  const snapshot = scaleNoteSnapshot();
  assert.equal(noteValidator()(snapshot), true);
  assert.equal(snapshot.id, scaleArchiveRecipe.documentId);
  assert.equal(snapshot.title, scaleArchiveRecipe.title);
  assert.equal(new Set(snapshot.blocks.map(block => block.id)).size, scaleArchiveRecipe.count);
  assert.deepEqual(["widget", "math", "text"].map(kind => snapshot.blocks.filter(block => block.kind === kind).length), scaleArchiveRecipe.expectedKindCounts);
  for (const [index, block] of snapshot.blocks.entries()) {
    assert.equal(block.x, index % scaleArchiveRecipe.columns * scaleArchiveRecipe.spacing[0]);
    assert.equal(block.y, Math.floor(index / scaleArchiveRecipe.columns) * scaleArchiveRecipe.spacing[1]);
  }
});
