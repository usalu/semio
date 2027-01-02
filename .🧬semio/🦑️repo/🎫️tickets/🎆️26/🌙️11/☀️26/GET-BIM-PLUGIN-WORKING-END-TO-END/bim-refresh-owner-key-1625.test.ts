import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-refresh-owner-key.vectors.json";
test("owner key capture and per-step checks stay disabled",async()=>{
 const dir=new URL("./🗑️generated/bim-refresh-owner-key-1625-stage/",import.meta.url),raw=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(raw,"hex")).toBe("863a73d10ba26846b8d32d97ce6aa8b98f5528ed465ca05a8f048d2357ba553f");const row=JSON.parse(raw.toString()).changes[0],bytes=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after);let s=bytes.toString();await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));const tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();
 for(const x of ["const GLOBAL_REFRESH_OWNER_BINDING_ENABLED:bool=false;", "refresh_key:Option<RefreshOwnerKey>", "if !paid(cx,size_of::<Option<RefreshOwnerKey>>())?", "self.refresh_key=Some(key)", "expected!=Some(live)||live.allocation!=std::sync::Arc::as_ptr(actual) as usize", "original refresh owner changed before step", "original refresh owner changed after step"])expect(s).toContain(x);
 const a=s.indexOf("async fn advance_surface_refresh<"),b=s.indexOf("impl OriginalDecodedPluginCommand",a),f=s.slice(a,b);
 expect(f.indexOf("original refresh owner changed before step")).toBeLessThan(f.indexOf("let advanced=refresh.advance"));expect(f.indexOf("let advanced=refresh.advance")).toBeLessThan(f.indexOf("original refresh owner changed after step"));expect(f).not.toContain("self.refresh_key=None");
});
test("scheduler key model denies changed keys and allocations",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 != 0 AND ?1 = ?2 AND ?3 = ?4 AND ?1 = ?5) AS ok");for(const [name,before,current,expectedAllocation,actualAllocation,after,ok] of vectors as [string,number,number,number,number,number,number][])expect((q.get(before,current,expectedAllocation,actualAllocation,after) as {ok:number}).ok,name).toBe(ok);});

test("frozen parent exposes the exact key and allocation helpers",()=>{
 const base="/Users/ueli/.l/1924/c/50f9495726ce/", prefix="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
 const manifest=readFileSync(base+prefix+"⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs");
 expect(Bun.SHA256.hash(manifest,"hex")).toBe("19eb2dade709cb8efabcca382a08011c74d797f49d932c7574007ca1cc01bef1");
 const composition=readFileSync(new URL("./🗑️generated/bim-pane-disabled-boundary-native-registry/review.json",import.meta.url));
 expect(Bun.SHA256.hash(composition,"hex")).toBe("582c26839fbf5c9451e5cf99f48529cd7e2377ae344981b6cb9ca82abf8d6544");
 const registry=readFileSync(base+prefix+"⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🗃️instance-registry/🦀️.rs","utf8");
 const lifetime=readFileSync(base+prefix+"⚛️reactor/🚪️lifetime/🦀️.rs","utf8");
 const lease=readFileSync(base+prefix+"🚪️lifetime/🦀️.rs","utf8");
 const failure=readFileSync(base+"🧰️framework/🔨️modules/🧵️job/⚠️failure/🦀️.rs","utf8");
 expect(registry).toContain("pub fn live_instance_key(&self,instance:u32)");expect(lifetime).toContain("pub struct NativeCloseKey");expect(lifetime).toContain("pub allocation: usize");
 expect(lease).toContain("self.cell.as_ptr().cast::<()>() as usize");expect(failure).toContain("impl From<ValueError> for OriginalTurnFailure");
});
