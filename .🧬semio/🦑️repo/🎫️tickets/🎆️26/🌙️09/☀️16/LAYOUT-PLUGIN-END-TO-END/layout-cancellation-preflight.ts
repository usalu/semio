/** ✅ Rejects a Layout descriptor cancellation mismatch before starting component compilation. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { toolJobProofs, toolJobRustBlock } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🎯️tool-job-coverage/📋️inventory/🟦️.ts";

const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const controller = "s.layout.layout@1/*#editor";
const root = process.argv[2] ?? process.cwd();
const paths = ["🦀️.rs", "🧱️create-layout-app/🦀️.rs", "🧵️retained-command-factories/🦀️.rs", "🎥️media-export-job-and-factories/🦀️.rs"];
const files = new Map(paths.map(name => [editor + "/" + name, readFileSync(join(root, editor, name), "utf8")]));
const commandSource = files.get(editor + "/" + paths[0]);
const declaration = files.get(editor + "/" + paths[1]);
const commandBegin = commandSource.indexOf("pub enum LayoutCommand");
assert.ok(commandBegin >= 0);
const command = toolJobRustBlock(commandSource, commandSource.indexOf("{", commandBegin));
const generated = [...command.body.matchAll(/"([^"]+)"\s+as\s+"[^"]+"\s*=>/g)].map(row => row[1]);
const migrated = new Set([...declaration.matchAll(/\.action_interactive_job\("([^"]+)",\s*InteractiveJobClassification::Migrated\)/g)].map(row => row[1]));
assert.ok(generated.length > 10 && migrated.size > 10, "editor generated and migrated command rosters");
const expected = new Set(generated.filter(id => id !== "typed-command" && migrated.has(id)));
const proofs = toolJobProofs(files).filter(proof => proof.controllerId === controller && proof.ownerFile === editor + "/🦀️.rs");
const observed = new Set(proofs.map(proof => proof.toolId));
const missing = [...expected].filter(id => !observed.has(id));
const unexpected = [...observed].filter(id => !expected.has(id));
assert.equal(proofs.length, observed.size, "unique cancellation proof IDs");
console.log(JSON.stringify({ root, controller, generated: generated.length, migrated: expected.size, proofs: observed.size, missing, unexpected }));
assert.equal(missing.length + unexpected.length, 0, "matching Layout cancellation proofs");
