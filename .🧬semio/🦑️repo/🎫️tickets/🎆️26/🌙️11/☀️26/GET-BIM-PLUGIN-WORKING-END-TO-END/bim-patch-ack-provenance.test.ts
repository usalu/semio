import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-patch-ack-provenance.vectors.json";
test("explicit issued ACK gates a bounded snapshot lease",async()=>{
 const dir=new URL("./🗑️generated/bim-patch-ack-provenance-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("9eb32a0858e6cd4036f73d88ce40241b6bd000a0aef4bcafeb5656c3a00a626f");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const tree=parser.parse(source.toString());expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();if(row.path.includes("ready-patches-and-publication-acks")){expect(source.toString()).toContain("slot.issued_ack = Some((generation, revision, patch_sequence))");expect(source.toString()).toContain("capture_issued_ack_document");expect(source.toString()).toContain("slot.issued_ack != Some((generation, revision, patch_sequence))");}if(row.path.includes("event-dispatch/🦀️.rs")){const text=source.toString();expect(text).toContain("if verdict == semio_plugin_reactor_patches::PublishedAckVerdict::Advanced");expect(text).toContain("if let (true, Some(generation), Ok(key))");expect(text.indexOf("apply_issued_ack(receipt")).toBeLessThan(text.indexOf("patches.record_issued_ack(key"));}}
});
test("SQLite refuses empty-only and stale or foreign evidence",()=>{
 using db=new Database(":memory:");const q=db.query("SELECT (?1=1 AND ?2=?3 AND ?4=?5 AND ?4>0 AND ?6=0 AND ?7=0) AS admitted");for(const [name,issued,ackGen,currentGen,ackRev,currentRev,foreign,pending,expected] of vectors as [string,boolean,number,number,number,number,boolean,boolean,boolean][])expect(Boolean((q.get(+issued,ackGen,currentGen,ackRev,currentRev,+foreign,+pending) as {admitted:number}).admitted),name).toBe(expected);
});
