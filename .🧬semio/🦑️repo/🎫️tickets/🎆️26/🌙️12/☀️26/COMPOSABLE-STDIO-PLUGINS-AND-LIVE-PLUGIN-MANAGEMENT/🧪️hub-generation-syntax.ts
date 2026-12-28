import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";

const root = new URL("../../../../../../../", import.meta.url);
const paths: string[] = JSON.parse(await readFile(new URL("hub-refresh-source-files.json", import.meta.url), "utf8"));
await Parser.init();
const parser = new Parser();
const grammar = new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", root);
parser.setLanguage(await Parser.Language.load(fileURLToPath(grammar)));
for (const path of paths) {
  const tree = parser.parse(await readFile(new URL(path, root), "utf8"));
  if (!tree || tree.rootNode.hasError()) throw new Error("Rust syntax error in " + path);
}
console.log("Parsed " + paths.length + " focused Hub Rust sources");
