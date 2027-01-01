import Parser from "web-tree-sitter";
import {fileURLToPath} from "node:url";
import {ANY} from "./acceptance/model.ts";
import {join} from "node:path";
const root=join(ANY,"🧬️schema/🧬️mutations");
const paths=["🪟️fenestration/♻️restore/📐️pair/🦀️.rs","🪟️fenestration/♻️restore/🦀️.rs","✨️derive/✂️delete/🪟️fenestration/🦀️.rs","✨️derive/🌱️create/🧭️rules/🦀️.rs","✨️derive/✂️delete/🦀️.rs","🧳️native-lifecycle/🌱️construction/🧱️create/✅️validation/🧭️rules/🦀️.rs","🧳️native-lifecycle/✂️deletion/🛂️guard/🪟️host/🦀️.rs","🧳️native-lifecycle/✂️deletion/🛂️guard/🦀️.rs","🧳️native-lifecycle/✂️deletion/🦀️.rs","🪟️fenestration/🪟️create/🔺️diff/🦀️.rs","🪟️fenestration/🚪️delete/🔺️diff/🦀️.rs","🪟️fenestration/🪟️create/🧪️native/🦀️.rs","🪟️fenestration/🚪️delete/🧪️native/🦀️.rs"];
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const path of paths){const tree=parser.parse(await Bun.file(join(root,path)).text());if(tree.rootNode.hasError())throw Error(path+" has a Rust grammar error");}console.log(`Parsed ${paths.length} Rust files`);
