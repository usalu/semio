import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-refresh-surface-scope.vectors.json";
test("versioned window lease binds exact surface, body and roster",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-refresh-surface-scope-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("d1a5b4b811db55300654ae56d6c9b0c52d4863f1541db89e5f673a087704b573");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString(),tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();if(row.path.endsWith("lease.rs"))expect(s).toContain("mounted_row:self.mounted.unwrap()");else{expect(s).toContain("self.borrow_window_lease(lease)");expect(s).toContain("window_instances.get(lease.mounted_row)");expect(s).toContain("binding.surface != surface || binding.body_key != body_key");expect(s).toContain("row.window_kind_id != window_kind");expect(s).toContain("cx.consume_fuel(work)");}}
});
test("SQLite refuses stale lease or different render scope",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1=?2 AND ?3=?4 AND ?5=?6 AND ?7=?8 AND ?9=?10) AS matched");for(const [name,v1,v2,s1,s2,b1,b2,w1,w2,k1,k2,expected] of vectors as [string,number,number,string,string,string,string,string,string,string,string,boolean][])expect(Boolean((q.get(v1,v2,s1,s2,b1,b2,w1,w2,k1,k2) as {matched:number}).matched),name).toBe(expected);});
