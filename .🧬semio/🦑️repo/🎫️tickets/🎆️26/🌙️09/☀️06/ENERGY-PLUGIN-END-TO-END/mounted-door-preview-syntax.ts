
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";
const scene = "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🎬️scene/";
const model = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const files = [scene+"🦀️.rs",scene+"👁️read/🦀️.rs",scene+"🚪️doors/🦀️.rs",scene+"🧪️tests/🔬️unit/🦀️.rs",model+"🧬️schema/📸️snapshot/🧳️state/👁️read/🦀️.rs",model+"🧬️schema/📸️snapshot/🧳️state/👁️read/🧪️tests/🦀️.rs",model+"✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/👁️visibility/🦀️.rs",model+"✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/👁️visibility/🧪️tests/🔬️unit/🦀️.rs",model+"✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/🧭️view/🧪️tests/🔬️unit/🦀️.rs",model+"✏️editor/🕹️interaction/🦀️.rs",model+"✏️editor/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs",model+"✏️editor/📌️panels/🗿️artifact/🦀️.rs",model+"✏️editor/📌️panels/🔍️inspection/🦀️.rs",model+"✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs",model+"✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs"];
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for (const path of files) {
 const tree = parser.parse(readFileSync(path,"utf8"));
 if (tree.rootNode.hasError()) throw Error("Rust syntax error: " + path);
}
console.log("Parsed " + files.length + " Rust files");
