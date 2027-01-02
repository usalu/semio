import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-ack-root-comparison.vectors.json";
test("root identity comparison is scoped and never asserts refresh completion",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-ack-root-comparison-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("1194fb90977856a8ed38bb705696a5288216a85651f7a33f6fec9d98565f62a4");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString(),tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();if(row.path.includes("surface-reconciler"))expect(s).toContain("self.shadow.document_root_matches(Some(baseline))");else {expect(s).toContain("slot.issued_ack != Some((ack_generation, ack_revision, patch_sequence))");expect(s).toContain("slot.key == key && slot.surface.0.as_str() == surface");expect(s).toContain("current_generation <= ack_generation");expect(s).toContain("Ok(reconciler.document_root_matches(baseline))");expect(s).toContain("A match alone does not prove a fresh render");}}
});
test("SQLite oracle compares identity and rejects stale scope",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1>0 AND ?2>?1 AND ?3>0 AND ?3=?4 AND ?5=?6 AND ?7=?8 AND ?9=0) AS matched");for(const [name,oldGen,newGen,oldRev,newRev,keyA,keyB,rootA,rootB,pending,expected] of vectors as [string,number,number,number,number,number,number,string,string,number,number][])expect((q.get(oldGen,newGen,oldRev,newRev,keyA,keyB,rootA,rootB,pending) as {matched:number}).matched,name).toBe(expected);});
