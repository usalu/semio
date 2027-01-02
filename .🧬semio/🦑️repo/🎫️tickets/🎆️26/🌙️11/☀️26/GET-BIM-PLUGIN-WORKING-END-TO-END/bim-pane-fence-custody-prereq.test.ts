import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-fence-custody-prereq.vectors.json";
test("owned fence uses exact roster scope and never emits terminal applied",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-fence-custody-prereq-stage/",import.meta.url),raw=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(raw,"hex")).toBe("e427c167890b0a8c59b9afcf16c4efd0338c6df79f94eb60623dda9fd3b59d2a");const row=JSON.parse(raw.toString()).changes[0],bytes=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after);let s=bytes.toString();await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));let tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();
 for(const x of ["const PANE_POLL_OWNER_SEAM_ENABLED:bool=false;","const PANE_POLL_FENCE_CUSTODY_ENABLED:bool=false;","this.scope_phase!=3","if live!=fact.owner","if current!=fact.owner","std::sync::Arc::as_ptr(&cell) as usize!=fact.owner.allocation","instance.surface_contexts.borrow_window_lease(lease)","expected_id:&row.id,expected_kind:&row.window_kind_id","instance.app.pane_poll_fence(&request,cx)?","this.fenced=true;Ok(OwnedPaneFenceStep::Fenced)"])expect(s).toContain(x);
 const a=s.indexOf("fn advance_fence<"),b=s.indexOf("impl PluginExchangeOutput",a),f=s.slice(a,b);expect(f.indexOf("cx.consume_retained(progress)?")).toBeLessThan(f.indexOf("instance.app.pane_poll_fence"));expect(f).not.toContain("Applied");expect(f).not.toContain("pane_lifecycle_outcome");
 const parent=new URL("./🗑️generated/bim-pane-disabled-boundary-source-close-release-guard-successor/",import.meta.url),review=JSON.parse(readFileSync(new URL("review.json",parent),"utf8")),bridge=review.changes.find((row:{path:string})=>row.path.endsWith("🧬️wit-bridge/🪢️bridge/🦀️.rs"));const text=readFileSync(new URL(bridge.after,parent),"utf8");expect(text).toContain("pane lifecycle poll ingress disabled");expect(text).toContain("pane_lifecycle_outcome: None");
});
test("local fence model cannot advance without exact funded owner scope",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 AND ?2 AND ?3 AND ?4 AND ?5) AS fenced");for(const [name,...args] of vectors as [string,...number[]][])expect((q.get(...args.slice(0,5)) as {fenced:number}).fenced,name).toBe(args[5]);});
