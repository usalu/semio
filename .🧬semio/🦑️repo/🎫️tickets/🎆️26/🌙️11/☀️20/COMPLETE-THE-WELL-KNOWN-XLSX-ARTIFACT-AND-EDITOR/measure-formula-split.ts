import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.cwd();
const { measureRustCrate, crateTreeWasmCfg } = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/📦️crate-tree/🗺️plan/📏️measure/🟦️.ts")).href);
const editor = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor");
const source = join(editor, "🧮️reference-work");
const dest = join(editor, "🧮️workbook-formulas");
const names = ["sheet-target", "sheet-groups", "workbook-continuation", "group-inventory", "workbook-inventory", "sheet-cells", "formula-cell", "shared-master", "shared-reference", "shared-preview"];
const overlay = new Map<string, string>();
let original = readFileSync(join(source, "🦀️.rs"), "utf8");
const marker = "use semio_s_artifact_stdio_xlsx_base_workbook_source::workbook_source;";
original = original.replace(marker, `pub use semio_s_artifact_stdio_xlsx_base_workbook_formulas::{${names.map(n=>n.replaceAll("-", "_")).join(", ")}};`);
for (const name of names) {
  original = original.replace(`#[path = "${name}.rs"]\npub mod ${name.replaceAll("-", "_")};`, "");
  overlay.set(join(dest, `${name}.rs`), readFileSync(join(source, `${name}.rs`), "utf8"));
}
const newRoot = `//! 📚 Original-source workbook formula and array-group inventory.\n\nuse semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};\nuse semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalTurnFailure, StepContext};\nuse semio_s_artifact_stdio_xlsx_base_workbook_source::workbook_source;\nuse std::mem::size_of;\n\n${names.map(n=>`#[path = "${n}.rs"]\npub mod ${n.replaceAll("-", "_")};\n`).join("\n")}`;
overlay.set(join(source, "🦀️.rs"), original);
overlay.set(join(dest, "🦀️.rs"), newRoot);
for (const [label, entry] of [["reference-work", join(source, "🦀️.rs")], ["workbook-formulas", join(dest, "🦀️.rs")]] as const) {
  const measure = await measureRustCrate(root, entry, false, overlay, undefined, crateTreeWasmCfg());
  console.log(label, JSON.stringify({files: measure.files, bytes: measure.bytes, lines: measure.lines, embedded: measure.embedded}));
}
for (const path of [join(dest, "📦️packages/🦀️rust/Cargo.toml"), join(dest, "🦀️.rs"), ...names.map(n=>join(dest, `${n}.rs`))]) {
  console.log("path", [...path].length, Buffer.byteLength(path), path);
}
