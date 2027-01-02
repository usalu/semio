import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
test("dedicated WIT event reaches a false gate before guest conversion", async () => {
 const stage=new URL("./🗑️generated/bim-pane-poll-rejection-probe/",import.meta.url);
 const review=readFileSync(new URL("review.json",stage));
 expect(Bun.SHA256.hash(review,"hex")).toBe("78d48f8fa63f5d812d92117d15d07315e6fe9c120b187c90164c0e8c8e94f596");
 await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(review.toString()).changes) {
  const b=readFileSync(new URL(row.after,stage));expect(Bun.SHA256.hash(b,"hex")).toBe(row.after);const s=b.toString();
  if(row.path.endsWith(".rs")){const tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();}
  if(row.path.endsWith("📜️events.wit")) {expect(s).toContain("pane-poll-lifecycle(pane-poll-input)");expect(s).toContain("use pane-poll-lifecycle.{pane-poll-input}");}
  if(row.path.includes("🪢️bridge/🦀️.rs")){expect(s).toContain("fn pane_poll_enabled(_: &wit_pane_poll::PanePollInput) -> bool { false }");expect(s).toContain("return Err(staging_fault(\"pane lifecycle poll ingress disabled\").into())");expect(s.indexOf("if !pane_poll_enabled(input)")).toBeLessThan(s.indexOf("events.into_iter().next().map(wit_event_to_kernel)"));expect(s).toContain("W::PanePollLifecycle(_) => unreachable!");}
 }
});
