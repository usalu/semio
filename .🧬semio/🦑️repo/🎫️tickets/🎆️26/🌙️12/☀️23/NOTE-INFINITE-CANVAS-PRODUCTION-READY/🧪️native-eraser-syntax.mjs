import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";
await Parser.init();
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const path of ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/✒️ink-canvas-model-state/🧾️ink-document-model-and-edit-helpers/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/✒️scene-ink/🧪️tests/🦀️.rs"]){
 const tree=parser.parse(await readFile(path,"utf8"));
 if(tree.rootNode.hasError())throw Error(`Rust syntax error: ${path}`);
 console.log(`Rust syntax parsed: ${path}`);
}
