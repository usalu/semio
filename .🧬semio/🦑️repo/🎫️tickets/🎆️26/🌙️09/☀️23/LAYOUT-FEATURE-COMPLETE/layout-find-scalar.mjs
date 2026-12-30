/** 🧾️ Compares linear scalar matching with JavaScript's Unicode regular-expression engine. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔎️find-text";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/scalar-find.json"), "utf8"));
const expand = value => typeof value === "string" ? value : value[0].repeat(value[1]) + value[2];
const cases = fixture.map(row => ({...row, text:expand(row.text), query:expand(row.query)}));
for (const row of cases) {
  const pattern = RegExp.escape(row.query);
  const wrapped = row.wholeWord ? "(?<![\\p{L}\\p{M}\\p{N}_])" + pattern + "(?![\\p{L}\\p{M}\\p{N}_])" : pattern + "(?![\\p{M}])";
  const actual = row.query === "" ? [] : [...row.text.matchAll(new RegExp(wrapped, row.matchCase ? "gu" : "giu"))].map(hit => [[...row.text.slice(0, hit.index)].length, [...hit[0]].length]);
  assert.deepEqual(actual, row.hits, row.name);
}
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const owners = ["fold", "combining", "word", "matches"];
const functions = owners.map(name => {
  const body = source.match(new RegExp("^(?:pub )?fn " + name + "\\b[\\s\\S]*?^\\}", "mu"))?.[0];
  assert.ok(body, name);
  return body;
}).join("\n")
  .replace("haystack[at..end] == needle[..]", "equal_slice(&haystack[at..end], &needle)")
  .replaceAll("needle[matched] != value", "!equal(needle[matched], value)")
  .replaceAll("needle[matched] == value", "equal(needle[matched], value)");
const generated = fileURLToPath(new URL("./🗑️generated/layout-find-scalar", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "scalar-find.exe" : "scalar-find");
writeFileSync(rust, [
"use std::sync::atomic::{AtomicUsize, Ordering};",
"static COMPARISONS: AtomicUsize = AtomicUsize::new(0);",
"fn equal(left: char, right: char) -> bool { COMPARISONS.fetch_add(1, Ordering::Relaxed); left == right }",
"fn equal_slice(left: &[char], right: &[char]) -> bool { left.iter().zip(right).all(|(&left, &right)| equal(left, right)) }",
functions,
"fn main() { for (text, query, match_case, whole_word) in [",
cases.map(row => "(" + [JSON.stringify(row.text), JSON.stringify(row.query), row.matchCase, row.wholeWord].join(",") + ")").join(",\n"),
"] { COMPARISONS.store(0, Ordering::Relaxed); println!(\"{:?}\\t{}\", matches(text, query, match_case, whole_word), COMPARISONS.load(Ordering::Relaxed)); } }",
].join("\n"));
execFileSync("rustc", ["--edition=2024", "-O", "-Awarnings", rust, "-o", binary]);
const observed = execFileSync(binary, {encoding:"utf8"}).trim().split(/\r?\n/u);
for (const [at, row] of cases.entries()) {
  const [hits, comparisons] = observed[at].split("\t");
  assert.deepEqual(JSON.parse(hits.replaceAll("(", "[").replaceAll(")", "]")), row.hits, row.name);
  if (row.maxComparisons) {
    console.log(JSON.stringify({case:row.name, comparisons:Number(comparisons), budget:row.maxComparisons}));
    assert.ok(Number(comparisons) > 0 && Number(comparisons) <= row.maxComparisons, row.name);
  }
}
console.log(JSON.stringify({cases:cases.length}));
