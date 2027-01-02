import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
test("issued ack witness crosses only confirmed pending authority",async()=>{
 const dir=new URL("./🗑️generated/bim-patch-ack-witness-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("8bd3364d77e65b0fdbe2344a734fe4a60a2bdc2d7c0a00147ad217db33e8a82b");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString(),tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();
  if(row.path.includes("📨️pending/🧪️tests/🩹️receipt/🦀️.rs")) expect(s).toContain("external_or_unmatched_ack_never_mints_reconcile_witness");
  if(row.path.includes("📨️pending/🦀️.rs")){expect(s).toContain("pub struct ConfirmedIssuedPatchAck<'a> { receipt:");expect(s).toContain("self.apply_issued_ack(receipt, surface, revision, admitted_bytes");expect(s).toContain("if done && advanced { generation = Some(ack.generation()); }");expect(s).toContain("if applied { generation.map(");}
  if(row.path.includes("ready-patches-and-publication-acks")){expect(s).toContain("evidence: &semio_plugin_reactor_lifecycle::ConfirmedIssuedPatchAck<'_>");expect(s).toContain("key.lifetime() != receipt.lifetime");expect(s).toContain("slot.issued_ack != Some((generation, revision, patch_sequence))");expect(s).toContain("reconciler.capture_document(target, admitted_bytes)");}
  if(row.path.includes("event-dispatch/🦀️.rs")){expect(s).toContain("apply_issued_ack_with_evidence(receipt");expect(s).toContain("PublishedAckVerdict::Advanced");expect(s).toContain("patches.record_issued_ack(key, &evidence)");expect(s.indexOf("apply_issued_ack_with_evidence(receipt")).toBeLessThan(s.indexOf("patches.record_issued_ack(key, &evidence)"));}
 }
});
