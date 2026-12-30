/** 🧾️ Compares effective preflight bounds with SQLite and measures copying of borrowed frame payloads. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🚦️preflight";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🔬️unit/borrowed-placements.json"), "utf8"));
const database = new Database(":memory:");
try {
  database.run("CREATE TABLE placement (ordinal INT, name TEXT, source_visible INT, source_width INT, effective_visible INT, effective_width INT)");
  const insert = database.query("INSERT INTO placement VALUES (?, ?, ?, ?, ?, ?)");
  fixture.placements.forEach(([name, visible, width, override, target], ordinal) =>
    insert.run(ordinal, name, Number(visible), width, override === null ? null : Number(override), target));
  const result = database.query(`SELECT name, coalesce(effective_width, source_width) AS width FROM placement
    WHERE coalesce(effective_visible, source_visible) ORDER BY ordinal`).all();
  assert.deepEqual(result.map(({name, width}) => [name, width]), fixture.expected);
} finally {
  database.close();
}
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const opening = source.match(/let resolved = semio_s_artifact_layout_layout_model::(resolve_page(?:_sources)?)\(doc, page[^;]+;/u)?.[0];
const traversal = source.match(/for entry in resolved \{\n\s*let frame = [^;]+;\n\s*if ![^ ]+\(\) \{\n\s*continue;\n\s*\}/u)?.[0];
const bounds = source.match(/let bounds = (?:frame|entry)\.bounds\(\);/u)?.[0];
assert.ok(opening && traversal && bounds);
const job = source.match(/^fn job_issues[\s\S]*?^\}/mu)?.[0];
assert.ok(job);
if (opening.includes("resolve_page_sources")) {
  assert.match(job, /let bounds = entry\.bounds\(\)/u);
  assert.match(source, /job_issues\(&mut issues, &links, &entry,/u);
}
const generated = fileURLToPath(new URL("./🗑️generated/borrowed-placements", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "borrowed-placements.exe" : "borrowed-placements");
const entries = fixture.placements.map(([name, visible, width, override, target]) =>
  `(${JSON.stringify(name)}, ${visible}, ${width}, ${override === null ? "None" : `Some(${override})`}, ${target === null ? "None" : `Some(${target})`})`);
writeFileSync(rust, `
use std::sync::atomic::{AtomicUsize, Ordering};
static COPIED: AtomicUsize = AtomicUsize::new(0);
struct Frame { name: &'static str, shown: bool, width: u32, payload: String }
impl Frame {
    fn visible(&self) -> bool { self.shown }
    fn bounds(&self) -> u32 { self.width }
}
impl Clone for Frame {
    fn clone(&self) -> Self {
        COPIED.fetch_add(self.payload.len(), Ordering::Relaxed);
        Self { name: self.name, shown: self.shown, width: self.width, payload: self.payload.clone() }
    }
}
struct Entry<F> { frame: F, shown: Option<bool>, width: Option<u32> }
impl Entry<&Frame> {
    fn visible(&self) -> bool { self.shown.unwrap_or(self.frame.shown) }
    fn bounds(&self) -> u32 { self.width.unwrap_or(self.frame.width) }
}
mod semio_s_artifact_layout_layout_model {
    use super::*;
    pub fn resolve_page(_: &(), page: &[(Frame, Option<bool>, Option<u32>)]) -> Vec<Entry<Frame>> {
        page.iter().map(|(frame, shown, width)| {
            let mut frame = frame.clone();
            frame.shown = shown.unwrap_or(frame.shown);
            frame.width = width.unwrap_or(frame.width);
            Entry { frame, shown: None, width: None }
        }).collect()
    }
    pub fn resolve_page_sources<'a>(_: &(), page: &'a [(Frame, Option<bool>, Option<u32>)], _: Option<()>, _: impl Fn(&str, &u32) -> bool) -> Vec<Entry<&'a Frame>> {
        page.iter().map(|(frame, shown, width)| Entry { frame, shown: *shown, width: *width }).collect()
    }
}
fn main() {
    let owned = [${entries.join(", ")}].map(|(name, shown, width, shown_override, width_override)| {
        (Frame { name, shown, width, payload: "A".repeat(${fixture.payloadBytes}) }, shown_override, width_override)
    });
    let (doc, page) = (&(), owned.as_slice());
    ${opening}
    ${traversal}
        ${bounds}
        println!("{}\\t{}", frame.name, bounds);
    }
    println!("{}", COPIED.load(Ordering::Relaxed));
}
`);
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const lines = execFileSync(binary, { encoding: "utf8" }).trim().split(/\r?\n/u);
const copied = Number(lines.pop());
assert.deepEqual(lines.map(line => {
  const [name, width] = line.split("\t");
  return [name, Number(width)];
}), fixture.expected);
assert.equal(copied, fixture.maxCopiedBytes);
console.log(JSON.stringify({ cases: fixture.placements.length, bytesPerFrame: fixture.payloadBytes, copiedFrameBytes: copied }));
