/** 🖼️ Checks placed-raster estimates against independent SQLite arithmetic. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { Database } from "bun:sqlite";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🚦️preflight";
const rows = JSON.parse(await readFile(join(owner, "🧪️tests/🔬️unit/placed-raster.json"), "utf8"));
const cards = JSON.parse(await readFile(join(owner, "🧪️tests/🔬️unit/image-original.json"), "utf8")).filter(row => Object.hasOwn(row, "cardLinkIssue"));
const source = await readFile(join(owner, "🦀️.rs"), "utf8");
const authored = name => new RegExp("^fn " + name + "\\b[\\s\\S]*?^\\}", "mu").exec(source)?.[0];
const occupied = authored("placed_link_state");
const cardState = authored("card_link_state");
const oracle = new Database(":memory:");
const expected = rows.map(row => {
  const { issue } = oracle.query(
    "SELECT CASE WHEN ?1 IN ('missing','modified') THEN 'asset.' || ?1 " +
    "WHEN ?2 AND ?3>0 AND ?4>0 THEN CASE WHEN min(72.0*?3/?5,72.0*?4/?6)<150.0 THEN 'asset.low_resolution' END " +
    "WHEN ?1 IS NULL AND ?7<150 THEN 'asset.low_resolution' END AS issue"
  ).get(row.state, +(!row.artifactKind && /\.(?:png|jpe?g|gif|webp)$/iu.test(row.path)), ...row.pixels, ...row.points, row.dpi);
  assert.equal(issue,row.expected,row.name);
  return issue ?? "ok";
});
for (const row of cards) {
  const { issue } = oracle.query("SELECT CASE WHEN ? IN ('missing','modified') THEN 'asset.' || ? END AS issue").get(row.state,row.state);
  assert.equal(issue,row.cardLinkIssue);
  expected.push(issue ?? "ok");
}
oracle.close();
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const dir = await mkdtemp(join(generated, "placed-raster-"));
try {
  const rust = join(dir, "check.rs"), bin = join(dir, process.platform === "win32" ? "check.exe" : "check");
  const cases = rows.map(row => {
    const state = row.state == null ? "None" : "Some(" + JSON.stringify(row.state) + ".to_owned())";
    return "probe(" + JSON.stringify(row.path) + "," + JSON.stringify(row.artifactKind ?? "") + "," + row.pixels.join(",") + "," + row.points.map(n=>n.toFixed(2)).join(",") + "," + row.dpi + "," + state + ");";
  }).join("\n");
  await writeFile(rust, [
    "extern crate self as semio_s_artifact_layout_layout_model;",
    "struct ImageLink { path:String, hash:String, state:Option<String>, dpi:u32, width:u32, height:u32, artifact_kind:String, artifact_ref:String }",
    "mod cards_host {pub fn media_type(_: &str,path:&str)-> &'static str { match path.rsplit('.').next().unwrap().to_ascii_lowercase().as_str() {\"png\"=>\"image/png\",\"jpg\"|\"jpeg\"=>\"image/jpeg\",\"gif\"=>\"image/gif\",\"webp\"=>\"image/webp\",_=>\"application/octet-stream\"}}}",
    source.match(/^const MINIMUM_PRINT_PPI: u32 = \d+;/mu)?.[0],
    authored("resolve_link_state"),
    occupied ?? "fn placed_link_state(link:&ImageLink,_:[f64;2])->&str {resolve_link_state(link)}",
    cardState ?? "fn card_link_state<'a>(link:&'a ImageLink,_:&str)->&'a str {resolve_link_state(link)}",
    "fn probe(path:&str,kind:&str,width:u32,height:u32,w:f64,h:f64,dpi:u32,state:Option<String>){ let link=ImageLink{path:path.to_owned(),hash:\"blake3:test\".into(),state,dpi,width,height,artifact_kind:kind.to_owned(),artifact_ref:String::new()}; let value=placed_link_state(&link,[w,h]); println!(\"{}\",match value { \"missing\"|\"modified\"|\"low_resolution\"=>format!(\"asset.{value}\"),_=>\"ok\".into()}); }",
    "fn card_probe(state:&str){ let link=ImageLink{path:\"picture.png\".into(),hash:\"blake3:test\".into(),state:Some(state.into()),dpi:72,width:300,height:300,artifact_kind:String::new(),artifact_ref:String::new()}; let value=card_link_state(&link,\"image\"); println!(\"{}\",match value { \"missing\"|\"modified\"|\"low_resolution\"=>format!(\"asset.{value}\"),_=>\"ok\".into()}); }",
    "fn main(){",cases,...cards.map(row => "card_probe(" + JSON.stringify(row.state) + ");"),"}",
  ].join("\n"));
  let child=Bun.spawn(["rustc","--edition=2024","-A","dead_code",rust,"-o",bin],{stdout:"pipe",stderr:"pipe"});
  assert.equal(await child.exited,0,await new Response(child.stderr).text());
  child=Bun.spawn([bin],{stdout:"pipe",stderr:"pipe"});
  const [lines,status]=await Promise.all([new Response(child.stdout).text(),child.exited]);
  assert.equal(status,0);
  assert.deepEqual(lines.trimEnd().split(/\r?\n/u),expected);
  console.log(JSON.stringify({ cases:expected.length, checked:expected }));
} finally {
  await rm(dir,{recursive:true,force:true});
}
