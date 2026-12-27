/** 🧪️ Checks the authored overlap crate and its vocabulary dependency. */
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary";
const manifest = fs.readFileSync(path.join(root, "📏️overlap/📦️packages/🦀️rust/Cargo.toml"), "utf8");
const vocabulary = fs.readFileSync(path.join(root, "📦️packages/🦀️rust/Cargo.toml"), "utf8");
const source = fs.readFileSync(path.join(root, "📏️overlap/🦀️.rs"), "utf8");
const growth = fs.readFileSync(path.join(root, "📏️overlap/growth.rs"), "utf8");
assert.match(manifest, /name = "semio-s-artifact-stdio-xlsx-base-rectangle-overlap"/);
assert.match(vocabulary, /semio-s-artifact-stdio-xlsx-base-rectangle-overlap\s*=/);
assert.match(source, /pub struct ArrayOverlapSweep/);
assert.match(growth, /pub struct OverlapGrowth/);
for (const dependency of ["semio-framework-value", "semio-s-artifact-stdio-xlsx-base-scratch-growth"]) assert.ok(manifest.includes(dependency));
console.log("XLSX overlap package structure verified");
