import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
const root="🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/";
test("the existing companion owns the unchanged public label domain",async()=>{
 const main=readFileSync(root+"🦀️.rs","utf8"); const companion=readFileSync(root+"🧪️tests/🥣️companion/🦀️.rs","utf8"); const law=readFileSync("🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🔬️app-label/🦀️.rs","utf8");
 expect(main).not.toContain("mod app_label_tests;"); expect(companion.match(/mod app_label_tests;/g)?.length).toBe(1); expect(companion).toContain("../../../🧪️tests/🔬️app-label/🦀️.rs"); expect((law.match(/#\[(?:test|semio_framework_async_macros::async_test)\]/g)??[]).length).toBeGreaterThan(30); expect(companion).not.toContain("semio_framework_manifest_app_surface::shell_hooks");
 const Parser=(await import("web-tree-sitter")).default; await Parser.init(); const parser=new Parser(); parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,""))); for(const source of [main,companion,law]){const tree=parser.parse(source);expect(tree.rootNode.hasError()).toBe(false);tree.delete()}parser.delete();
});
