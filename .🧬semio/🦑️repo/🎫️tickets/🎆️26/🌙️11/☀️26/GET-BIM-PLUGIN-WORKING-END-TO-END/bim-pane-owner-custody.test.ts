import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-owner-custody.vectors.json";
test("typed input remains fail closed and retains exact owner and bytes",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-owner-custody-retirement-stage/",import.meta.url),raw=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(raw,"hex")).toBe("b5881c4668365e2aa288bf101188dbf0559bf7138ebc03ad30b9284be9f7abef");const row=JSON.parse(raw.toString()).changes[0],bytes=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after);let s=bytes.toString();await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));let tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();
 for(const x of ["const PANE_POLL_OWNER_SEAM_ENABLED:bool=false;","owner.lifetime()!=request.lifetime","if current!=owner","std::sync::Arc::as_ptr(&cell) as usize!=owner.allocation","held.owner==owner && held.sequence==request.transition_sequence","held.action==request.action","OwnedPanePollOffer::Retry","OwnedPanePollOffer::Busy","cx.consume_retained(progress)?;cx.consume_fuel(1);","if held.owner!=owner{return Ok(false)}","cx.retirement_should_yield()"])expect(s).toContain(x);
 const a=s.indexOf("impl OwnedPanePollCustody"),b=s.indexOf("impl PluginExchangeOutput",a),unit=s.slice(a,b);expect(unit.indexOf("cx.consume_retained(progress)?")).toBeLessThan(unit.indexOf("self.held=Some(OwnedPanePollFact"));
 expect(unit).not.toContain("request.expected_id");expect(unit).not.toContain("request.expected_kind");
 const parent=new URL("./🗑️generated/bim-pane-disabled-boundary-source-early-successor/",import.meta.url),review=JSON.parse(readFileSync(new URL("review.json",parent),"utf8")),bridge=review.changes.find((row:{path:string})=>row.path.endsWith("🧬️wit-bridge/🪢️bridge/🦀️.rs"));const text=readFileSync(new URL(bridge.after,parent),"utf8");expect(text).toContain("pane lifecycle poll ingress disabled");expect(text).not.toContain("OwnedPanePollCustody");
});
test("owned input model denies missing gate or owner authority",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 AND ?2 AND ?3 AND ?4) AS ok");for(const [name,...args] of vectors as [string,...number[]][])expect((q.get(...args.slice(0,4)) as {ok:number}).ok,name).toBe(args[4]);});
