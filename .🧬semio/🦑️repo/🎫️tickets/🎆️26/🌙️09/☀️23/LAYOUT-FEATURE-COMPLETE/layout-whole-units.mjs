/** 🔲️ Checks group-aware marquee order and membership work against SQLite. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";

const root = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any";
const command = join(root, "✏️editor/🎮️commands/🧺️selection-scope");
const fixture = JSON.parse(readFileSync(join(command, "🧪️tests/🔬️unit/entered-groups.json"), "utf8"));
const sql = new Database(":memory:");
const query = sql.query(`
WITH RECURSIVE groups AS (
  SELECT value->>0 AS id, value->>1 AS parent, value->2 AS children FROM json_each(?1)
), roster AS (SELECT value AS frame, key AS paint FROM json_each(?2)),
  hits AS (SELECT value AS frame, key AS priority FROM json_each(?3)),
  frames AS (SELECT frame FROM roster UNION SELECT frame FROM hits),
  ancestry(frame, level, id, parent) AS (
  SELECT member.value, 0, groups.id, groups.parent FROM groups, json_each(groups.children) member
  UNION ALL
  SELECT chain.frame, chain.level+1, groups.id, groups.parent FROM ancestry chain JOIN groups ON groups.id=chain.parent
), units AS (
  SELECT frame, (SELECT id FROM ancestry chain WHERE chain.frame=frames.frame AND (?4 IS NULL OR parent=?4) ORDER BY level DESC LIMIT 1) AS chosen
  FROM frames
), expansions AS (
  SELECT hits.frame AS frame, priority, -1 AS paint FROM hits JOIN units USING(frame) WHERE chosen IS NULL
  UNION ALL
  SELECT roster.frame, hits.priority, roster.paint FROM hits JOIN units hit ON hit.frame=hits.frame
  JOIN units member ON member.chosen=hit.chosen JOIN roster ON roster.frame=member.frame
), ranked AS (
  SELECT *, row_number() OVER (PARTITION BY frame ORDER BY priority, paint) AS rank FROM expansions
)
SELECT frame FROM ranked WHERE rank=1 ORDER BY priority, paint
`);
for (const [container, hits, expected] of fixture.wholeUnits) {
  const values = query.all(JSON.stringify(fixture.groups), JSON.stringify(fixture.frames), JSON.stringify(hits), container);
  assert.deepEqual(values.map(row => row.frame), expected);
}
sql.close();

function rustFunctions(source, names) {
  return names.map(name => {
    const match = source.match(new RegExp("^pub fn " + name + "\\b[\\s\\S]*?^\\}", "mu"));
    assert.ok(match, name);
    return match[0];
  }).join("\n");
}

const model = readFileSync(join(root, "🧬️schema/🧺️groups/🦀️.rs"), "utf8");
const body = rustFunctions(model, ["group_members", "unit_of", "whole_units"])
  .replace("selected.contains(hit)", "{ PROBES.fetch_add(selected.len(), Ordering::Relaxed); selected.contains(hit) }")
  .replace("seen.contains(hit.as_str())", "{ PROBES.fetch_add(1, Ordering::Relaxed); seen.contains(hit.as_str()) }")
  .replaceAll("seen.insert(", "probe_insert(&mut seen, ");
const rust = fileURLToPath(new URL("./🗑️generated/layout-whole-units/fixture.rs", import.meta.url));
const binary = fileURLToPath(new URL("./🗑️generated/layout-whole-units/" + (process.platform === "win32" ? "witness.exe" : "witness"), import.meta.url));
mkdirSync(fileURLToPath(new URL("./🗑️generated/layout-whole-units", import.meta.url)), { recursive: true });
const strings = values => values.map(value => JSON.stringify(value) + ".to_owned()").join(",");
const nullable = value => value === null ? "None" : "Some(" + JSON.stringify(value) + ")";
writeFileSync(rust, `
use std::{collections::{HashSet, HashMap}, sync::atomic::{AtomicUsize, Ordering}};
static PROBES: AtomicUsize = AtomicUsize::new(0);
fn probe_insert<'a>(seen: &mut HashSet<&'a str>, id: &'a str) -> bool { PROBES.fetch_add(1, Ordering::Relaxed); seen.insert(id) }
pub struct Frame(String);
impl Frame { fn id(&self) -> &str { &self.0 } }
pub struct FrameGroup { id: String, parent_id: Option<String>, frame_ids: Vec<String> }
pub struct Page { frames: Vec<Frame>, groups: Vec<FrameGroup> }
${rustFunctions(model, ["group", "direct_group", "group_frame_ids", "outer_group"])}
${body}
fn main() {
    let page = Page {
      frames: vec![${fixture.frames.map(id => "Frame(" + strings([id]) + ")").join(",")}],
      groups: vec![${fixture.groups.map(([id,parent,members]) => `FrameGroup { id:${strings([id])},parent_id:${parent === null ? "None" : "Some(" + strings([parent]) + ")"},frame_ids:vec![${strings(members)}] }`).join(",")}],
    };
    ${fixture.wholeUnits.map(([container,hits,expected]) => `assert_eq!(whole_units(&page,&vec![${strings(hits)}],${nullable(container)}),Vec::<String>::from([${strings(expected)}]));`).join("\n")}
    let page = Page { frames: Vec::new(), groups: Vec::new() };
    let hits: Vec<_> = (0..4096).map(|id| id.to_string()).collect();
    PROBES.store(0, Ordering::Relaxed);
    assert_eq!(whole_units(&page, &hits, None), hits);
    println!("{}", PROBES.load(Ordering::Relaxed));
}
`);
execFileSync("rustc", ["--edition=2024", "-O", "-Awarnings", rust, "-o", binary]);
const probes = Number(execFileSync(binary, { encoding: "utf8" }).trim());
console.log(JSON.stringify({ cases: fixture.wholeUnits.length, stressHits: 4096, membershipProbes: probes }));
assert.ok(probes <= 8192, "for ungrouped frames the number of membership probes is linear");
