/** 🧾️ Compares authored find candidate selection with the committed frame-placement order in SQLite. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔎️find-text";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/placed-find.json"), "utf8"));
const sql = new Database(":memory:");
try {
  sql.run("CREATE TABLE story (ord INTEGER, name TEXT); CREATE TABLE page (parent TEXT, frames TEXT); CREATE TABLE parent (ord INTEGER, id TEXT, frames TEXT)");
  fixture.stories.forEach((name, at) => sql.query("INSERT INTO story VALUES (?, ?)").run(at, name));
  fixture.pages.forEach(([parent, frames]) => sql.query("INSERT INTO page VALUES (?, ?)").run(parent, JSON.stringify(frames)));
  fixture.parents.forEach(([id, frames], at) => sql.query("INSERT INTO parent VALUES (?, ?, ?)").run(at, id, JSON.stringify(frames)));
  const placed = sql.query(`WITH visible AS (
    SELECT value AS story FROM page, json_each(page.frames)
    UNION
    SELECT value FROM parent, json_each(parent.frames)
    WHERE parent.ord = (SELECT min(first.ord) FROM parent first WHERE first.id = parent.id)
    AND EXISTS (SELECT 1 FROM page WHERE page.parent = parent.id)
  ) SELECT name FROM story JOIN visible ON visible.story = story.name ORDER BY ord`).all();
  assert.deepEqual(placed.map(row => row.name), fixture.expected);
} finally { sql.close(); }
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const index = source.match(/^fn placed_story_ids[\s\S]*?^\}/mu)?.[0];
const hits = source.match(/^fn hits_over[\s\S]*?^\}/mu)?.[0];
assert.ok(hits);
const rustString = value => JSON.stringify(value);
const frames = ids => `vec![${ids.map(id => `Frame::Text { story_id: ${rustString(id)}.into() }`).join(", ")}]`;
const generated = fileURLToPath(new URL("./🗑️generated/layout-find-placement", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "placed-find.exe" : "placed-find");
writeFileSync(rust, `
use std::{collections::HashSet, sync::atomic::{AtomicUsize, Ordering}};
static PLACEMENT_SEARCHES: AtomicUsize = AtomicUsize::new(0);
enum Frame { Text { story_id: String }, Rect }
struct Story { id: String, content: String }
struct Page { parent_page_id: Option<String>, frames: Vec<Frame> }
struct ParentPage { id: String, frames: Vec<Frame> }
struct LayoutSnapshot { stories: Vec<Story>, pages: Vec<Page>, parent_pages: Vec<ParentPage> }
struct LayoutFindState { query: String, match_case: bool, whole_word: bool }
fn place_of(document: &LayoutSnapshot, story_id: &str) -> Option<()> {
    PLACEMENT_SEARCHES.fetch_add(1, Ordering::Relaxed);
    document.pages.iter().flat_map(|page| {
        let parent = page.parent_page_id.as_ref().and_then(|id| document.parent_pages.iter().find(|row| row.id == *id));
        page.frames.iter().chain(parent.into_iter().flat_map(|row| row.frames.iter()))
    }).any(|frame| matches!(frame, Frame::Text {story_id: placed} if placed == story_id)).then_some(())
}
fn matches(text: &str, query: &str, _: bool, _: bool) -> Vec<(usize, usize)> {
    text.match_indices(query).map(|(at, matched)| (at, matched.len())).collect()
}
${index ?? ""}
${hits}
fn main() {
    let doc = LayoutSnapshot {
        stories: [${fixture.stories.map(rustString).join(", ")}].map(|id| Story { id: id.into(), content: "q".into() }).into(),
        pages: vec![${fixture.pages.map(([parent, ids]) => `Page { parent_page_id: ${parent === null ? "None" : `Some(${rustString(parent)}.into())`}, frames: ${frames(ids)} }`).join(", ")}],
        parent_pages: vec![${fixture.parents.map(([id, ids]) => `ParentPage { id: ${rustString(id)}.into(), frames: ${frames(ids)} }`).join(", ")}],
    };
    let state = LayoutFindState { query: "q".into(), match_case: true, whole_word: false };
    let remapped = String::from("q q");
    for (story, at, length) in hits_over(&doc, &state, |index| (index == 2).then(|| ${index ? "remapped.as_str()" : "remapped.clone()"})) {
        println!("{}\\t{}\\t{}", doc.stories[story].id, at, length);
    }
    println!("{}", PLACEMENT_SEARCHES.load(Ordering::Relaxed));
}
`);
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const observed = execFileSync(binary, {encoding:"utf8"}).trim().split(/\r?\n/u);
const searches = Number(observed.pop());
assert.deepEqual(observed, fixture.expected.flatMap(name => name === "Echo" ? [`${name}\t0\t1`, `${name}\t2\t1`] : [`${name}\t0\t1`]));
assert.equal(searches, 0);
console.log(JSON.stringify({placedStories: fixture.expected.length, statusHits: observed.length, placementSearches: searches}));
