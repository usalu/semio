/** 🧾️ Compares Find fallback geometry with the page's ordered overrides in SQLite. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔎️find-text";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/inherited-find-area.json"), "utf8"));
const sql = new Database(":memory:");
try {
  const resolved = sql.query("SELECT coalesce((SELECT json_extract(value, '$[1]') FROM json_each(?1) WHERE json_extract(value, '$[0]') = 'frame' AND NOT ?2 ORDER BY key LIMIT 1), '[4,8,40,30]') AS bounds");
  for (const row of fixture) assert.deepEqual(JSON.parse(resolved.get(JSON.stringify(row.overrides), Number(row.local)).bounds), row.expected, row.name);
} finally { sql.close(); }
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const owners = ["text_frames", "place_of"];
const functions = owners.map(name => {
  const match = source.match(new RegExp("^(?:pub )?fn " + name + "\\b[\\s\\S]*?^\\}", "mu"));
  assert.ok(match, name);
  return match[0];
}).join("\n");
const generated = fileURLToPath(new URL("./🗑️generated/layout-find-area", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "find-area.exe" : "find-area");
const bounds = value => value === null ? "None" : "Some([" + value.map(n => n + ".0").join(",") + "])";
writeFileSync(rust, [
"use std::collections::HashSet;",
"enum Frame { Text { story_id: String, thread_next: Option<String> } }",
"impl Frame { fn id(&self) -> &str { \"frame\" } fn bounds(&self) -> &[f64;4] { &[4.0,8.0,40.0,30.0] } }",
"struct Page { id: String, parent_page_id: Option<String>, frames: Vec<Frame>, overrides: Vec<PageOverride> }",
"struct PageOverride { object_id: String, bounds: Option<[f64;4]> }",
"struct Parent { id: String, frames: Vec<Frame> }",
"struct LayoutSnapshot { pages: Vec<Page>, parent_pages: Vec<Parent> }",
"pub struct FindPlace { page_id: String, frame_id: String, area: [f64;4] }",
"fn frame_extent(bounds: &[f64;4]) -> [f64;4] { *bounds }",
functions,
"fn main() { for (local, overrides) in [",
fixture.map(row => "(" + row.local + ",vec![" + row.overrides.map(([id,area]) => "PageOverride{object_id:" + JSON.stringify(id) + ".into(), bounds:" + bounds(area) + "}").join(",") + "])").join(",\n"),
"] { let text = || Frame::Text { story_id: \"text\".into(), thread_next: None };",
"let doc = LayoutSnapshot { pages: vec![Page { id: \"P\".into(), parent_page_id: Some(\"owner\".into()), frames: local.then(text).into_iter().collect(), overrides }], parent_pages: vec![Parent { id: \"owner\".into(), frames: vec![text()] }] };",
"let place = place_of(&doc, \"text\").unwrap(); assert_eq!((place.page_id.as_str(),place.frame_id.as_str()),(\"P\",\"frame\")); println!(\"{:?}\",place.area); } }"
].join("\n"));
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const observed = execFileSync(binary, {encoding:"utf8"}).trim().split(/\r?\n/u);
for (const [at, row] of fixture.entries()) assert.deepEqual(JSON.parse(observed[at]), row.expected, row.name);
console.log(JSON.stringify({ cases: fixture.length }));
