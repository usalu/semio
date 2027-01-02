import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-exact-issued-patch.vectors.json";
test("review binds the actual fixed-capacity issued owner and receipt tests",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-exact-issued-patch-stage/",import.meta.url),raw=readFileSync(new URL("review.json",dir));
 expect(Bun.SHA256.hash(raw,"hex")).toBe("5a0aed5821e7eaf6364d3b941f1eb733ac274e627e3bbf31f3c8429f34e608ba");
 const rows=JSON.parse(raw.toString()).changes;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of rows){const bytes=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after);let tree=parser.parse(bytes.toString());expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();}
 const s=readFileSync(new URL(rows[0].after,dir),"utf8");expect(s).toContain("slots: [Option<PendingPatchSlot>; PENDING_PATCH_CAPACITY]");expect(s).toContain("!slot.acknowledged && slot.issued.as_ref().is_some_and(|issued| issued.matches(receipt, surface, revision))");expect(s).toContain("self.committed && self.receipt == receipt && self.surface.0.as_str() == surface && self.revision == revision");expect(s).toContain("slot.issued = None;");
 const tests=readFileSync(new URL(rows[1].after,dir),"utf8");for(const v of ["pending.commit_emission()","patch_sequence: issued.patch_sequence + 1","7:other","patch.revision.0 + 1","pending.apply_issued_ack"])expect(tests).toContain(v);
});
test("independent SQLite predicate over neutral receipt vectors",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 AND NOT ?2 AND ?3 AND ?4 AND ?5 AND ?6) AS pending");for(const row of vectors)expect((q.get(...row.slice(0,6)) as {pending:number}).pending).toBe(row[6]);});
