import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { relative } from "node:path";
import Parser from "web-tree-sitter";

const require = createRequire(import.meta.url);
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
for (const path of process.argv.slice(2)) {
  const tree = parser.parse(await readFile(path, "utf8"));
  try {
    if (!tree.rootNode.hasError()) {
      console.log("Parsed " + relative(process.cwd(), path));
      continue;
    }
    const pending = [tree.rootNode];
    while (pending.length) {
      const node = pending.pop();
      if (node.type === "ERROR" || node.isMissing()) {
        const { row, column } = node.startPosition;
        console.error(path + ":" + (row + 1) + ":" + (column + 1) + " " + node.type);
      } else {
        pending.push(...node.children.filter(child => child.hasError()));
      }
    }
    process.exitCode = 1;
  } finally { tree.delete(); }
}
parser.delete();
