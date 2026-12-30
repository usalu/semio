const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const { DatabaseSync } = require("node:sqlite");
const [page,mode] = process.argv.slice(2);
const source = fs.readFileSync(path.join(page, "✍️authoring/🦀️.rs"), "utf8");
const init = source.match(/let outcome: Result<ArtifactCommandWorkStep<A>, semio_plugin::Fault> = \(\|\| \{\n([\s\S]+?)            match self\.job\.as_mut\(\)\.expect\("authoring job"\)/)[1];
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "pdf-authoring-first-turn-fixtures.json"), "utf8"));
const db = new DatabaseSync(":memory:");
const query = db.prepare("SELECT CASE WHEN action = 'extract-pages' THEN 'extract' WHEN action = 'replace-page' THEN CASE WHEN body = '' THEN 'blank' ELSE 'replace' END ELSE 'insert' END AS kind, 1 AS parses FROM (SELECT ? AS action, ? AS body)");
for (const row of fixture) {
  const oracle = query.get(row.action,row.text);
  assert.deepEqual([oracle.kind,oracle.parses],[row.kind,row.parses]);
}
const runtime = [
'#![allow(dead_code)]',
'use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};',
'static PARSES: AtomicUsize = AtomicUsize::new(0);',
'mod semio_plugin { pub struct Emit { pub artifact_mutations: Vec<()> } impl Default for Emit { fn default() -> Self { Self { artifact_mutations: Vec::new() } } } }',
'enum ArtifactCommandWorkStep { Complete(semio_plugin::Emit), Progress }',
'struct Snapshot { pages: Vec<()> }',
'struct Fields { page: usize, text: String, extra: String, width: f64, height: f64 }',
'struct Input { text: &\'static str, extra: &\'static str }',
'fn fields(input: &Input, _: usize) -> Result<Fields,()> {',
'    PARSES.fetch_add(1,Relaxed); Ok(Fields { page:1,text:input.text.into(),extra:input.extra.into(),width:100.0,height:100.0 })',
'}',
'fn replace_page_with(_: &Snapshot, _: usize, _: &str, _: &str, _: f64, _: f64) -> Result<Vec<()>,()> { Ok(vec![]) }',
'#[derive(Default)] struct OutputBundle;',
'struct ImportJob { replace:bool }',
'impl ImportJob { fn new(_: usize, _: impl AsRef<str>, _: impl AsRef<str>, replace:bool)->Self { Self { replace } } }',
'enum Job { Import(ImportJob), Extract { groups: Vec<(usize,String)>, current: Option<()>, files: OutputBundle } }',
'struct Work { tool:&\'static str, job:Option<Job> }',
'impl Work { fn step(&mut self, snapshot: &Snapshot, payload: &Input) -> Result<ArtifactCommandWorkStep,()> {',init,
'Ok(ArtifactCommandWorkStep::Progress) } }',
'fn verify(action: &\'static str, text: &\'static str, extra: &\'static str, turns: usize, kind: &str, parses: usize) -> bool {',
'    PARSES.store(0,Relaxed); let mut work=Work{tool:action,job:None}; let snapshot=Snapshot{pages:vec![(),(),()]};',
'    let input=Input { text,extra }; let mut blank=false;',
'    for _ in 0..turns { blank |= matches!(work.step(&snapshot,&input).unwrap(),ArtifactCommandWorkStep::Complete(_)); }',
'    let obtained=match work.job { Some(Job::Import(job)) if job.replace => "replace", Some(Job::Import(_)) => "insert", Some(Job::Extract{ref groups,..}) => { assert_eq!(groups.len(),2); "extract" }, None if blank=>"blank", None=>panic!("job missing") };',
'    assert_eq!(obtained,kind); let count=PARSES.load(Relaxed); println!("{action} parsed {count} time(s) across {turns} turns"); count==parses',
'}',
'fn main() { let mut success=true;',
...fixture.map(row => 'success &= verify(' + [row.action,row.text,row.extra,row.turns,row.kind,row.parses].map(value => JSON.stringify(value)).join(",") + ');'),
'if !success { std::process::exit(1); } }',
].join("\n");
const output = path.join(__dirname, "🗑️generated");
const sourcePath = path.join(output, "pdf-authoring-first-turn-check.rs");
const binary = path.join(output, process.platform === "win32" ? "pdf-authoring-first-turn-check.exe" : "pdf-authoring-first-turn-check");
fs.writeFileSync(sourcePath, runtime);
const run = (exe,args) => spawnSync(exe,args,{stdio:"inherit"}).status;
assert.equal(run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",sourcePath,"-o",binary]),0);
assert.equal(run(binary,[]),mode === "--before" ? 1 : 0);
console.log("Extracted authoring initialization and SQLite matched", fixture.length, "routes.");
