import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const base = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const fixture = JSON.parse(readFileSync(base + "🧪️tests/🔬️unit/page-drawing-identity.json", "utf8"));
const validate = new Ajv().compile({ type: "object", required: ["seed", "identity"], properties: { identity: { const: "drawing-" + fixture.seed } } });
assert.ok(validate(fixture), "identity fixture agrees with Ajv");
for (const [file, terms] of [
  ["🦀️.rs", ["createPageDrawing", "create_page_drawing::CreatePageDrawing"]],
  ["🔀️args-bridge/🦀️.rs", ["createPageDrawing", "LayoutCommand::CreatePageDrawing"]],
  ["🧱️create-layout-app/🦀️.rs", ["createPageDrawing", "InteractiveJobClassification::Migrated"]],
  ["📌️panels/🔍️inspection/🦀️.rs", ["createPageDrawing", "create_page_drawing"]],
  ["🎮️commands/🌱️page-genesis/🦀️.rs", ["PageDrawingInputsBirth", "PageDrawingCreation", "MinimalDrawingBirth", "prefix.owner.as_bytes(), b\"\"", "prefix.slot.as_bytes(), b\"pages\"", "b\"s.draw.drawing\""]],
  ["🧵️retained-command-factories/🦀️.rs", ["LayoutCreatePageDrawingWork", "LayoutCreatePageDrawingFactory", "ArtifactToolPublicationLane::Child"]],
  ["🕹️layout-play-app/🦀️.rs", ["registry.register(LayoutCreatePageDrawingFactory", "LayoutCreatePageDrawingWork::new()"]],
]) {
  const source = readFileSync(base + file, "utf8");
  for (const term of terms) assert.ok(source.includes(term), file + " missing " + term);
}
console.log("page Drawing create source edges present; Ajv identity fixture accepted");
