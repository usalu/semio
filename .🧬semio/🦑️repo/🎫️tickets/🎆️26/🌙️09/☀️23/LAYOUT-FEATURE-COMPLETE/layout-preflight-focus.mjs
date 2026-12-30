/** 🎯️ Compares native preflight focus decisions with independent document lookup. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { Database } from "bun:sqlite";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️focus-preflight-issue";
const cases = JSON.parse(await readFile(join(owner, "🧪️tests/🧫️fixtures/focus-target.json"), "utf8"));
const source = await readFile(join(owner, "🦀️.rs"), "utf8");
const native = name => new RegExp("^(?:pub )?fn " + name + "\\b[\\s\\S]*?^\\}", "mu").exec(source)?.[0];
const withString = value => value == null ? "None" : "Some(" + JSON.stringify(value) + ".to_owned())";
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "focus-"));
try {
  using db = new Database(":memory:");
  db.exec("CREATE TABLE pages (id TEXT, ordinal INT); INSERT INTO pages VALUES ('page-1',1),('page-2',2); CREATE TABLE placements (object TEXT, page TEXT); INSERT INTO placements VALUES ('frame-1','page-1'),('frame-inherited','page-1');");
  const oracle = db.query("SELECT pages.id, iif(placements.object IS NULL, NULL, placements.object) AS selected FROM pages LEFT JOIN placements ON placements.page=pages.id AND placements.object=?1 WHERE placements.object IS NOT NULL OR pages.id=?2 ORDER BY placements.object IS NULL, pages.id IS NOT ?2, pages.ordinal LIMIT 1");
  const expected = cases.map(row => {
    const result = oracle.get(row.objectId, row.pageId);
    assert.deepEqual([result?.id ?? null, result?.selected ?? null], [row.page, row.select], row.name);
    return result ? [result.id, ...row.bounds, result.selected ?? ""].join("|") : "fault";
  });
  const rust = join(folder, "focus.rs"), bin = join(folder, process.platform === "win32" ? "focus.exe" : "focus");
  await writeFile(rust, [
    "struct FocusPreflightIssue { object_id: Option<String>, page_id: Option<String> }",
    "struct Frame(&'static str, [f64;4]); impl Frame { fn bounds(&self) -> &[f64;4] { &self.1 } }",
    "struct Page { id:String, frames:Vec<Frame> } struct LayoutSnapshot { pages:Vec<Page> }",
    "struct Borrowed<'a> { frame:&'a Frame } impl Borrowed<'_> { fn bounds(&self) -> &[f64;4] { self.frame.bounds() } }",
    "fn resolve_page_where<'a>(_:&'a LayoutSnapshot,p:&'a Page,include:impl Fn(&str,&[f64;4])->bool)->Vec<Borrowed<'a>> {p.frames.iter().filter(|f|include(f.0,&f.1)).map(|frame|Borrowed{frame}).collect()}",
    "fn resolve_page_sources<'a>(d:&'a LayoutSnapshot,p:&'a Page,_:Option<()>,include:impl Fn(&str,&[f64;4])->bool)->Vec<Borrowed<'a>> {resolve_page_where(d,p,include)}",
    "fn frame_extent(b:&[f64;4])->[f64;4]{*b} fn page_bounds(_: &Page)->[f64;4]{[0.,0.,400.,500.]}",
    "struct ArtifactView<'a,T>{snapshot:&'a T} struct ConfigView<'a,T>(&'a T); struct LayoutConfig; struct LayoutMutation; struct LayoutConfigMutation;",
    "struct Fault; struct Missing; impl Missing { fn fault(&self)->Fault{Fault} } const ISSUE_TARGET_UNKNOWN:Missing=Missing;",
    "struct Emit<A,B>{effects:Vec<String>,kind:std::marker::PhantomData<(A,B)>} impl<A,B> Default for Emit<A,B>{fn default()->Self {Self{effects:Vec::new(),kind:std::marker::PhantomData}}}",
    "extern crate self as semio_s_artifact_layout_layout_editor_commands; fn layout_select_effect(ids:&[String],_:&str)->String{ids[0].clone()}",
    native("resolve_issue"), native("issue_target"), native("handle"),
    "fn check(object_id:Option<String>,page_id:Option<String>){let doc=LayoutSnapshot{pages:vec![Page{id:\"page-1\".into(),frames:vec![Frame(\"frame-1\",[10.,10.,40.,40.]),Frame(\"frame-inherited\",[50.,50.,100.,80.])]},Page{id:\"page-2\".into(),frames:vec![]}]}; let payload=FocusPreflightIssue{object_id,page_id}; match (issue_target(&doc,&payload),handle(&payload,&ArtifactView{snapshot:&doc},&ConfigView(&LayoutConfig))) {(Some((p,[a,b,c,d])),Ok(output))=>println!(\"{p}|{a}|{b}|{c}|{d}|{}\",output.effects.join(\",\")),(None,Err(_))=>println!(\"fault\"),_=>panic!(\"target and command disagree\")}}",
    "fn main(){", ...cases.map(row => "check(" + withString(row.objectId) + "," + withString(row.pageId) + ");"), "}",
  ].filter(Boolean).join("\n"));
  const build = Bun.spawn(["rustc", "--edition=2024", "-A", "dead_code", rust, "-o", bin], { stderr: "pipe" });
  assert.equal(await build.exited, 0, await new Response(build.stderr).text());
  const run = Bun.spawn([bin], { stdout: "pipe" });
  const result = await new Response(run.stdout).text();
  assert.equal(await run.exited, 0);
  assert.deepEqual(result.trimEnd().split(/\r?\n/u), expected);
  console.log(JSON.stringify({ cases: cases.length, selected: cases.filter(row => row.select).length }));
} finally {
  await rm(folder, { recursive: true, force: true });
}
