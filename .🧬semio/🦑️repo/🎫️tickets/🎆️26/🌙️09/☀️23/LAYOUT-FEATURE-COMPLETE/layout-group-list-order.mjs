/** 🌳️ Compares the Artifact explorer's Rust traversal with recursive SQLite and counts model reads. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact";
const fixture = JSON.parse(readFileSync(join(root, "🧪️tests/🔬️unit/groups-order.json"), "utf8"));
const source = readFileSync(join(root, "🦀️.rs"), "utf8");
const start = source.indexOf("struct GroupRow");
const end = source.indexOf("/// ✏️ One group", start);
assert.ok(start >= 0 && end > start);
const sql = new Database(":memory:");
try {
  sql.exec("CREATE TABLE model(id TEXT PRIMARY KEY, parent TEXT, authored INTEGER NOT NULL)");
  for (const [at, group] of fixture.groups.entries()) sql.query("INSERT INTO model VALUES (?, ?, ?)").run(group.id, group.parent, at + 1);
  const rows = sql.query(`WITH RECURSIVE tree(id, authored, depth, path) AS (
    SELECT id, authored, 0, printf('%08d', authored) FROM model WHERE parent IS NULL
    UNION ALL SELECT m.id, m.authored, tree.depth + 1, tree.path || '/' || printf('%08d', m.authored)
    FROM model m JOIN tree ON m.parent = tree.id
  ) SELECT id, authored, depth FROM tree ORDER BY path`).all();
  assert.deepEqual(rows.map(({ id, authored, depth }) => [id, authored, depth]), fixture.order);
} finally { sql.close(); }

const directory = mkdtempSync(fileURLToPath(new URL("./🗑️generated/layout-group-order-", import.meta.url)));
try {
  const rust = join(directory, "order.rs");
  const binary = join(directory, process.platform === "win32" ? "order.exe" : "order");
  const groups = fixture.groups.map(({ id, parent }) => `FrameGroup { id: ${JSON.stringify(id)}.into(), parent_id: ${parent === null ? "None" : `Some(${JSON.stringify(parent)}.into())`} }`).join(",");
  writeFileSync(rust, `
use std::{cell::Cell, collections::HashMap, ops::Index};
struct FrameGroup { id: String, parent_id: Option<String> }
struct Groups { items: Vec<FrameGroup>, reads: Cell<usize> }
struct Page { groups: Groups }
impl Groups {
 fn new(items: Vec<FrameGroup>) -> Self { Self { items, reads: Cell::new(0) } }
 fn len(&self) -> usize { self.items.len() }
 fn iter(&self) -> impl DoubleEndedIterator<Item = &FrameGroup> + ExactSizeIterator {
  self.items.iter().inspect(|_| self.reads.set(self.reads.get() + 1))
 }
}
impl Index<usize> for Groups {
 type Output = FrameGroup;
 fn index(&self, index: usize) -> &FrameGroup {
  self.reads.set(self.reads.get() + 1);
  &self.items[index]
 }
}
${source.slice(start, end)}
fn main() {
 let nested = Page { groups: Groups::new(vec![${groups}]) };
 for row in group_rows(&nested) { println!("{}\\t{}\\t{}", row.group.id, row.number, row.depth); }
 let wide = Page { groups: Groups::new((0..=${fixture.wideRoots - 1}).map(|at| FrameGroup { id: at.to_string(), parent_id: None }).collect()) };
 let rows = group_rows(&wide);
 assert_eq!(rows.len(), ${fixture.wideRoots});
 println!("reads:{}", wide.groups.reads.get());
}`);
  const toolchain = /^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync("rust-toolchain.toml", "utf8"))?.[1];
  assert.ok(toolchain);
  execFileSync("repo", ["tools", "exec", "--light", "--language=en", "rustup", "--", "run", toolchain, "rustc", "--edition=2021", "-A", "dead_code", "-A", "unused_imports", rust, "-o", binary], { stdio: "inherit" });
  const rows = execFileSync(binary, [], { encoding: "utf8" }).trim().split("\n");
  const reads = Number(rows.pop().split(":")[1]);
  assert.deepEqual(rows.map(row => { const [id, number, depth] = row.split("\t"); return [id, Number(number), Number(depth)]; }), fixture.order);
  assert.ok(reads <= 2 * fixture.wideRoots, `Expected at most two model reads per group, saw ${reads}`);
  console.log(`Matched SQLite order and projected ${fixture.wideRoots} groups from ${reads} model reads`);
} finally { rmSync(directory, { recursive: true, force: true }); }
