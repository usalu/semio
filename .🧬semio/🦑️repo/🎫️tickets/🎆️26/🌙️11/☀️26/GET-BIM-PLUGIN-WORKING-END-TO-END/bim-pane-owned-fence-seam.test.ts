import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-owned-fence-seam.vectors.json";
test("owned-key fence is disabled and pays before existing partition mutation",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-owned-fence-seam-stage/",import.meta.url),raw=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(raw,"hex")).toBe("1f4619a1a4f43ec4e9674341035ae52949be0d647373917d22c85e9e7616d958");const rows=JSON.parse(raw.toString()).changes;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));const sources=rows.map((row:{after:string,path:string})=>{let b=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(b,"hex")).toBe(row.after);let t=parser.parse(b.toString());if(row.path.includes("plugin-app-impl")){const base=readFileSync("/Users/ueli/.l/1924/c/50f9495726ce/"+row.path,"utf8"),prior=parser.parse(base);expect(t?.rootNode.descendantsOfType("ERROR").map(node=>node.text)).toEqual(prior?.rootNode.descendantsOfType("ERROR").map(node=>node.text));prior?.delete();}else expect(t?.rootNode.hasError()).toBe(false);t?.delete();return b.toString()});const [registry,app,implementation,typed]=sources;
 for(const x of ["id != expected_id || kind != expected_kind","owner.mount_existing_pane(id, epoch)","owner.retire_pane(id, epoch)","cx.consume_retained(progress)?","self.partitions.get_mut(window_id)"])expect(registry).toContain(x);
 expect(registry.indexOf("cx.consume_retained(progress)?",registry.indexOf("pub fn apply_pane_poll_fence"))).toBeLessThan(registry.indexOf("owner.mount_existing_pane(id, epoch)",registry.indexOf("pub fn apply_pane_poll_fence")));
 expect(app).toContain("PanePollOutcome::Rejected");expect(implementation).toContain("apply_pane_poll_fence");
 for(const x of ["const PANE_POLL_OWNER_SEAM_ENABLED:bool=false;","owner.lifetime()!=request.lifetime","if live!=owner","std::sync::Arc::as_ptr(&cell) as usize!=owner.allocation","if current!=owner","active.app.pane_poll_fence(request,cx)"])expect(typed).toContain(x);
 const parent=new URL("./🗑️generated/bim-pane-disabled-boundary-source-early-successor/",import.meta.url),review=JSON.parse(readFileSync(new URL("review.json",parent),"utf8")),bridge=review.changes.find((row:{path:string})=>row.path.endsWith("🧬️wit-bridge/🪢️bridge/🦀️.rs"));expect(readFileSync(new URL(bridge.after,parent),"utf8")).toContain("pane lifecycle poll ingress disabled");
});
test("fence model rejects disabled, foreign and unpaid cases",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 AND ?2 AND ?3 AND ?4 AND ?5) AS ok");for(const [name,...args] of vectors as [string,...number[]][])expect((q.get(...args.slice(0,5)) as {ok:number}).ok,name).toBe(args[5]);});
