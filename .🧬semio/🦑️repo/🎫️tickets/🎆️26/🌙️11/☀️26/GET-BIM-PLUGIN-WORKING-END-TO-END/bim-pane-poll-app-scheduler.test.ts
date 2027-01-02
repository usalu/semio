import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
test("disabled scheduler binds the exclusive app owner and typed fence",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-poll-app-scheduler-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("e21e5fe73449ebe055674d94967045aa7b311606a5012a10d9d5b41622d2c10d");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString();const tree=parser.parse(s);if(row.path.includes("🔌️plugin-app-impl/🦀️.rs")){const receipt=JSON.parse(readFileSync(new URL("./🗑️generated/bim-candidate-source-1625.json",import.meta.url),"utf8"));const original=readFileSync(resolve(receipt.root,row.path));expect(Bun.SHA256.hash(original,"hex")).toBe(row.before);const prior=parser.parse(original.toString());const errors=(root:any)=>{const todo=[root], found:string[]=[];while(todo.length){const node=todo.pop();if(node.type==="ERROR"||node.isMissing())found.push(node.type+":"+node.text);todo.push(...node.children.filter((child:any)=>child.hasError()||child.type==="ERROR"||child.isMissing()));}return found.sort()};expect(errors(tree?.rootNode)).toEqual(errors(prior?.rootNode));prior?.delete();}else expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();
  if(row.path.includes("🧾️typed-operations/🦀️.rs")){expect(s).toContain("const PANE_POLL_SCHEDULER_ENABLED: bool = false");expect(s).toContain("Err(std::sync::TryLockError::WouldBlock) => return Ok(PanePollOutcome::Pending)");expect(s).toContain("if current != key { return Ok(PanePollOutcome::Rejected); }");expect(s.indexOf("if !PANE_POLL_SCHEDULER_ENABLED")).toBeLessThan(s.indexOf("active.app.pane_poll_fence(request, cx)"));}
  if(row.path.includes("🔌️plugin-app-impl/🦀️.rs"))expect(s).toContain("self.stores.window_transient_store.apply_pane_poll_fence");
  if(row.path.includes("reactor/🔌️app/🦀️.rs"))expect(s).toContain("Result<PanePollOutcome, OriginalTurnFailure> { Ok(PanePollOutcome::Rejected) }");
 }
});
test("SQLite independently models exclusive pending and replaced owner",()=>{
 using db=new Database(":memory:");db.exec("CREATE TABLE owner(instance INTEGER PRIMARY KEY,activation INTEGER,guest INTEGER,locked INTEGER);INSERT INTO owner VALUES(3,7,9,0)");const q=db.query("SELECT CASE WHEN activation!=?2 OR guest!=?3 THEN 'rejected' WHEN locked THEN 'pending' ELSE 'fenced' END AS outcome FROM owner WHERE instance=?1");const run=(a:number,g:number)=> (q.get(3,a,g) as {outcome:string}).outcome;expect(run(7,9)).toBe("fenced");db.exec("UPDATE owner SET locked=1 WHERE instance=3");expect(run(7,9)).toBe("pending");db.exec("UPDATE owner SET locked=0,activation=8,guest=10 WHERE instance=3");expect(run(7,9)).toBe("rejected");expect(run(8,10)).toBe("fenced");
});
