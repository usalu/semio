/** 🧾️ Compares Layout duplicate scheduling with SQLite's ordered dependency and rank queries. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/👯️duplicate-selection";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/thread-schedule.json"), "utf8"));
const wide = 192;
const stress = { name:"long continuous story", next:Array.from({length:wide}, (_, index) => index+1 === wide ? null : index+1), schedule:Array.from({length:wide}, (_, index) => [wide-index-1,0]) };
const cases = [...fixture, stress];
const sql = new Database(":memory:");
try {
  sql.run("CREATE TABLE frame (id INTEGER PRIMARY KEY, next INTEGER, page INTEGER, created INTEGER DEFAULT 0)");
  const next = sql.query("SELECT a.id FROM frame a WHERE a.created = 0 AND NOT EXISTS (SELECT 1 FROM frame b WHERE b.id = a.next AND b.created = 0) ORDER BY a.id LIMIT 1");
  const fallback = sql.query("SELECT min(id) AS id FROM frame WHERE created = 0");
  const earlier = sql.query("SELECT count(*) AS rank FROM frame WHERE created = 1 AND id < ? AND page = ?");
  for (const row of cases) {
    sql.run("DELETE FROM frame");
    row.next.forEach((destination, index) => sql.query("INSERT INTO frame (id, next, page) VALUES (?,?,?)").run(index,destination,row.page?.[index] ?? 0));
    const actual = row.next.map(() => {
      const {id} = next.get() ?? fallback.get();
      const rank = earlier.get(id, row.page?.[id] ?? 0).rank;
      sql.query("UPDATE frame SET created=1 WHERE id=?").run(id);
      return [id,rank];
    });
    assert.deepEqual(actual, row.schedule, row.name);
  }
} finally { sql.close(); }
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const newBody = source.match(/^fn copy_schedule\b[\s\S]*?^\}/mu)?.[0];
const multiPage = newBody?.includes("[(usize, usize, &Frame)]");
const previous = source.match(/^[ ]+while !pending\.is_empty\(\) \{\n\s*let waits[\s\S]*?\n\s*let index = page\.frames\.len\(\) \+ \(source_position - at\);/mu)?.[0];
assert.ok(newBody || previous);
const oldBody = [
  "fn copy_schedule(frames: &[&Frame]) -> Vec<(usize, usize)> {",
  "let mut pending: Vec<_> = frames.iter().copied().enumerate().collect();",
  "let page = Page{frames:Vec::new()}; let mut schedule = Vec::new();",
  previous,
  "schedule.push((source_position,index)); } schedule }",
].join("\n");
const generated = fileURLToPath(new URL("./🗑️generated/layout-duplicate-schedule", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "schedule.exe" : "schedule");
writeFileSync(rust, [
"use std::{collections::{BTreeSet, HashMap}, sync::atomic::{AtomicUsize, Ordering}};",
"static FRAME_READS: AtomicUsize = AtomicUsize::new(0);",
"enum Frame { Text { id: String, thread_next: Option<String> }, Rect { id: String } }",
"impl Frame { fn id(&self) -> &str { FRAME_READS.fetch_add(1, Ordering::Relaxed); match self { Self::Text { id, .. } | Self::Rect { id } => id } } }",
"struct Page { frames: Vec<Frame> }",
newBody ?? oldBody,
"fn main() { for (threads, pages) in [",
cases.map(row => "(vec![" + row.next.map(id => id === null ? "None" : "Some("+id+")").join(",") + "],vec![" + (row.page ?? row.next.map(() => 0)).join(",") + "])").join(",\n"),
"] { let frames: Vec<_> = threads.into_iter().enumerate().map(|(id, next): (usize, Option<usize>)| Frame::Text { id: id.to_string(), thread_next: next.map(|id| id.to_string()) }).collect();",
"FRAME_READS.store(0, Ordering::Relaxed);",
multiPage ? "let mut start = 0; let mut last_page = 0; let input: Vec<_> = frames.iter().zip(pages).enumerate().map(|(index, (frame, page)): (usize, (_, usize))| { if index == 0 || page != last_page { start = index; last_page = page; } (page, index - start, frame) }).collect(); let schedule = copy_schedule(&input);" : "let _: Vec<usize> = pages; let schedule = copy_schedule(&frames.iter().collect::<Vec<_>>());",
"println!(\"{:?}\\t{}\",schedule,FRAME_READS.load(Ordering::Relaxed)); } }"
].join("\n"));
execFileSync("rustc", ["--edition=2024", "-O", "-Awarnings", rust, "-o", binary]);
const observed = execFileSync(binary, {encoding:"utf8"}).trim().split(/\r?\n/u);
for (const [at, row] of cases.entries()) {
  const [results, reads] = observed[at].split("\t");
  assert.deepEqual(JSON.parse(results.replaceAll("(", "[").replaceAll(")", "]")), row.schedule, row.name);
  if (row === stress) {
    console.log(JSON.stringify({ cases:cases.length, frames:wide, frameReads:Number(reads) }));
    assert.ok(Number(reads) <= wide*2, row.name);
  }
}

if (process.argv.includes("--paint-order")) {
  const [results] = observed[0].split("\t");
  console.log(JSON.stringify({paintSchedule:JSON.parse(results.replaceAll("(", "[").replaceAll(")", "]"))}));
}
