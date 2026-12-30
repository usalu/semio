import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";
const root = new URL("../../../../../../../", import.meta.url);
const engine = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/", root);
const bridge = await readFile(new URL("🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧰️document-render-plugin-install-and-native-loading/🦀️.rs", engine), "utf8");
const shell = await readFile(new URL("🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/📨️command-dispatch/🦀️.rs", engine), "utf8");
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", root))));
for (const source of [bridge,shell]) assert.equal(parser.parse(source)?.rootNode.hasError(),false);
function order(s:string,...parts:string[]) { let p=0; for(const part of parts){const i=s.indexOf(part,p); assert(i>=0,part); p=i+part.length;} }
const admission=bridge.slice(bridge.indexOf("pub async fn install_js_extension_checked"),bridge.indexOf("pub async fn retire_js_extension"));
order(admission,"ProgramBridgeEntry::from_js", "validate(&entry)?", 'get_fn(&lease, "commit")',"commit.call0(&lease)","register_extension_program","cancel.call0(&lease)");
const refresh=shell.slice(shell.indexOf("async fn load_browser_store_record"),shell.indexOf("pub async fn refresh_extension_store"));
order(refresh,"validate_extension_record(&record)?","SHELL_EXTENSION_LEDGER_CAPACITY","install_js_extension_checked", "resolve_load_order", "}).await?", "self.project_extension_record(record.clone())?", "self.plugins.retain");
assert(shell.includes("self.load_browser_store_record(record, terminology, locale).await"));
console.log("staged Store graph validation precedes production commit and projection");

const { Graph, alg } = await import("graphlib");
const cases = await Bun.file(new URL("wgpu-store-graph-cases.json", import.meta.url)).json();
for (const test of cases) {
  const nodes = test.nodes as Record<string,string[]>;
  const graph = new Graph();
  for (const id of Object.keys(nodes)) graph.setNode(id);
  const missing = Object.values(nodes).some(edges => edges.some(id => !(id in nodes)));
  for (const [id,edges] of Object.entries(nodes)) for (const edge of edges) if (edge in nodes) graph.setEdge(id,edge);
  assert.equal(!missing && alg.isAcyclic(graph), test.valid, test.name);
}
console.log("graphlib independently checked the language-neutral graph cases");
