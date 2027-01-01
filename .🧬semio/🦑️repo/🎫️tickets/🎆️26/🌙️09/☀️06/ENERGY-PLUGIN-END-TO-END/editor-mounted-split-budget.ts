import { readFile } from "node:fs/promises";
import Parser from "web-tree-sitter";
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = process.cwd();
const base = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const cfg = ["test","debug_assertions","target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=abort",...["8","16","32","64","ptr"].map(x => "target_has_atomic=" + x)];
for (const entry of ["🦀️.rs", "🧪️tests/🧵️mounted-dispatch-law/🦀️.rs", "🧪️tests/📜️definition-law/🦀️.rs"]) {
 const rows = await readRustSourceClosureV1([resolve(root,base+entry)], root, cfg, async path => { try { return await readFile(path); } catch { return null; } }, {manifestDirectory:resolve(root,base+"📦️packages/🦀️rust"),generated(){},compilerGenerated(){}}, createRustSourceAnalysisV1(), false);
 console.log(entry, JSON.stringify(rustSourceCountsV1(rows)));
}

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for (const name of ["🧪️tests/🔬️unit/🧵️dispatch-scrub-and-run-laws/🦀️.rs", "🧪️tests/🔬️unit/🧵️dispatch-scrub-and-run-laws/support.rs", "🧪️tests/🧵️mounted-dispatch-law/🦀️.rs", "🧪️tests/📜️definition-law/🦀️.rs", "🧪️tests/✏️direct-editing-laws/🦀️.rs", "🧪️tests/🔬️unit/🌉️host-merge-ownership-and-recolour-laws/🦀️.rs", "🧪️tests/🔬️unit/🧺️multi-edit-laws/🦀️.rs", "🧪️tests/🔬️unit/🔍️inspector-and-verb-laws/🦀️.rs", "🧪️tests/🔬️unit/🦀️.rs"]) {
 const tree = parser.parse(await Bun.file(base+name).text());
 if (tree.rootNode.hasError()) throw new Error("Rust syntax: "+name);
 console.log("syntax ok",name);
}
