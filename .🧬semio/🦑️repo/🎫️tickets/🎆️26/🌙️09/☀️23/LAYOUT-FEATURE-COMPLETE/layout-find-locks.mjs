/** 🧾️ Compares Find replacement protection with a SQLite aggregation of effective placement locks. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔎️find-text";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/replacement-locks.json"), "utf8"));
const sql = new Database(":memory:");
try {
  const vote = sql.query("SELECT min(state) AS blocked FROM (SELECT coalesce(?1, ?2) OR ?3 AS state UNION ALL SELECT ?4 WHERE ?4 IS NOT NULL)");
  for (const row of fixture) {
    const blocked = vote.get(row.override === null ? null : Number(row.override), Number(row.parentFrame), Number(row.parentLayer), row.local === null ? null : Number(row.local)).blocked;
    assert.equal(Boolean(blocked), row.locked, row.name);
  }
} finally { sql.close(); }
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const owners = ["story_locks", "locked"];
const functions = owners.map(name => source.match(new RegExp("^fn " + name + "\\b[\\s\\S]*?^\\}", "mu"))?.[0] ?? "").join("\n");
assert.match(functions, /fn locked/u);
const generated = fileURLToPath(new URL("./🗑️generated/layout-find-locks", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "locks.exe" : "locks");
const opt = value => value == null ? "None" : "Some(" + value + ")";
writeFileSync(rust, [
"use std::collections::HashMap;",
"enum Frame { Text { story_id: String, layer: String, blocked: bool }, Rect }",
"impl Frame { fn locked(&self) -> bool { matches!(self, Self::Text { blocked: true, .. }) }",
"fn layer_id(&self) -> &str { match self { Self::Text { layer, .. } => layer, Self::Rect => \"\" } } }",
"struct Page { frames: Vec<Frame>, parent: Frame, parent_lock: bool, over: Option<bool> }",
"struct LayoutSnapshot { pages: Vec<Page> }",
"mod semio_s_artifact_layout_layout_model { use super::*;",
"pub fn frame_edits_blocked(doc: &LayoutSnapshot, page: &Page, frame: &Frame) -> bool { frame.locked() || layer_locked(doc, page, frame.layer_id()) }",
"pub fn layer_locked(_: &LayoutSnapshot, page: &Page, layer: &str) -> bool { layer == \"parent\" && page.parent_lock }",
"}",
"use semio_s_artifact_layout_layout_model::layer_locked;",
"fn text_frames<'a>(doc: &'a LayoutSnapshot, id: &str) -> impl Iterator<Item=(&'a Page, &'a Frame, bool)> { doc.pages.iter().flat_map(|page| page.frames.iter().map(move |frame| (page, frame, true)).chain([(page, &page.parent, false)])).filter(|(_, frame, _)| matches!(frame, Frame::Text { story_id, .. } if story_id == id)).collect::<Vec<_>>().into_iter() }",
"struct Resolved<'a> { frame: &'a Frame, over: Option<bool> }",
"impl Resolved<'_> { fn locked(&self) -> bool { self.over.unwrap_or_else(|| self.frame.locked()) } }",
"fn resolve_page_sources<'a>(_: &'a LayoutSnapshot, page: &'a Page, _: Option<()>, _: impl Fn(&str, &()) -> bool) -> Vec<Resolved<'a>> { page.frames.iter().map(|frame| Resolved { frame, over: None }).chain([Resolved { frame: &page.parent, over: page.over }]).collect() }",
functions,
"fn main() { for (parent, layer, over, local) in [",
fixture.map(row => "(" + [row.parentFrame, row.parentLayer, opt(row.override), opt(row.local)].join(",") + ")").join(",\n"),
"] { let text = |layer: &str, blocked| Frame::Text { story_id: \"text\".into(), layer: layer.into(), blocked };",
"let doc = LayoutSnapshot { pages: vec![Page { frames: local.map(|locked| text(\"local\", locked)).into_iter().collect(), parent: text(\"parent\", parent), parent_lock: layer, over }] };",
"println!(\"{}\", locked(&doc, \"text\")); } }"
].join("\n"));
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const observed = execFileSync(binary, {encoding:"utf8"}).trim().split(/\r?\n/u);
for (const [at, row] of fixture.entries()) assert.equal(observed[at], String(row.locked), row.name);
console.log(JSON.stringify({ cases: fixture.length, protected: observed.filter(value => value === "true").length }));
