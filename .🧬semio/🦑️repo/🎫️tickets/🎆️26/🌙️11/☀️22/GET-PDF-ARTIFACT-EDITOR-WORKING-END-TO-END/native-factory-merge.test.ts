import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve, dirname} from "node:path";
const file = "🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🏗️loader/🏭️factory-assets/🦀️.rs";
const source = readFileSync(resolve(import.meta.dir, "../../../../../../..", file), "utf8");
test("independent pinned Rust parser accepts the factory loader", async () => {
  const {default: Parser} = await import("web-tree-sitter");
  await Parser.init();
  const language = await Parser.Language.load(resolve(dirname(Bun.resolveSync("tree-sitter-wasms/package.json", process.cwd())), "out/tree-sitter-rust.wasm"));
  const parser = new Parser(); parser.setLanguage(language);
  const tree = parser.parse(source), errors: string[] = [], pending = [tree.rootNode];
  while (pending.length) { const node = pending.pop()!; if (node.type === "ERROR" || node.isMissing()) errors.push(node.type + ":" + (node.startPosition.row + 1)); pending.push(...node.children); }
  expect(errors).toEqual([]);
});
test("factory merge retains strict shared semantics and exact descriptor custody", () => {
  expect(source).toContain("capability.scope != semio_framework::Scope::App");
  expect(source).toContain("shared_descriptor_v1(member) != *shared");
  expect(source).toContain("aggregate.manifest.capabilities = member.manifest.capabilities.clone()");
  expect(source).toContain("capability.scope == semio_framework::Scope::App && !aggregate.manifest.capabilities.contains(capability)");
  expect(source).toContain("if aggregate != descriptor");
  expect(source).toContain("descriptor_byte_sha256: member.descriptor_file().sha256.clone()");
  expect(source).toContain("foreign_scope.manifest.capabilities[0].scope = semio_framework::Scope::Global");
});
