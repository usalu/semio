import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-refresh-source-identity.vectors.json";
test("staged source uses funded parent-scoped weak custody", async()=>{
 const dir=new URL("./🗑️generated/bim-refresh-source-identity-stage/",import.meta.url),raw=readFileSync(new URL("review.json",dir));
 expect(Bun.SHA256.hash(raw,"hex")).toBe("aa4fa0257447ac8e77211205d739e52dfd7ee346a88662b071b6d69e99d562e6");
 const rows=JSON.parse(raw.toString()).changes;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of rows){const bytes=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after);const tree=parser.parse(bytes.toString());expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();}
 const s=readFileSync(new URL(rows[1].after,dir),"utf8");
 for(const fragment of ["const SOURCE_IDENTITY_ENABLED: bool = false;", "if !SOURCE_IDENTITY_ENABLED || slot.is_some()", "paid(cx, demand::<Option<Weak<ViewModel>>>()", "Arc::downgrade(parent)", "source.as_ptr() == Arc::as_ptr(parent)", "with_original_native_weak_parent(parent", "return_original_native_weak(&mut *self.source)", "self.terminal_is_empty()"])expect(s).toContain(fragment);
 const api=readFileSync("🧰️framework/🔨️modules/🧵️job/⏱️context/📦️return/🪶️weak/🦀️.rs","utf8");
 expect(api).toContain("parent.allocation!=source.as_ptr()as usize");
 expect(api).toContain("self.retirement_should_yield()");
 expect(api).toContain("drop(original.take())");
});
test("identity oracle requires same live funded owner",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 = ?2 AND ?3 AND ?4) AS ok");for(const [name,left,right,live,funded,expected] of vectors as [string,number,number,number,number,number][])expect((q.get(left,right,live,funded) as {ok:number}).ok,name).toBe(expected);});
