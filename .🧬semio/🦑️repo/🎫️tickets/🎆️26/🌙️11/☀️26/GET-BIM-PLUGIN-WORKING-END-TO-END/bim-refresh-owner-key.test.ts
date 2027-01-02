import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-refresh-owner-key.vectors.json";
test("owner key capture and per-step checks stay disabled",async()=>{
 const dir=new URL("./🗑️generated/bim-refresh-owner-key-stage/",import.meta.url),raw=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(raw,"hex")).toBe("13a303340541c0dae9f99874ca7dc448a1cde2aabac87b5afc93c8f9a03a52af");const row=JSON.parse(raw.toString()).changes[0],bytes=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after);let s=bytes.toString();await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));const tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();
 for(const x of ["const GLOBAL_REFRESH_OWNER_BINDING_ENABLED:bool=false;", "refresh_key:Option<RefreshOwnerKey>", "if !paid(cx,size_of::<Option<RefreshOwnerKey>>())?", "self.refresh_key=Some(key)", "expected!=Some(live)||live.allocation!=std::sync::Arc::as_ptr(actual) as usize", "original refresh owner changed before step", "original refresh owner changed after step"])expect(s).toContain(x);
 const a=s.indexOf("async fn advance_surface_refresh<"),b=s.indexOf("impl OriginalDecodedPluginCommand",a),f=s.slice(a,b);
 expect(f.indexOf("original refresh owner changed before step")).toBeLessThan(f.indexOf("let advanced=refresh.advance"));expect(f.indexOf("let advanced=refresh.advance")).toBeLessThan(f.indexOf("original refresh owner changed after step"));expect(f).not.toContain("self.refresh_key=None");
});
test("scheduler key model denies changed keys and allocations",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 != 0 AND ?1 = ?2 AND ?3 = ?4 AND ?1 = ?5) AS ok");for(const [name,before,current,expectedAllocation,actualAllocation,after,ok] of vectors as [string,number,number,number,number,number,number][])expect((q.get(before,current,expectedAllocation,actualAllocation,after) as {ok:number}).ok,name).toBe(ok);});
