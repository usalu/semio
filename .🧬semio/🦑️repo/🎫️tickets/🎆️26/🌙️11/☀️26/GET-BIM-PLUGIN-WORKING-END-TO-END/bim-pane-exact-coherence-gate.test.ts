import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
test("exact surface selection requires the disabled immutable identity proof",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-exact-coherence-gate-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("b82a0ae75abd1b19cfb79e1ccfafa1339c168e4bf7c5b099ae8db703410b2782");const row=JSON.parse(b.toString()).changes[0],source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString();await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));const tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();const a=s.indexOf("pub fn select_exact_scope("),z=s.indexOf("pub fn advance_exact(",a),unit=s.slice(a,z);expect(unit).toContain("!PANE_EXACT_REFRESH_ENABLED");expect(unit).toContain("refresh_coherence::assess_global_view_identity");expect(unit).toContain("PaneGlobalCoherence::Identical");expect(unit).toContain("cursor.valid_for(view,window,kind)");expect(unit.indexOf("assess_global_view_identity")).toBeLessThan(unit.indexOf("self.scope=Some(lease)"));
});
