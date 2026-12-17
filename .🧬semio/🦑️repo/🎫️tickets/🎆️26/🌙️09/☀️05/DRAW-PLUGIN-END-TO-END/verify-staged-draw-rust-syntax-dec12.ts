/** 🔍️ Parses the exact guarded Rust sources with the repository's independent grammar test dependency. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";

await Parser.init({ locateFile: () => join(dirname(fileURLToPath(import.meta.resolve("web-tree-sitter"))), "tree-sitter.wasm") });
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(join(dirname(Bun.resolveSync("tree-sitter-wasms/package.json", import.meta.dir)), "out", "tree-sitter-rust.wasm")));
let parsed = 0;
let unclear = 0;
const errors = (root: Parser.SyntaxNode) => {
  const failed: { type: string; row: number; context: string }[] = [];
  const pending = [root];
  while (pending.length) {
    const node = pending.pop()!;
    if (node.isMissing() || node.type === "ERROR") failed.push({ type: node.type, row: node.startPosition.row + 1, context: (node.parent?.text ?? node.text).slice(0, 160) });
    if (node.hasError()) pending.push(...node.children);
  }
  return failed;
};
for (const stage of Bun.argv.slice(2)) {
  assert(/^[a-z0-9._/-]+$/.test(stage) && stage.startsWith(".cache/"));
  const manifest = JSON.parse(await readFile(join(stage, "stage.json"), "utf8")) as { bases: Record<string, string | null>; deletes?: string[] };
  for (const [path, base] of Object.entries(manifest.bases)) {
    if (!path.endsWith(".rs") || manifest.deletes?.includes(path)) continue;
    const target = resolve(stage, "tree", path);
    assert(!relative(resolve(stage, "tree"), target).startsWith(".."));
    const candidate = await readFile(target, "utf8");
    const tree = parser.parse(candidate);
    try {
      const result = new Bun.CryptoHasher("sha256").update(candidate).digest("hex");
      if (tree.rootNode.hasError()) {
        const original = base === null ? "" : await readFile(Bun.env.DRAW_PEER_RUST_BASE && path.endsWith("🔄️full-operation/🦀️.rs") && stage === ".cache/drqn" ? Bun.env.DRAW_PEER_RUST_BASE : path, "utf8");
        const originalSha = new Bun.CryptoHasher("sha256").update(original).digest("hex");
        const originalTree = parser.parse(original);
        try {
          const prior = errors(originalTree.rootNode);
          const next = errors(tree.rootNode);
          const semantic = (rows: typeof next) => rows.map(({ type, context }) => JSON.stringify([type, context])).sort();
          const shared = base === originalSha && JSON.stringify(semantic(prior)) === JSON.stringify(semantic(next));
          if (!shared) unclear++;
          console.log(JSON.stringify({ stage, path, base, result, syntax: shared ? "shared-grammar-diagnostic" : "diagnostic", prior, next }));
        } finally { originalTree.delete(); }
      } else {
        console.log(JSON.stringify({ stage, path, base, result, syntax: "parsed" }));
      }
      parsed++;
    } finally { tree.delete(); }
  }
}
assert(parsed > 0);
if (unclear > 0) process.exitCode = 1;
parser.delete();
