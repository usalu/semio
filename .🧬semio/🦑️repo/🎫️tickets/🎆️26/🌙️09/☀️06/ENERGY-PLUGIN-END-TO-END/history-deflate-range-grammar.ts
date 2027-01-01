import Parser from "web-tree-sitter";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
await Parser.init(); const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🗜️deflate/";
for (const name of ["🦀️.rs","🔗️source/🦀️.rs","🔀️semantic-source/🦀️.rs","🪪️semantic-id/🦀️.rs","🪪️identity/🦀️.rs","✏️edit-prefix/🦀️.rs","⏱️timestamp/🦀️.rs","🔗️source/🧪️tests/🦀️.rs","🧪️tests/🦀️.rs"]) {
 const node=parser.parse(await readFile(root+name,"utf8")).rootNode;
 if (node.hasError()) throw new Error(name+" "+node.toString());
}
console.log("four Rust sources passed independent grammar");
