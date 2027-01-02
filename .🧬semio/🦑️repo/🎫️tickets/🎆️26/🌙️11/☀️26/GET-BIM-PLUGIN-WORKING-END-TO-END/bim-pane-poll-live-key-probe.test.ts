import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
test("dedicated WIT event reaches a false gate before guest conversion", async () => {
 const stage=new URL("./🗑️generated/bim-pane-poll-live-key-probe/",import.meta.url);
 const review=readFileSync(new URL("review.json",stage));
 expect(Bun.SHA256.hash(review,"hex")).toBe("202b85558fa2c2f79e93b5680911b441f4c41f5888931ce3972f936c8bc444ab");
 await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(review.toString()).changes) {
  const b=readFileSync(new URL(row.after,stage));expect(Bun.SHA256.hash(b,"hex")).toBe(row.after);const s=b.toString();
  if(row.path.endsWith(".rs")){const tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();}
  if(row.path.endsWith("📜️events.wit")) {expect(s).toContain("pane-poll-lifecycle(pane-poll-input)");expect(s).toContain("use pane-poll-lifecycle.{pane-poll-input}");}
  if(row.path.includes("🪢️bridge/🦀️.rs")){expect(s).toContain("fn pane_poll_enabled(_: &wit_pane_poll::PanePollInput) -> bool { false }");expect(s).toContain("return Err(staging_fault(\"pane lifecycle poll ingress disabled or foreign\").into())");expect(s.indexOf("if !pane_poll_enabled(input) || !pane_poll_matches_live(runtime, input)")).toBeLessThan(s.indexOf("events.into_iter().next().map(wit_event_to_kernel)"));expect(s).toContain("W::PanePollLifecycle(_) => unreachable!"); expect(s).toContain("runtime.live_instance_key(input.lifetime.instance_id)"); expect(s).toContain("live.activation_generation == input.lifetime.activation_generation && live.guest_lifetime == input.lifetime.guest_lifetime");}
 }
});

test("SQLite live registry fences replaced and retired instances independently", () => {
 using db=new Database(":memory:"); db.exec("CREATE TABLE live(instance INTEGER PRIMARY KEY, activation INTEGER, guest INTEGER)"); db.exec("INSERT INTO live VALUES (3,7,9),(4,7,11)");
 const q=db.query("SELECT EXISTS(SELECT 1 FROM live WHERE instance=?1 AND activation=?2 AND guest=?3) AS admitted");
 const admitted=(instance:number,activation:number,guest:number)=>Boolean((q.get(instance,activation,guest) as {admitted:number}).admitted);
 expect(admitted(3,7,9)).toBe(true); expect(admitted(3,7,10)).toBe(false); expect(admitted(3,8,9)).toBe(false); expect(admitted(4,7,11)).toBe(true);
 db.exec("UPDATE live SET activation=8,guest=12 WHERE instance=3"); expect(admitted(3,7,9)).toBe(false); expect(admitted(3,8,12)).toBe(true); expect(admitted(4,7,11)).toBe(true);
 db.exec("DELETE FROM live WHERE instance=3"); expect(admitted(3,8,12)).toBe(false); expect(admitted(4,7,11)).toBe(true);
});

test("isolated native harness contains the exact staged live-key predicate", async () => {
 const base=new URL("./🗑️generated/bim-pane-poll-live-key-probe/",import.meta.url);
 const review=JSON.parse(readFileSync(new URL("review.json",base),"utf8"));const row=review.changes.find((row:{path:string})=>row.path.includes("🪢️bridge/🦀️.rs"));
 const source=readFileSync(new URL(row.after,base),"utf8");const start=source.indexOf("fn pane_poll_matches_live<"),end=source.indexOf("\npub async fn poll<",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const bytes=readFileSync(new URL("native-live-key-harness.rs",base));expect(Bun.SHA256.hash(bytes,"hex")).toBe("eb2dbb4e2794a112fc036838e708a4ddcf67e682f2ef06738fe7239564efaa72");expect(bytes.toString()).toContain(source.slice(start,end));
 await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));const tree=parser.parse(bytes.toString());expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();
});
