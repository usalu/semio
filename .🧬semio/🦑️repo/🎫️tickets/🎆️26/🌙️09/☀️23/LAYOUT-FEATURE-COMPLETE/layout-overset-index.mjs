/** 🧾️ Compares the authored preflight membership check with indexed SQLite lookups. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🚦️preflight";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🔬️unit/overset-index.json"), "utf8"));
const database = new Database(":memory:");
try {
  database.run("CREATE TABLE overset (page INTEGER, frame TEXT, PRIMARY KEY (page, frame))");
  const put = database.query("INSERT OR IGNORE INTO overset VALUES (?, ?)");
  fixture.overset.forEach(row => put.run(...row));
  const has = database.query("SELECT EXISTS (SELECT 1 FROM overset WHERE page=? AND frame=?) AS present");
  assert.deepEqual(fixture.placed.map(row => Boolean(has.get(...row).present)), fixture.results);
  database.run("DELETE FROM overset");
  const { findings, placements, pages } = fixture.scale;
  database.transaction(() => {
    for (let at = 0; at < findings; at++) put.run(at % pages, `frame-${Math.floor(at / pages)}`);
  })();
  const result = database.query(`WITH RECURSIVE placements(at) AS (SELECT 0 UNION ALL SELECT at+1 FROM placements WHERE at+1 < ?1)
    SELECT count(*) AS findings FROM placements JOIN overset ON page=at % ?2 AND frame='frame-' || (at / ?2)`);
  assert.equal(result.get(placements, pages).findings, findings);
} finally {
  database.close();
}
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const helper = source.match(/^fn overset_index[\s\S]*?^\}/mu)?.[0];
const check = source.match(/if (overset\.(?:iter\(\)\.any|contains)\([^\n]*\)) \{/u)?.[1];
assert.ok(check);
const { findings, placements, pages } = fixture.scale;
const input = list => list.map(([page, id]) => `(${page}, ${JSON.stringify(id)})`).join(", ");
const generated = fileURLToPath(new URL("./🗑️generated/overset-index", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "overset-index.exe" : "overset-index");
writeFileSync(rust, `
use std::{cell::Cell, collections::HashSet};
struct OversetFrame { page_index: usize, frame_id: String }
struct Frame<'a> { name: &'a str, reads: &'a Cell<usize> }
impl Frame<'_> { fn id(&self) -> &str { self.reads.set(self.reads.get() + 1); self.name } }
${helper || ""}
fn main() {
    let findings = [${input(fixture.overset)}].map(|(page_index, id)| OversetFrame { page_index, frame_id: id.into() });
    let overset = ${helper ? "overset_index(&findings)" : "findings"};
    let reads = Cell::new(0);
    for (page_index, name) in [${input(fixture.placed)}] {
        let frame = Frame { name, reads: &reads };
        println!("{}", ${check});
    }
    println!("{}", reads.get());
    ${helper ? `
    let findings: Vec<_> = (0..${findings}).map(|at| OversetFrame { page_index: at % ${pages}, frame_id: format!("frame-{}", at / ${pages}) }).collect();
    let overset = overset_index(&findings);
    let names: Vec<_> = (0..${placements}).map(|at| format!("frame-{}", at / ${pages})).collect();
    reads.set(0);
    let matches = names.iter().enumerate().filter(|(at, name)| {
        let page_index = at % ${pages};
        let frame = Frame { name, reads: &reads };
        ${check}
    }).count();
    println!("{} {}", matches, reads.get());` : ""}
}
`);
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const lines = execFileSync(binary, { encoding: "utf8" }).trim().split(/\r?\n/u);
const scale = helper ? lines.pop().split(" ").map(Number) : undefined;
const reads = Number(lines.pop());
assert.deepEqual(lines.map(line => line === "true"), fixture.results);
assert.ok(reads <= fixture.placed.length, `Preflight read ${reads} frame identifiers for ${fixture.placed.length} placements`);
assert.deepEqual(scale, [findings, placements]);
console.log(JSON.stringify({ cases: fixture.placed.length, identifierReads: reads, findings, placements, stressIdentifierReads: scale[1] }));
