/** 🧾️ Compares selection entry with a recursive SQLite query over group membership. */
import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {Database} from "bun:sqlite";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧺️selection-scope";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🔬️unit/entered-groups.json"), "utf8"));
const wide = 192;
const frames = Array.from({length:wide}, (_, i) => "f" + i);
const cases = [fixture, {frames,groups:frames.map((frame, i) => ["g"+i,i === 0 ? null : "g"+(i-1),[frame]]),
  cases:[[[frames.at(-1)],"g190"], [frames.slice(1),"g0"], [frames,null]]}];
const sql = new Database(":memory:");
const entered = sql.query(`
WITH RECURSIVE groups AS (
  SELECT key AS paint, json_extract(value,'$[0]') AS id, json_extract(value,'$[1]') AS parent, json_extract(value,'$[2]') AS frames FROM json_each(?1)
), membership(group_id,frame) AS (
  SELECT groups.id, frame.value FROM groups, json_each(groups.frames) frame
  UNION
  SELECT groups.parent, membership.frame FROM membership JOIN groups ON membership.group_id=groups.id WHERE groups.parent IS NOT NULL
), selected(frame) AS (SELECT DISTINCT value FROM json_each(?2))
SELECT groups.id FROM groups JOIN membership ON membership.group_id=groups.id
WHERE (SELECT count(*) FROM selected)>0
GROUP BY groups.id
HAVING count(*) FILTER (WHERE membership.frame IN selected)=(SELECT count(*) FROM selected)
   AND count(*) FILTER (WHERE membership.frame IN (SELECT value FROM json_each(?3)) AND membership.frame NOT IN selected)>0
ORDER BY count(*) FILTER (WHERE membership.frame IN (SELECT value FROM json_each(?3))), groups.paint LIMIT 1
`);
for (const row of cases) for(const [ids, expected] of row.cases) {
  const found = entered.get(JSON.stringify(row.groups), JSON.stringify(ids), JSON.stringify(row.frames));
  assert.equal(found?.id ?? null, expected, JSON.stringify(ids));
}
sql.close();

const source = readFileSync("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧺️groups/🦀️.rs", "utf8");
const body = source.match(/^pub fn entered_group\b[\s\S]*?^\}/mu)?.[0];
assert.ok(body);
const generated = fileURLToPath(new URL("./🗑️generated/layout-entered-groups", import.meta.url));
mkdirSync(generated, {recursive:true});
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "entered-groups.exe" : "entered-groups");
const strings = values => values.map(id => JSON.stringify(id) + ".into()").join(",");
writeFileSync(rust, `use std::{collections::{HashMap, HashSet}, sync::atomic::{AtomicUsize, Ordering}};
static READS: AtomicUsize = AtomicUsize::new(0);
struct Frame(String);
impl Frame { fn id(&self) -> &str { READS.fetch_add(1, Ordering::Relaxed); &self.0 } }
struct FrameGroup { id: String, parent_id: Option<String>, frame_ids: Vec<String> }
pub struct Page { frames: Vec<Frame>, groups: Vec<FrameGroup> }
fn holds_frame(groups: &[FrameGroup], ancestor: &str, id: &str) -> bool {
    let mut group = groups.iter().find(|g| g.frame_ids.iter().any(|f| f == id));
    while let Some(current) = group {
        if current.id == ancestor { return true; }
        group = current.parent_id.as_ref().and_then(|p| groups.iter().find(|g| &g.id == p));
    }
    false
}
fn group_members(page: &Page, group_id: &str) -> Vec<String> {
    page.frames.iter().filter(|frame| holds_frame(&page.groups, group_id, frame.id())).map(|frame| frame.0.clone()).collect()
}
${body}
fn main() {
${cases.map(row => `{
    let page = Page {
      frames: vec![${row.frames.map(id => "Frame("+JSON.stringify(id)+".into())").join(",")}],
      groups: vec![${row.groups.map(([id,parent,members]) => `FrameGroup {id:${JSON.stringify(id)}.into(),parent_id:${parent === null ? "None" : "Some("+JSON.stringify(parent)+".into())"},frame_ids:vec![${strings(members)}]}`).join(",")}],
    };
    for (selected, expected) in [${row.cases.map(([ids, expected]) => `(vec![${strings(ids)}],${JSON.stringify(expected??"")})`).join(",")}] {
        READS.store(0, Ordering::Relaxed);
        assert_eq!(entered_group(&page, &selected).unwrap_or_default(), expected);
        println!("{}", READS.load(Ordering::Relaxed));
    }
}`).join("\n")}
}
`);
execFileSync("rustc", ["--edition=2024","-O","-Awarnings",rust,"-o",binary]);
const reads = execFileSync(binary, {encoding:"utf8"}).trim().split(/\r?\n/u).map(Number);
const wideReads = reads.slice(-3);
console.log(JSON.stringify({cases:reads.length, frames:wide, wideReads}));
assert.ok(wideReads.every(count => count <= wide), "group entry should read each frame at most once");
