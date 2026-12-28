import { readFileSync, existsSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { globSync } from "glob";
import Parser from "web-tree-sitter";

const graph = JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🗑️generated/guest-unit-graph-505cc1e24d17.json", "utf8"));
const cut = "/Users/ueli/.l/3f08/c/505cc1e24d17/";
const selected = graph.units.filter(u => u.pkg_id?.includes("semio-plugin-instance") && !u.pkg_id.includes("instance-jobs"));
const roots = [...new Set(selected.map(u => dirname(resolve(u.target.src_path.replace(cut, "")))) )];
const paths = new Set();
for (const root of roots) for (const path of globSync(`${root}/**/*.rs`, { nodir: true })) {
  if (!path.includes("/👷️jobs/") && !path.includes("/🧪️tests/") && !path.includes("/📦️packages/")) paths.add(path);
}
await Parser.init();
const grammar = await Parser.Language.load(".cache/b/d/m/j/f4eb3a16090845f019ef/node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm");
const parser = new Parser(); parser.setLanguage(grammar);
const index = new Map(); let impls = 0;
for (const path of paths) {
  if (!existsSync(path)) continue;
  const tree = parser.parse(readFileSync(path, "utf8"));
  function walk(node, test) {
    const siblings = node.parent?.namedChildren ?? [];
    const pos = siblings.findIndex(x => x.id === node.id);
    let attrs = "";
    for (let i = pos - 1; i >= 0 && siblings[i].type === "attribute_item"; i--) attrs += siblings[i].text;
    const inTest = test || /cfg\s*\(\s*test\s*\)/.test(attrs);
    if (node.type === "impl_item" && !node.childForFieldName("trait") && !inTest) {
      const owner = node.childForFieldName("type")?.text?.replace(/\s+/g, "").replace(/<.*$/, "");
      const body = node.childForFieldName("body");
      if (owner && body) { impls++;
        for (const fn of body.namedChildren.filter(x => x.type === "function_item")) {
          const method = fn.childForFieldName("name")?.text;
          if (!method) continue;
          const key = `${owner}::${method}`;
          const items = index.get(key) ?? [];
          items.push({ path, line: fn.startPosition.row + 1, attrs }); index.set(key, items);
        }
      }
    }
    for (const child of node.namedChildren) walk(child, inTest);
  }
  walk(tree.rootNode, false); tree.delete();
}
console.log(`selectedUnits=${selected.length} roots=${roots.length} files=${paths.size} inherentImpls=${impls}`);
for (const [key, items] of index) if (items.length > 1) console.log(JSON.stringify({ key, items }));
