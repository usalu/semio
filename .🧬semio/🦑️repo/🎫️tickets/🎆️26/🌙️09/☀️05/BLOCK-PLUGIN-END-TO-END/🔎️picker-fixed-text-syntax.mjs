import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import Parser from "web-tree-sitter";
const require=createRequire(import.meta.url); await Parser.init(); const parser=new Parser(); parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
for(const name of ["🩹️picker-fixed-text-builder.patch","🩹️picker-fixed-text-tests.patch","🩹️picker-fixed-text-consumer.patch"]){const patch=readFileSync(new URL(name,import.meta.url),"utf8"); const first=patch.split("--- a/")[0].split("--- /dev/null").slice(1); for(const chunk of first){const lines=chunk.split("\n");const header=lines.find(x=>x.startsWith("+++ "));if(!header?.endsWith(".rs"))continue;const source=lines.filter(x=>x.startsWith("+")&&!x.startsWith("+++")).map(x=>x.slice(1)).join("\n");const tree=parser.parse(source);if(tree.rootNode.hasError())throw new Error(header);console.log(header+" parsed");tree.delete();}}
