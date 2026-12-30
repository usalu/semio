/** 📐 Verifies the active XLSX destination crate consumes the production parser and paid placement projections. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const editor = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor";
const read = (file: string) => readFileSync(editor + "/" + file, "utf8");
const manifest = read("🧮️reference-work/📦️packages/🦀️rust/Cargo.toml");
assert.match(manifest, /semio-s-artifact-stdio-xlsx-base-destination-work =/u);
const parser = read("🔢️numeric/range-expression.rs");
const preview = read("🎮️commands/array-preview.rs");
const destination = read("📐️destination-work/range-destination.rs");
const variants = parser.match(/pub enum RangeExpressionStatus\s*\{([^}]+)\}/u)?.[1];
assert(variants);
for (const [, variant] of destination.matchAll(/RangeExpressionStatus::([A-Za-z]+)\b/gu)) assert.match(variants, new RegExp(`\\b${variant}\\b`, "u"));
assert.match(destination, /let \(height, width\) = expression\.shape\(\);/u);
assert.match(destination, /NumericPreview::detached_placement_demand\(\)/u);
assert.match(destination, /preview\.detached_placement_into\([^\n]*&mut self\.placement/u);
for (const term of ["worksheet_identity", "sheet_data", "row", "child", "coordinates"]) {
  assert.match(preview, new RegExp(`pub fn ${term}\\(&self\\)`, "u"));
  assert.match(destination, new RegExp(`placement\\.${term}\\(\\)`, "u"));
}
console.log("The active destination crate uses the current range and paid placement contracts");
