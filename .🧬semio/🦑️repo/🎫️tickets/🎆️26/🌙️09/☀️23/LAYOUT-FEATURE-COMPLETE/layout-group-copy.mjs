/** 🧾️ Compares grouped clipboard and duplicate selection with recursive SQLite membership. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧺️groups";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/group-copy.json"), "utf8"));
const wide = 192;
const ids = Array.from({length:wide}, (_, index) => String(index).padStart(3, "0"));
const stress = {
  name:"wide grouped page", groups:ids.map(id => ["g"+id, null, [id]]), frames:ids,
  copies:ids.map(id => [id, "copy"+id]), expected:ids.map(id => ["g"+id, ["copy"+id]]),
};
const cases = [...fixture, stress];
const sql = new Database(":memory:");
try {
  sql.run("CREATE TABLE groups (ord INT, id TEXT, parent TEXT, members TEXT); CREATE TABLE frames (ord INT, id TEXT); CREATE TABLE copies (id TEXT PRIMARY KEY, placed TEXT)");
  const query = sql.query("WITH RECURSIVE tree(root, child, distance) AS (SELECT id, id, 0 FROM groups UNION ALL SELECT tree.root, groups.id, tree.distance + 1 FROM tree JOIN groups ON groups.parent = tree.child), placed AS (SELECT tree.root AS id, frames.ord, copies.placed FROM tree JOIN groups ON groups.id = tree.child, json_each(groups.members) AS member JOIN frames ON frames.id = member.value LEFT JOIN copies ON copies.id = frames.id), complete AS (SELECT id FROM placed GROUP BY id HAVING count(*) = count(placed)) SELECT groups.id, placed.placed FROM complete JOIN groups USING (id) JOIN placed USING (id) ORDER BY (SELECT max(distance) FROM tree WHERE child=groups.id) DESC, groups.ord, placed.ord");
  for (const row of cases) {
    sql.run("DELETE FROM groups; DELETE FROM frames; DELETE FROM copies");
    row.groups.forEach(([id,parent,members], at) => sql.query("INSERT INTO groups VALUES (?,?,?,?)").run(at,id,parent,JSON.stringify(members)));
    row.frames.forEach((id,at) => sql.query("INSERT INTO frames VALUES (?,?)").run(at,id));
    row.copies.forEach(([id,placed]) => sql.query("INSERT OR IGNORE INTO copies VALUES (?,?)").run(id,placed));
    const groups = new Map();
    for (const {id, placed} of query.all()) {
      if (!groups.has(id)) groups.set(id, []);
      groups.get(id).push(placed);
    }
    assert.deepEqual([...groups.entries()], row.expected, row.name);
  }
} finally { sql.close(); }
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const owners = ["group", "direct_group", "is_within", "holds_frame", "copied_groups"];
const functions = owners.map(name => {
  const match = source.match(new RegExp("^pub fn " + name + "\\b[\\s\\S]*?^\\}", "mu"));
  assert.ok(match, name);
  return match[0];
}).join("\n");
const generated = fileURLToPath(new URL("./🗑️generated/layout-group-copy", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "group-copy.exe" : "group-copy");
const string = value => JSON.stringify(value);
const rows = cases.map(row => {
  const frames = row.frames.map(id => "Frame(" + string(id) + ".into())");
  const groups = row.groups.map(([id,parent,ids]) => "FrameGroup { id: " + string(id) + ".into(), parent_id: " + (parent === null ? "None" : "Some(" + string(parent) + ".into())") + ", frame_ids: vec![" + ids.map(id => string(id) + ".into()").join(",") + "] }");
  const copies = row.copies.map(([id,placed]) => "(" + string(id) + ".into()," + string(placed) + ".into())");
  return "(vec![" + groups.join(",") + "],vec![" + frames.join(",") + "],vec![" + copies.join(",") + "])";
});
writeFileSync(rust, [
"use std::{collections::{HashSet, HashMap}, sync::atomic::{AtomicUsize, Ordering}};",
"static FRAME_READS: AtomicUsize = AtomicUsize::new(0);",
"pub struct Frame(String); impl Frame { pub fn id(&self) -> &str { FRAME_READS.fetch_add(1, Ordering::Relaxed); &self.0 } }",
"pub struct FrameGroup { id: String, parent_id: Option<String>, frame_ids: Vec<String> }",
functions,
"fn main() { for (groups, frames, copies) in [",
rows.join(",\n"),
"] { FRAME_READS.store(0, Ordering::Relaxed);",
"let selected = copied_groups(&groups, &frames, &copies);",
"let out = selected.iter().map(|(group, ids)| format!(\"{}:{}\",group.id,ids.join(\",\"))).collect::<Vec<_>>().join(\";\");",
"println!(\"{}\\t{}\", out, FRAME_READS.load(Ordering::Relaxed)); } }"
].join("\n"));
execFileSync("rustc", ["--edition=2024", "-O", "-Awarnings", rust, "-o", binary]);
const observed = execFileSync(binary, {encoding:"utf8"}).trimEnd().split(/\r?\n/u);
for (const [at, row] of cases.entries()) {
  const [results, reads] = observed[at].split("\t");
  assert.equal(results, row.expected.map(([id, members]) => id+":"+members.join(",")).join(";"), row.name);
  if (row === stress) {
    console.log(JSON.stringify({ cases:cases.length, groups:wide, frameReads:Number(reads) }));
    assert.ok(Number(reads) <= wide*2, row.name);
  }
}
