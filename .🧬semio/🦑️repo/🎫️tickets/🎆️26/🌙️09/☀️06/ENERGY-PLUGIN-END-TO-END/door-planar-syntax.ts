import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";
await Parser.init();
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const path of ["./door-planar-step.rs","./door-hosted-walk.rs","./door-mixed-rings.rs","./door-mixed-proof.rs"]){
 const tree=parser.parse(readFileSync(new URL(path,import.meta.url),"utf8"));
 if(tree.rootNode.hasError())throw Error(path+": "+tree.rootNode.toString());
}
console.log("Tree-sitter parsed bounded planar and hosted-row modules");
