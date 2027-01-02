import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync,writeFileSync } from "node:fs";
import { resolve } from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-anchor.vectors.json";
const dir=new URL("./🗑️generated/bim-pane-anchor-stage/",import.meta.url);
const hash=(x:Uint8Array)=>Bun.SHA256.hash(x,"hex");
test("the staged paths bind render and command to the same authority",async()=>{
  const bytes=readFileSync(new URL("review.json",dir));
  expect(hash(bytes)).toBe("291bae49d559e83119ef6f0083fd7d07d0166671ee3cd6c86f7181728a6daefd");
  const rows=JSON.parse(bytes.toString()).changes as {path:string;after:string}[];
  expect(rows.length).toBe(6);
  await Parser.init();
  const parser=new Parser();
  parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  for(const row of rows){
    const object=readFileSync(new URL(row.after,dir));
    expect(hash(object)).toBe(row.after);
    const tree=parser.parse(object.toString());
    expect(tree?.rootNode.hasError(),row.path).toBe(false);
    tree?.delete();
  }
  const source=(suffix:string)=>readFileSync(new URL(rows.find(x=>x.path.endsWith(suffix))!.after,dir),"utf8");
  const bridge=source("window/🫧️transient/🦀️.rs");
  expect(bridge).toContain("const ENABLED: bool = false;");
  expect(bridge).toContain("pane_epoch:authority.pane_epoch");
  const render=source("play-app/🦀️.rs");
  expect(render.match(/outline_pane_anchor\(/g)?.length).toBe(2);
  expect(render).toContain("pane_presentation_epoch(transient.window, view_state.window_id.as_deref())");
  expect(source("io-and-retained-commands/🦀️.rs")).toContain("context.window_transient.as_ref()");
  const handler=source("outline-page/🦀️.rs");
  expect(handler).toContain("window.window_id(), ctx.pane_presentation_epoch.0");
  expect(handler).toContain("let mut next = ctx.window_transient.clone();");
  const outline=source("canvas-outline/🦀️.rs");
  const start=outline.indexOf("/// 🪟️ Adds the captured pane identity");
  const end=outline.indexOf("\n#[cfg(test)]",start);
  expect(start).toBeGreaterThan(0);
  const production=outline.slice(start,end);
  const arg=(x:number|string|null)=>x==="missing"?"None":x===null?"Some(None)":`Some(Some(${x}))`;
  const cases=vectors.map(v=>`    {
        let captured = outline_pane_anchor("base".into(), ${JSON.stringify(v.author)}, ${arg(v.epoch)}).unwrap();
        assert_eq!(captured, ${JSON.stringify(v.anchor)});
        let current = outline_pane_anchor("base".into(), ${JSON.stringify(v.current)}, ${arg(v.currentEpoch)});
        assert_eq!(current.as_deref().map(|anchor| if anchor == captured {35} else {0}).unwrap_or(0), ${v.offset});
        assert_eq!(outline_pane_is_current(&captured, ${JSON.stringify(v.current)}, ${arg(v.currentEpoch)}, "", [0;32], 0, ""), ${v.valid});
    }`).join("\n");
  writeFileSync(new URL("native-anchor.rs",dir),`fn outline_presentation_is_current(anchor: &str, _: &str, _: [u8;32], _: u64, _: &str) -> bool { anchor == "base" }
${production}
#[test]
fn vectors() {
${cases}
}
`);
});
test("SQLite independently agrees with the neutral pane vectors",()=>{
  using db=new Database(":memory:");
  const anchor=db.query("SELECT CASE WHEN ?2 IS NULL THEN 'base' ELSE 'base~' || printf('%016x', ?2) || '.' || lower(hex(?1)) END AS anchor");
  for(const v of vectors){
    const captured=(anchor.get(v.author,v.epoch) as {anchor:string}).anchor;
    const current=v.currentEpoch==="missing"?null:(anchor.get(v.current,v.currentEpoch) as {anchor:string}).anchor;
    expect(captured,v.name).toBe(v.anchor);
    expect(current===captured,v.name).toBe(v.valid);
    expect(current===captured?35:0,v.name).toBe(v.offset);
  }
});
