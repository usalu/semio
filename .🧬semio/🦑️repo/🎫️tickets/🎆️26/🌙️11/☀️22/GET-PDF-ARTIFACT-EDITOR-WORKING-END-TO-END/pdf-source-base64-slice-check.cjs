const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const { DatabaseSync } = require("node:sqlite");
const [page, mode] = process.argv.slice(2);
const source = fs.readFileSync(path.join(page, "✍️authoring/🦀️.rs"), "utf8");
const arm = source.match(/^        let encoded = self\.payload\.split_once.+;$/m)[0];
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "pdf-source-base64-slice-fixtures.json"), "utf8"));
const db = new DatabaseSync(":memory:");
const query = db.prepare("SELECT trim(CASE WHEN instr(?, 'base64,') = 0 THEN ? ELSE substr(?, instr(?, 'base64,') + 7) END, char(32,9,10,13)) AS encoded");
for (const row of fixture) {
  assert.equal(query.get(row.wire, row.wire, row.wire, row.wire).encoded, row.encoded);
  if (row.encoded) assert.equal(Buffer.from(row.encoded,"base64").toString("utf8"), "%PDF-1.7", row.name);
}
const quoted = value => JSON.stringify(value);
const runtime = [
"use std::alloc::{GlobalAlloc, Layout, System};",
"use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};",
"static TOTAL: AtomicUsize = AtomicUsize::new(0);",
"struct Allocator; #[global_allocator] static ALLOCATOR: Allocator = Allocator;",
"unsafe impl GlobalAlloc for Allocator {",
"    unsafe fn alloc(&self, layout: Layout) -> *mut u8 { TOTAL.fetch_add(layout.size(), Relaxed); unsafe { System.alloc(layout) } }",
"    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe { System.dealloc(ptr, layout) } }",
"}",
"struct SourceJob { payload: String }",
"impl SourceJob { fn scan(&self, expected: &[u8]) -> usize {",
"    let start = TOTAL.load(Relaxed);",
arm,
"    assert_eq!(encoded.as_bytes(), expected);",
"    let hold = std::hint::black_box(encoded); let used = TOTAL.load(Relaxed) - start; drop(hold); used",
"} }",
"fn main() {",
...fixture.map(row => 'let input = SourceJob{payload:' + quoted(row.wire) + '.into()}; let _=input.scan(' + quoted(row.encoded) + '.as_bytes());'),
'let encoded = "A".repeat(262_144); let source = SourceJob { payload: format!("data:application/pdf;base64, {encoded} ") };',
"let requested = source.scan(encoded.as_bytes());",
'println!("Encoded slice requested {requested} bytes"); if requested != 0 { std::process::exit(1); }',
"}"
].join("\n");
const output = path.join(__dirname, "🗑️generated");
const sourcePath = path.join(output, "pdf-source-base64-slice-check.rs");
const binary = path.join(output, process.platform === "win32" ? "pdf-source-base64-slice-check.exe" : "pdf-source-base64-slice-check");
fs.writeFileSync(sourcePath, runtime);
const run = (exe,args) => spawnSync(exe,args,{stdio:"inherit"}).status;
assert.equal(run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",sourcePath,"-o",binary]),0);
assert.equal(run(binary,[]),mode === "--before" ? 1 : 0);
console.log("Rust extraction, SQLite data slicing and Node base64 agree across", fixture.length, "cases.");
