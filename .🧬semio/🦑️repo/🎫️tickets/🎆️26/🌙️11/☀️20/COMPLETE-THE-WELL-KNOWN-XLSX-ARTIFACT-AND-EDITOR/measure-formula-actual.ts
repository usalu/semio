import { join } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.cwd();
const { measureRustCrate, crateTreeWasmCfg } = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/📦️crate-tree/🗺️plan/📏️measure/🟦️.ts")).href);
const editor = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor");
for (const name of ["🧮️reference-work", "🧮️workbook-formulas"]) {
  const measure = await measureRustCrate(root, join(editor, name, "🦀️.rs"), false, new Map(), undefined, crateTreeWasmCfg());
  console.log(name, JSON.stringify({files: measure.files, bytes: measure.bytes, lines: measure.lines, embedded: measure.embedded}));
}
