import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { strict as assert } from "node:assert";
import Parser from "web-tree-sitter";
import { parsePatch, applyPatch } from "diff";
const files = ["door-compound-cold-draft.patch", "door-native-validation-draft.patch", "door-native-inverse-draft.patch", "door-native-preparation-draft.patch", "door-geometry-retained.patch"];
const sources = new Map<string,string>();
for (const file of files) {
  const patch = readFileSync(new URL(file,import.meta.url),"utf8");
  for (const change of parsePatch(patch)) {
    const path = change.oldFileName!.replace(/^a\//, "");
    const original = sources.get(path) ?? readFileSync(path,"utf8");
    const result = applyPatch(original,change);
    assert.notEqual(result,false,`${file}: ${path}`);
    sources.set(path,result as string);
  }
}
await Parser.init();
const parser = new Parser();
const grammar = fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"));
parser.setLanguage(await Parser.Language.load(grammar));
for (const [path, source] of sources) {
  if (!path.endsWith(".rs")) continue;
  const tree = parser.parse(source);
  if (tree.rootNode.hasError()) {
    const errors: string[] = [];
    function walk(node: any) { if (node.type === "ERROR" || node.isMissing()) errors.push(`${node.startPosition.row+1}:${node.startPosition.column+1} ${node.type} ${node.text.slice(0,100)}`); for(const child of node.namedChildren) if(child.hasError() || child.isMissing()) walk(child); }
    walk(tree.rootNode); throw new Error(`${path}: ${errors.join("; ")}`);
  }
}
console.log(`Parsed ${[...sources.keys()].filter(x=>x.endsWith(".rs")).length} proposed Rust files with tree-sitter-rust`);
