import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Parser from "web-tree-sitter";

test("the public snapshot carries the authority capture through duplication and refresh", async () => {
  const dir = new URL("./🗑️generated/bim-pane-anchor-bridge-stage/", import.meta.url);
  const bytes = readFileSync(new URL("review.json", dir));
  expect(Bun.SHA256.hash(bytes, "hex")).toBe("f1af79215a51be07fe6c6f237f67d88d022d46bf496ee157c441782aa7934789");
  const row = JSON.parse(bytes.toString()).changes[0];
  const source = readFileSync(new URL(row.after, dir));
  expect(Bun.SHA256.hash(source, "hex")).toBe(row.after);
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  const tree = parser.parse(source.toString());
  expect(tree?.rootNode.hasError()).toBe(false);
  tree?.delete();
  const text = source.toString();
  expect(text).toContain("pub fn pane_epoch(&self) -> Option<NonZeroU64> { self.pane_epoch }");
  expect(text).toContain("pane_epoch:self.pane_epoch,snapshot:");
  expect(text).toContain("pane_epoch:partition.pane_epoch.captured(),snapshot,mutation_issuer");
  expect(text).toContain("pane_epoch: partition.pane_epoch.captured(), snapshot,mutation_issuer");
  expect(text).toContain("pane_epoch:authority.pane_epoch,snapshot,mutation_issuer:");
});
