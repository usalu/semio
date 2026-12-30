const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const { diffArrays } = require("diff");
const [page, mode] = process.argv.slice(2);
const source = fs.readFileSync(path.join(page, "🔭️view/🆚️compare/🧮️diff/🦀️.rs"), "utf8");
const fixture = path.join(page, "../../🧪️tests/🧫️fixtures/🆚️compare/one-sided-words.json");
const cases = JSON.parse(fs.readFileSync(fixture, "utf8"));
const quote = value => 'r###"' + value + '"###';
for (const row of cases) {
  const hunks = diffArrays(row.before, row.after);
  const changes = hunks.filter(hunk => hunk.added || hunk.removed);
  if (!row.expected) { assert.equal(changes.length, 0); continue; }
  assert.equal(changes.length, 1, row.name);
  const change = changes[0];
  const prefix = hunks[0] === change ? 0 : hunks[0].count;
  assert.equal(change.value.join(" "), row.expected.before || row.expected.after, row.name);
  assert.equal(change.added ? "Inserted" : "Deleted", row.expected.kind, row.name);
  assert.equal(row.after.length === 0 ? null : "p0:t" + (change.added ? prefix : Math.max(prefix - 1, 0)), row.expected.object, row.name);
}
const quoteWords = row => "&[" + row.map(quote).join(",") + "]";
const checks = cases.map(row => {
  const result = 'changes(' + quoteWords(row.before) + ',' + quoteWords(row.after) + ')';
  if (!row.expected) return 'assert!(' + result + '.0.is_empty());';
  const expected = row.expected;
  const object = expected.object === null ? "None" : "Some(" + quote(expected.object) + ")";
  return 'let (report, omitted)=' + result + '; assert_eq!(omitted, 0); assert_eq!(report.len(), 1); let row=&report[0];'
    + 'assert_eq!((row.kind, row.before.as_str(), row.after.as_str(), row.objects.first().map(String::as_str)),(DifferenceKind::' + expected.kind + ',' + quote(expected.before) + ',' + quote(expected.after) + ',' + object + '), ' + quote(row.name) + ');';
}).join("\n");
const runtime = [
source,
'use std::alloc::{GlobalAlloc, Layout, System};',
'use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};',
'static REQUESTED: AtomicUsize = AtomicUsize::new(0);',
'struct Allocator;',
'#[global_allocator] static ALLOCATOR: Allocator = Allocator;',
'unsafe impl GlobalAlloc for Allocator {',
'    unsafe fn alloc(&self, layout: Layout) -> *mut u8 { REQUESTED.fetch_add(layout.size(), Relaxed); unsafe { System.alloc(layout) } }',
'    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 { REQUESTED.fetch_add(layout.size(), Relaxed); unsafe { System.alloc_zeroed(layout) } }',
'    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 { REQUESTED.fetch_add(size, Relaxed); unsafe { System.realloc(ptr, layout, size) } }',
'    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe { System.dealloc(ptr, layout) } }',
'}',
'fn words(values: &[&str]) -> Vec<Word> { values.iter().enumerate().map(|(index, text)| Word { text: (*text).to_owned(), object: format!("p0:t{index}") }).collect() }',
'fn changes(early: &[&str], current: &[&str]) -> (Vec<Difference>,usize) {',
'    let mut changes=Vec::new(); let mut omitted=0;',
'    compare_words(&words(early), &words(current), 0, 0, &mut changes, &mut omitted); (changes, omitted)',
'}',
'fn main() {', checks,
'let small = words(&["start","end"]);',
'let wide_tokens = ["start"].into_iter().chain(std::iter::repeat_n("word",4096)).chain(["end"]).collect::<Vec<_>>();',
'let wide = words(&wide_tokens);',
'let mut allocation_failure = false;',
'for (earlier, current, expected) in [(&small, &wide, DifferenceKind::Inserted), (&wide, &small, DifferenceKind::Deleted)] {',
'    let mut differences=Vec::new(); let mut omitted=0; let initial=REQUESTED.load(Relaxed);',
'    compare_words(earlier, current, 0, 0, &mut differences, &mut omitted);',
'    let requested=REQUESTED.load(Relaxed) - initial;',
'    assert_eq!(differences.len(),1); assert_eq!(omitted,0); assert_eq!(differences[0].kind, expected);',
'    let result=&differences[0]; assert_eq!(result.before.chars().chain(result.after.chars()).count(),121);',
'    println!("{expected:?}: {requested} allocated bytes"); allocation_failure |= requested > 4096;',
'}',
'if allocation_failure { std::process::exit(1); }',
'}',
].join("\n");
const out = path.join(__dirname, "🗑️generated");
const file = path.join(out, "comparison-one-sided.rs");
const binary = path.join(out, process.platform === "win32" ? "comparison-one-sided.exe" : "comparison-one-sided");
fs.writeFileSync(file, runtime);
const run = (executable, args) => spawnSync(executable, args, { stdio: "inherit" }).status;
assert.equal(run("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", file, "-o", binary]), 0);
assert.equal(run(binary, []), mode === "--before" ? 1 : 0);
console.log("Actual Rust and jsdiff matched", cases.length, "single-span vectors");