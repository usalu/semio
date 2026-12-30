const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const editor = process.argv[2];
const text = fs.readFileSync(path.join(editor, "🫧️transient/🧵️work/🦀️.rs"), "utf8");
const native = fs.readFileSync(path.join(editor, "📥️local-image/🦀️.rs"), "utf8");
const kit = fs.readFileSync(path.join(editor, "🧰️kit/🧾️pdf17/🦀️.rs"), "utf8");
const route = text.match(/pub fn bounded_view_work<E>[\s\S]+?\n\}/)[0];
assert.ok(kit.includes("work: semio_s_artifact_stdio_pdf_view_lane::bounded_view_work,"));
assert.ok(native.includes("semio_s_artifact_stdio_pdf_view_lane::bounded_view_work::<Pdf17Editor>(tool)"));
const vec = JSON.parse(fs.readFileSync(path.join(__dirname, "compare-retained-route-fixtures.json"), "utf8"));
const sql = require("node:sqlite");
const db = new sql.DatabaseSync(":memory:");
const reference = db.prepare("SELECT CASE tool WHEN 'compare-document' THEN 'compare' WHEN 'replace-match' THEN 'checked' WHEN 'replace-all' THEN 'checked' ELSE 'generic' END AS route, CASE WHEN tool = 'compare-document' AND action = tool THEN payload END AS payload FROM (SELECT ? AS tool, ? AS action, ? AS payload)");
const rust = value => value === null ? "None" : "Some(" + JSON.stringify(value) + ")";
for (const row of vec) {
  const oracle = reference.get(row.tool, row.action, row.payload);
  assert.deepEqual([oracle.route, oracle.payload], [row.route, row.accepted]);
}
const runtime = [
'#![allow(dead_code, private_bounds, private_interfaces)]',
'use std::marker::PhantomData;',
'struct PdfSnapshot; struct PdfViewTransient; struct PdfViewTransientMutation;',
'trait PresenceLane { type Mutation; }',
'struct Presence; impl PresenceLane for Presence { type Mutation = (); }',
'trait ViewCarrier { fn view_edit(&self) -> Option<(&str,&str)>; }',
'struct Command(Option<&\'static str>, &\'static str);',
'impl ViewCarrier for Command { fn view_edit(&self)->Option<(&str,&str)> { self.0.map(|tool|(tool,self.1)) } }',
'trait BoundedNativeEditingEditor { type Snapshot; type Transient; type TransientMutation; type Command; type Presence; type PresenceMutation; const NATIVE_MAXIMUM_WORK_ITEMS: usize; fn native_edit_extent(); }',
'struct Editor;',
'impl BoundedNativeEditingEditor for Editor { type Snapshot=PdfSnapshot; type Transient=PdfViewTransient; type TransientMutation=PdfViewTransientMutation; type Command=Command; type Presence=Presence; type PresenceMutation=(); const NATIVE_MAXIMUM_WORK_ITEMS:usize=937; fn native_edit_extent(){} }',
'struct EditorApp<E>(PhantomData<E>); trait AppCommand { type Command; } impl<E:BoundedNativeEditingEditor> AppCommand for EditorApp<E> { type Command=E::Command; }',
'trait ArtifactCommandWork<A:AppCommand> { fn test(&self, command: &A::Command) -> (&str,Option<&str>,usize); }',
'struct Generic;',
'impl<E:BoundedNativeEditingEditor> ArtifactCommandWork<EditorApp<E>> for Generic { fn test(&self,_:&E::Command)->(&str,Option<&str>,usize){("generic",None,0)} }',
'fn bounded_native_edit_work<E:BoundedNativeEditingEditor>(_:&str)->Box<dyn ArtifactCommandWork<EditorApp<E>>> {Box::new(Generic)}',
'struct BoundedArtifactCommandWork;',
'fn checked_find_replace_reduce<E>(){}',
'impl BoundedArtifactCommandWork { fn new(_: &str,_:fn(),_:fn())->Self {Self} }',
'impl<E:BoundedNativeEditingEditor> ArtifactCommandWork<EditorApp<E>> for BoundedArtifactCommandWork { fn test(&self,_:&E::Command)->(&str,Option<&str>,usize){("checked",None,0)} }',
'fn view_work<E:BoundedNativeEditingEditor>(tool:&\'static str,f:impl FnOnce(&\'static str)->Box<dyn ArtifactCommandWork<EditorApp<E>>>)->Box<dyn ArtifactCommandWork<EditorApp<E>>> { f(tool) }',
'mod page { use super::*;',
'pub const COMPARE_TOOLS:[&str;1]=["compare-document"];',
'pub struct CompareWork<A:AppCommand>(fn(&A::Command)->Option<&str>,usize,PhantomData<A>);',
'impl<A:AppCommand> CompareWork<A> { pub fn new(f:fn(&A::Command)->Option<&str>,n:usize)->Self { Self(f,n,PhantomData) } }',
'impl<E:BoundedNativeEditingEditor> ArtifactCommandWork<EditorApp<E>> for CompareWork<EditorApp<E>> { fn test<\'a>(&self,command:&\'a E::Command)->(&\'static str,Option<&\'a str>,usize){("compare",(self.0)(command),self.1)} }',
'}',
route,
'fn main() {',
...vec.map(row => 'let cmd=Command(' + rust(row.action) + ',' + JSON.stringify(row.payload) + '); assert_eq!(bounded_view_work::<Editor>(' + JSON.stringify(row.tool) + ').test(&cmd),(' + JSON.stringify(row.route) + ',' + rust(row.accepted) + ',' + (row.route === "compare" ? "937" : "0") + '));'),
'}'
].join("\n").replace('fn test(&self, command: &A::Command) -> (&str,Option<&str>,usize);','fn test<\'a>(&self, command: &\'a A::Command) -> (&\'static str,Option<&\'a str>,usize);')
  .replaceAll("fn test(&self,_:&E::Command)->(&str,Option<&str>,usize)","fn test<'a>(&self,_:&'a E::Command)->(&'static str,Option<&'a str>,usize)")
  .replace("fn test(&self,command:&Command)->(&str,Option<&str>,usize)","fn test<'a>(&self,command:&'a E::Command)->(&'static str,Option<&'a str>,usize)");
const output = path.join(__dirname,"🗑️generated");
const source = path.join(output,"compare-retained-route-check.rs");
const binary = path.join(output,process.platform === "win32" ? "compare-retained-route-check.exe" : "compare-retained-route-check");
fs.writeFileSync(source,runtime);
const run = (exe,args) => spawnSync(exe,args,{stdio:"inherit"}).status;
assert.equal(run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",source,"-o",binary]),0);
assert.equal(run(binary,[]),process.env.PDF_STAGE_TEST_RED === "on" ? 101 : 0);
if(process.env.PDF_STAGE_TEST_RED !== "on") assert.ok(!native.includes('tool == "compare-document"'));
console.log("Shared factory routing and SQLite checked",vec.length,"cases.");
