import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-refresh-completion-handoff.vectors.json";
test("opaque receipt is bound and discarded before its refresh",async()=>{
 const dir=new URL("./🗑️generated/bim-refresh-completion-handoff-stage/",import.meta.url),raw=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(raw,"hex")).toBe("d015d1720f223760ad03a02b0006808469631d2e2416747929f3612bf318099e");const rows=JSON.parse(raw.toString()).changes;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));const sources=rows.map((row:{after:string})=>{const b=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(b,"hex")).toBe(row.after);let t=parser.parse(b.toString());expect(t?.rootNode.hasError()).toBe(false);t?.delete();return b.toString()});const [n,r,m]=sources;
 for(const x of ["pub struct OriginalSurfaceCompletion { owner:u64,proof:GlobalRefreshCompletion }","let Some(owner)=super::next_refresh_identity()","receipt.owner==self.completion_owner","self.strong.as_ref().is_some_and(|parent|Arc::ptr_eq(&parent.0,source))","self.completion.take().map(|proof|OriginalSurfaceCompletion{owner,proof})","const GLOBAL_REFRESH_COMPLETION_ENABLED: bool = false;"])expect(n).toContain(x);
 expect(r).toContain("pub use native::{OriginalSurfaceCompletion,OriginalSurfaceRefresh");
 for(const x of ["const GLOBAL_REFRESH_OWNER_BINDING_ENABLED:bool=false;","refresh_completion:Option<OriginalSurfaceCompletion>","refresh.validate_global_completion(receipt,&instance.surface_contexts,source,cx)","refresh.take_global_completion(&instance.surface_contexts,source,cx)?","Some(runtime.live_instance_key(instance_id)?)!=expected","paid(cx,size_of::<Option<OriginalSurfaceCompletion>>())"])expect(m).toContain(x);
 let a=m.indexOf("fn close_owned(&mut self,cx"),b=m.indexOf("if let Some(projection)=self.projection",a),close=m.slice(a,b);expect(close).toContain("self.refresh_completion.take()");expect(close.indexOf("self.refresh_completion.take()")).toBeLessThan(close.indexOf("refresh.close_step(cx)"));
});
test("completion receipt model refuses foreign or incomplete owners",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 AND ?2 AND ?3 != 0 AND ?3 = ?4 AND ?5 = ?6 AND ?7 = ?8 AND ?9) AS ok");for(const [name,...args] of vectors as [string,...number[]][])expect((q.get(...args.slice(0,9)) as {ok:number}).ok,name).toBe(args[9]);});
