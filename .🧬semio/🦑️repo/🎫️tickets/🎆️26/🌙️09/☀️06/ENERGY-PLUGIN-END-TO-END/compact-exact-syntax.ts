import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import assert from "node:assert/strict";
import Parser from "web-tree-sitter";
import {applyPatch, parsePatch} from "diff";
const patches=parsePatch(readFileSync(import.meta.dir+"/compact-exact-detached.patch","utf8"));
await Parser.init(); const parser=new Parser(); parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
let count=0;
for(const patch of patches){
 if(!patch.newFileName?.endsWith(".rs"))continue;
 const path=patch.newFileName.slice(2),result=applyPatch(readFileSync(path,"utf8"),patch);
 assert.notEqual(result,false,path);
 assert.equal(parser.parse(result as string).rootNode.hasError(),false,path);
 count++;
}
assert.equal(count,2);console.log("PASS both detached Rust patches apply in memory and parse");
