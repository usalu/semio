import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
test("ack baseline owns the exact retained root until funded closure",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-ack-baseline-owner-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("3dcdeb73e7a367654d8d92f9b6f0c9f9220fd150dfe367347fe49ec4703c9d8b");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString(),tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();if(row.path.includes("ready-patches-and-publication-acks")){expect(s).toContain("pub struct PaneAcknowledgedBaseline {");expect(s).toContain("lease: Option<ui_contract::UiDocumentLease>");expect(s).toContain("lease.close_read_step_with_grant(items, bytes)?.complete");expect(s).toContain("self.capture_issued_ack_document(key, surface, generation, revision, patch_sequence");expect(s).toContain("baseline.key != key");expect(s).toContain("self.matches_issued_ack_root(key, surface, baseline.generation");expect(s).toContain("slot.completed_noop != Some(current_generation)");}}
});
