import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";

const [source, fixture, generated] = process.argv.slice(2);
const { pageSets } = JSON.parse(readFileSync(fixture, "utf8"));
const db = new DatabaseSync(":memory:");
const reference = db.prepare(`
  WITH RECURSIVE seq(page) AS (SELECT 0 UNION ALL SELECT page+1 FROM seq WHERE page<511)
  SELECT page FROM seq WHERE (page >= ? AND page < ?) OR (page >= ? AND page < ?) ORDER BY page
`);
const rust = [];
for (const { name, single, from, to, also, expected } of pageSets) {
  const limits = single === undefined ? [from, to] : typeof single === "number" ? [single, single + 1] : [512, 512];
  const wanted = expected.flatMap(([low, high]) => Array.from({ length: high - low }, (_, offset) => low + offset));
  assert.deepEqual(reference.all(...limits, ...(also ?? [0, 0])).map(row => row.page), wanted, name);
  const primary = single === undefined ? `PageSet::range(${from}, ${to})` : `PageSet::single(${typeof single === "number" ? single : "usize::MAX"})`;
  const plan = also ? `${primary}.union(PageSet::range(${also[0]}, ${also[1]}))` : primary;
  rust.push(`check(${JSON.stringify(name)}, ${plan}, &[${wanted.join(", ")}]);`);
}
db.close();
console.log(`SQLite agreed with ${pageSets.length} portable page-set cases`);
const original = readFileSync(source, "utf8");
const first = original.indexOf("#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]");
const last = original.indexOf("/// 📄️ Reads", first);
assert.ok(first > 0 && last > first, "PageSet source definition");
writeFileSync(generated, `const MAX_LAYOUT_EXPORT_PAGES: usize = 512;
const PAGE_SET_WORDS: usize = MAX_LAYOUT_EXPORT_PAGES.div_ceil(64);
${original.slice(first, last)}
fn check(name: &str, pages: PageSet, expected: &[usize]) {
    assert_eq!(pages.count(), expected.len(), "{name}");
    for (ordinal, &index) in expected.iter().enumerate() {
        assert_eq!(pages.nth(ordinal), Some(index), "{name}");
        assert!(pages.contains(index), "{name}");
    }
    assert_eq!(pages.nth(expected.len()), None, "{name}");
    assert_eq!(pages.nth(usize::MAX), None, "{name}");
}
fn main() {
    ${rust.join("\n    ")}
}
`);
