import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {strict as assert} from "node:assert";
import Parser from "web-tree-sitter";
import {parsePatch,applyPatch} from "diff";
const patches=["door-compound-cold-draft.patch","door-native-validation-full-draft.patch","door-native-inverse-draft.patch","door-native-preparation-full-draft.patch","door-geometry-retained.patch","door-proof-plane-export.patch","door-area-primitive.patch","door-mixed-proof-components.patch"];
const sources=new Map<string,string>();
for(const file of patches)for(const part of parsePatch(readFileSync(new URL(file,import.meta.url),"utf8"))){const path=part.newFileName!.replace(/^b\//,"");const previous=part.oldFileName==="/dev/null"?"":sources.get(path)??readFileSync(path,"utf8");const next=applyPatch(previous,part);assert.notEqual(next,false,`${file}: ${path}`);sources.set(path,next as string)}
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const [path,source] of sources){if(!path.endsWith(".rs"))continue;const tree=parser.parse(source);if(tree.rootNode.hasError()){const errors:string[]=[];function visit(n:any){if(n.type==="ERROR"||n.isMissing())errors.push(`${n.startPosition.row+1}:${n.startPosition.column+1} ${n.type} ${n.text.slice(0,100)}`);for(const child of n.namedChildren)if(child.hasError()||child.isMissing())visit(child)}visit(tree.rootNode);throw Error(path+": "+errors.join("; "))}}
console.log(`Parsed ${[...sources.keys()].filter(x=>x.endsWith(".rs")).length} coordinated draft Rust files`);
