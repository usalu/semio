/** 🧾️ Compares ordered missing-glyph notices with SQLite and counts authored story lookups. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🚩️text-fit";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/uncovered.json"), "utf8"));
const database = new Database(":memory:");
try {
  database.run("CREATE TABLE cluster (position INTEGER PRIMARY KEY, page INT, frame TEXT, story TEXT, body TEXT)");
  const insert = database.query("INSERT INTO cluster VALUES (?, ?, ?, ?, ?)");
  fixture.clusters.forEach((row, position) => insert.run(position, ...row));
  const rows = database.query(`WITH first_place AS (SELECT story, min(position) AS position FROM cluster GROUP BY story)
    SELECT cluster.page, cluster.frame, cluster.story FROM cluster JOIN first_place USING (story, position) ORDER BY position`).all();
  database.run("CREATE TABLE character (story TEXT, character TEXT, position INTEGER, PRIMARY KEY (story, character))");
  const characterDatabase = database.query("INSERT OR IGNORE INTO character VALUES (?, ?, ?)");
  let position = 0;
  for (const [, , story, cluster] of fixture.clusters) {
    for (const scalar of cluster) characterDatabase.run(story, scalar, position++);
  }
  const characters = database.query(`SELECT group_concat(character, '') AS body FROM
    (SELECT character FROM character WHERE story=? ORDER BY position LIMIT ?)`);
  assert.deepEqual(rows.map(({page, frame, story}) => [page, frame, story, characters.get(story, fixture.maximum).body]), fixture.expected);
} finally {
  database.close();
}

const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const note = source.match(/^fn note_uncovered[\s\S]*?^\}/mu)?.[0];
assert.ok(note);
const index = note.includes("index.get(story_id)");
const counted = index
  ? note.replace("index.get(story_id)", "{ LOOKUPS.fetch_add(1, Ordering::Relaxed); index.get(story_id) }")
  : note.replace("finding.story_id == story_id", "{ LOOKUPS.fetch_add(1, Ordering::Relaxed); finding.story_id == story_id }");
assert.notEqual(note, counted);

function rustString(value) { return JSON.stringify(value); }
const generated = fileURLToPath(new URL("./🗑️generated/text-fit-uncovered", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "uncovered.exe" : "uncovered");
const call = index ? "&mut found, &mut index" : "&mut found";
writeFileSync(rust, `
use std::{collections::HashMap, sync::atomic::{AtomicUsize, Ordering}};
static LOOKUPS: AtomicUsize = AtomicUsize::new(0);
const UNCOVERED_CHARACTERS: usize = ${fixture.maximum};
struct UncoveredText { page_index: usize, frame_id: String, story_id: String, characters: String }
${counted}
fn main() {
    let mut found = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for (page, frame, story, cluster) in [
        ${fixture.clusters.map(([page, ...rest]) => `(${page}, ${rest.map(rustString).join(", ")})`).join(", ")}
    ] { note_uncovered(${call}, page, frame, story, cluster); }
    for finding in &found {
        println!("{}\\t{}\\t{}\\t{}", finding.page_index, finding.frame_id, finding.story_id, finding.characters);
    }
    found.clear();
    index.clear();
    LOOKUPS.store(0, Ordering::Relaxed);
    for pass in 0..2 {
        for at in 0..${fixture.scale} { note_uncovered(${call}, pass, "frame", &format!("story-{at}"), "猫"); }
    }
    assert_eq!(found.len(), ${fixture.scale});
    assert!(found.iter().all(|finding| finding.page_index == 0 && finding.characters == "猫"));
    println!("{}", LOOKUPS.load(Ordering::Relaxed));
}
`);
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const lines = execFileSync(binary, { encoding: "utf8" }).trim().split(/\r?\n/u);
const lookups = Number(lines.pop());
assert.deepEqual(lines.map(line => {
  const [page, ...rest] = line.split("\t");
  return [Number(page), ...rest];
}), fixture.expected);
assert.equal(lookups, fixture.scale * 2);
console.log(JSON.stringify({ stories: fixture.scale, clusters: fixture.scale * 2, lookups }));
