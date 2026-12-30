import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";

test("transition row comparison is publicly forwarded through its canonical facades", async () => {
  await Parser.init({locateFile: () => resolve(dirname(fileURLToPath(import.meta.resolve("web-tree-sitter"))), "tree-sitter.wasm")});
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(resolve(dirname(fileURLToPath(import.meta.resolve("tree-sitter-wasms/package.json"))), "out/tree-sitter-rust.wasm")));
  const cases = [
    ["🧰️framework/🔨️modules/📡️replication/🔗️causal/📦️packages/🦀️rust/🦀️.rs", "pub use transition_row_comparison::{RetainedTransitionRowComparison, ScopedTransitionRowComparison};"],
    ["🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs", "pub use semio_framework_replication_causal::{RetainedTransitionRowComparison, ScopedTransitionRowComparison};"],
    ["🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs", "pub use protocol::causal;"],
  ];
  for (const [file, declaration] of cases) {
    const tree = parser.parse(readFileSync(file!, "utf8"));
    expect(tree.rootNode.hasError(), file).toBe(false);
    const visit = (node: Parser.SyntaxNode): boolean => node.type === "use_declaration" && node.text === declaration || node.namedChildren.some(visit);
    expect(visit(tree.rootNode), file).toBe(true);
  }
  const replication = Bun.TOML.parse(readFileSync("🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/Cargo.toml", "utf8")) as {lib: {name: string}};
  expect(replication.lib.name).toBe("protocol");
});
