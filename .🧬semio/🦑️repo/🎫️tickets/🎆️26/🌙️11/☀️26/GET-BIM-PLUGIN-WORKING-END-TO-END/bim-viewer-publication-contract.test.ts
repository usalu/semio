import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
const root=import.meta.dirname, generated=join(root,"\u{1f5d1}\uFE0Fgenerated"), objects=join(generated,"sheet-objects");
const bytes=(p:string)=>readFileSync(p), hash=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const fixture=JSON.parse(bytes(join(root,"bim-viewer-publication-contract.vectors.json")).toString());
const row=JSON.parse(bytes(join(root,"bim-viewer-publication-contract-review.json")).toString()).changes[0];
const before=bytes(join(objects,row.before)).toString(), after=bytes(join(objects,row.after)).toString();
const table=(s:string)=>s.match(/const PUBLICATION_CONTRACTS: &'static \[ArtifactToolPublicationContract\] = &\[([\s\S]*?)\n    \];/)![1];
const entries=(s:string)=>Array.from(table(s).matchAll(/tool_id: ([A-Z_]+), lanes: &\[ArtifactToolPublicationLane::([A-Za-z]+)\]/g),m=>({symbol:m[1],lane:m[2]}));
test("registration contract exactly covers all real declared Viewer commands",()=>{
  const db=new Database(":memory:");
  try {
    db.run("CREATE TABLE declared(symbol TEXT PRIMARY KEY, variant TEXT UNIQUE, id TEXT UNIQUE, lane TEXT)");
    db.run("CREATE TABLE publication(symbol TEXT PRIMARY KEY, lane TEXT)");
    const add=db.query("INSERT INTO declared VALUES(?,?,?,?)");
    for(const c of fixture.commands) add.run(c.symbol,c.variant,c.id,c.lane);
    const insert=db.query("INSERT INTO publication VALUES(?,?)");
    for(const c of entries(before)) insert.run(c.symbol,c.lane);
    const missing=db.query("SELECT d.symbol FROM declared d LEFT JOIN publication p USING(symbol) WHERE p.symbol IS NULL ORDER BY d.symbol");
    expect(missing.all()).toEqual([{symbol:"SET_SUN"},{symbol:"SET_VISUAL_STYLE"}]);
    db.run("DELETE FROM publication"); for(const c of entries(after)) insert.run(c.symbol,c.lane);
    expect(missing.all()).toEqual([]);
    expect(db.query("SELECT p.symbol FROM publication p LEFT JOIN declared d USING(symbol) WHERE d.symbol IS NULL OR p.lane<>d.lane").all()).toEqual([]);
    expect(entries(after)).toHaveLength(10);
    const tools=after.match(/pub const BIM_VIEW_TOOL_IDS: &\[&str\] = &\[([^\]]+)\]/)![1].split(",").map(x=>x.trim());
    expect(tools).toEqual(fixture.commands.map((c:any)=>c.symbol));
    const enumBody=after.match(/pub enum BimViewCommand \{([\s\S]*?)\n\}/)![1];
    const variants=Array.from(enumBody.matchAll(/#\[dsl\(key = "([^"]+)"\)\]\s+([A-Za-z]+)/g),m=>[m[2],m[1]]);
    expect(variants).toEqual(fixture.commands.map((c:any)=>[c.variant,c.id]));
    for(const c of fixture.commands){
      expect(after).toContain('pub const '+c.symbol+': &str = "'+c.id+'";');
      expect(after).toContain('#[dsl(key = "'+c.id+'")]\n    '+c.variant);
      expect(after).toContain('=> '+c.symbol+',');
    }
  } finally {db.close()}
});
test("sealed preimage, exact fix, typed payloads and retirement derive are pinned",async()=>{
  const stage=bytes(join(generated,"am/01/stage.json"));
  expect(hash(stage)).toBe("ea624d22eb035ff42d0c1ad06392a52008b377b1926a2e8d322575387d5456e5");
  expect(JSON.stringify(JSON.parse(stage.toString()))).toContain(row.before);
  expect(hash(before)).toBe(row.before); expect(row.before).toBe("86ff7594a0c5c3267de405c38bb6415af042afba7fb0e5a4c769f72ba2b753c2");
  expect(hash(after)).toBe(row.after);
  const old="        ArtifactToolPublicationContract { tool_id: SHOW_ALL_ELEMENTS, lanes: &[ArtifactToolPublicationLane::WindowConfig] },\n";
  expect(before.split(old)).toHaveLength(2);
  expect(after).toBe(before.replace(old,old+"        ArtifactToolPublicationContract { tool_id: SET_SUN, lanes: &[ArtifactToolPublicationLane::WindowConfig] },\n        ArtifactToolPublicationContract { tool_id: SET_VISUAL_STYLE, lanes: &[ArtifactToolPublicationLane::WindowConfig] },\n"));
  expect(after).toContain("SetSun { field: String, value: String }"); expect(after).toContain("SetVisualStyle { style: String }");
  expect(after).toContain("semio_framework_value::RetireOwned, Clone, Debug, PartialEq");
  expect(after).toContain("window_config_mutations: vec![mutation]");
  expect(after).toContain("world_config().with_sun(field, value)"); expect(after).toContain("world_config().with_visual_style(style)");
  expect(fixture.payloads.SetSun).toEqual({field:"enabled",value:"true"}); expect(fixture.payloads.SetVisualStyle).toEqual({style:"wireframe"});
  await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));const tree=parser.parse(after);expect(tree.rootNode.hasError()).toBe(false);tree.delete();parser.delete();
});
