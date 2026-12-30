/** 🧾️ Compares Layout selection scans with SQLite's stable membership query. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧺️selection-scope";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🔬️unit/selected-page-order.json"), "utf8"));
const wide = 192;
const ids = Array.from({length:wide}, (_, index) => "frame" + index);
const stress = {name:"many selected frames",pages:[ids],selected:ids.slice().reverse(),expected:[[0,ids]]};
const cases = [...fixture, stress];
const sql = new Database(":memory:");
try {
  const members = sql.query("SELECT cast(page.key AS INTEGER) AS page, frame.value AS id FROM json_each(?1) page, json_each(page.value) frame WHERE frame.value IN (SELECT value FROM json_each(?2)) ORDER BY page.key, frame.key");
  for (const row of cases) {
    const groups = new Map();
    for (const {page,id} of members.all(JSON.stringify(row.pages),JSON.stringify(row.selected))) {
      if (!groups.has(page)) groups.set(page, []);
      groups.get(page).push(id);
    }
    assert.deepEqual([...groups.entries()], row.expected, row.name);
  }
} finally { sql.close(); }
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const body = source.match(/^pub fn selected_by_page\b[\s\S]*?^\}/mu)?.[0];
assert.ok(body);
const generated = fileURLToPath(new URL("./🗑️generated/layout-selected-pages", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "selected-pages.exe" : "selected-pages");
const strings = values => values.map(id => JSON.stringify(id) + ".into()").join(",");
writeFileSync(rust, [
"use std::{collections::HashSet, sync::atomic::{AtomicUsize, Ordering}};",
"static FRAME_READS: AtomicUsize = AtomicUsize::new(0);",
"pub struct Frame(String); impl Frame { pub fn id(&self) -> &str { FRAME_READS.fetch_add(1, Ordering::Relaxed); &self.0 } }",
"pub struct Page { id: usize, frames: Vec<Frame> }",
"pub struct LayoutSnapshot { pages: Vec<Page> }",
"#[derive(Debug)] pub struct Fault; struct Missing; static SELECTION_REQUIRED: Missing = Missing; impl Missing { fn fault(&self)->Fault { Fault } }",
body,
"fn main() { for (pages, ids) in [",
cases.map(row => "(vec![" + row.pages.map((id, at) => "Page { id: "+at+",frames: vec![" + id.map(name => "Frame("+JSON.stringify(name)+".into())").join(",") + "] }").join(",") + "],vec!["+strings(row.selected)+"])").join(",\n"),
"] { let doc=LayoutSnapshot { pages }; FRAME_READS.store(0, Ordering::Relaxed);",
"let selected=selected_by_page(&doc,&ids).unwrap_or_default(); let reads=FRAME_READS.load(Ordering::Relaxed);",
"let out=selected.iter().map(|(page,frames)| format!(\"{}:{}\",page.id,frames.iter().map(|frame|frame.0.as_str()).collect::<Vec<_>>().join(\",\"))).collect::<Vec<_>>().join(\";\");",
"println!(\"{}\\t{}\",out,reads); } }"
].join("\n"));
execFileSync("rustc", ["--edition=2024", "-O", "-Awarnings", rust, "-o", binary]);
const observed = execFileSync(binary, {encoding:"utf8"}).trimEnd().split(/\r?\n/u);
for (const [at, row] of cases.entries()) {
  const [results, reads] = observed[at].split("\t");
  assert.equal(results, row.expected.map(([page,members]) => page+":"+members.join(",")).join(";"), row.name);
  if (row === stress) {
    console.log(JSON.stringify({ cases:cases.length, frames:wide, frameReads:Number(reads) }));
    assert.equal(Number(reads), wide, row.name);
  }
}
