import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
test("typed guest entry reaches owned custody and exclusive fence only behind false gates",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-poll-callgraph-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("e9df494c7758a50676a82e14603ac3ba3d04f14fd73a50eab1050d056cc7a9ea");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString();const tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();
  if(row.path.includes("🧾️typed-operations/🦀️.rs")){expect(s).toContain("const PANE_POLL_SCHEDULER_ENABLED: bool = false");expect(s).toContain("let (Some(custody), Some(scope)) = (custody, scope) else");expect(s).toContain("match custody.offer(live, fact)");expect(s).toContain("try_pane_poll_fence(runtime, &request, cx)?");expect(s).toContain("custody.record(live, &fact, PanePollState::Fenced)");}
  if(row.path.includes("🪢️bridge/🦀️.rs")){expect(s).toContain("fn pane_poll_enabled(_: &wit_pane_poll::PanePollInput) -> bool { false }");expect(s).toContain("turn::try_pane_poll_entry(runtime, None, None, fact, cx)?");expect(s.indexOf("if !pane_poll_enabled(input)")).toBeLessThan(s.indexOf("turn::try_pane_poll_entry(runtime, None, None, fact, cx)?"));}
  if(row.path.includes("🔄️turn/🦀️.rs"))expect(s).toContain("ops_typed_operations::{try_pane_poll_entry, PanePollScope}");
 }
});
