const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const [page, mode] = process.argv.slice(2);
const compare = path.join(page, "🔭️view/🆚️compare");
const fixture = path.join(page, "../../🧪️tests/🧫️fixtures/🆚️compare/report-bounds.json");
const cases = JSON.parse(fs.readFileSync(fixture, "utf8"));
const validate = new (require("ajv"))().compile(JSON.parse(fs.readFileSync(path.join(compare, "🧬️report.json"), "utf8")));
for (const row of cases) {
  if (row.repeatChanges) row.value.changes = Array(row.repeatChanges).fill(row.value.changes[0]);
  assert.equal(Boolean(validate(row.value) && (row.value.active === null || row.value.active < row.value.changes.length)), row.valid, row.name);
}
console.log("Ajv validated", cases.length, "comparison report vectors");

const text = fs.readFileSync(path.join(compare, "🦀️.rs"), "utf8");
const decoder = text.match(/    pub fn decode\(text: &str\) -> Option<Self> \{[\s\S]+?\n    \}/)[0];
const diff = fs.readFileSync(path.join(compare, "🧮️diff/🦀️.rs"), "utf8");
const names = (text + "\n" + diff).match(/^(?:pub(?:\(crate\))? )?const (?:MAXIMUM_EXCERPT|MAXIMUM_CHANGES|MAXIMUM_OBJECTS|KINDS):.+$/gm).map(line => line.replace(/^pub\(crate\) /u, "")).join("\n");
const rsString = text => 'r###"' + text + '"###';
function value(item) {
  if (item === null) return "Value::Null";
  if (typeof item === "string") return "Value::Text(" + rsString(item) + ".into())";
  if (typeof item === "number") return !Number.isInteger(item) || item < 0 ? "Value::Other" : "Value::Number(" + item + ")";
  if (Array.isArray(item)) return "Value::Array(vec![" + item.map(value).join(",") + "])";
  return "Value::Object(vec![" + Object.entries(item).map(([key, data]) => "(" + rsString(key) + "," + value(data) + ")").join(",") + "])";
}
const ownerCases = JSON.parse(fs.readFileSync(path.join(__dirname, "compare-publication-fixtures.json"), "utf8"));
const ownerMethod = text.match(/    pub fn belongs_to\([\s\S]+?\n    \}/)[0];
const viewWork = fs.readFileSync(path.join(page, "../🫧️transient/🧵️work/🦀️.rs"), "utf8");
const reader = viewWork.match(/^fn current_comparison\([\s\S]+?\n\}/m)[0].replaceAll("page::", "");
const rows = JSON.parse(fs.readFileSync(path.join(__dirname, "compare-report-row-action-fixtures.json"), "utf8"));
const owner = ownerCases[0].offered.source;
const token = rows[0].token;
const actionToken = text.match(/    pub fn action_token\([\s\S]+?\n    \}/)[0];
const arm = viewWork.match(/                ViewIntent::GoToChange\(_\) => \{\n([\s\S]+?)\n                \}/)[1].replace("return forwarded(Vec::new());", "return false;");
const rowGuard = "struct HeldReport { comparison: String }\nfn row_is_current(current: &HeldReport, index_source: Option<DocumentIndexSource<'_>>, value: &Value) -> bool {\n" + arm + "\ntrue\n}";
const db = new (require("node:sqlite").DatabaseSync)(":memory:");
const expectedRow = db.prepare("SELECT coalesce(? = ? COLLATE BINARY, 0) AS ok");
for (const row of rows) assert.equal(Boolean(expectedRow.get(row.token, row.other).ok), row.accepted, row.name);
const liveRow = "Some(DocumentIndexSource{instance:" + owner.instance + ",document:" + rsString(owner.document) + ",revision:[" + owner.revision + "]})";
const rowChecks = rows.map((row, i) => "let current=HeldReport{comparison:" + JSON.stringify(String(i + cases.length + ownerCases.length)) + ".into()}; assert_eq!(row_is_current(&current," + liveRow + ",&" + value({extra:row.other}) + ")," + row.accepted + "," + rsString(row.name) + ");").join("\n");
const catalog = cases.map(row=>row.value).concat(ownerCases.map(row=>({...row.offered.report,source:{...row.offered.source,actionToken:token}})), rows.map(row=>({changes:[],omitted:0,active:null,source:{...owner,actionToken:row.token}})))
  .map((item, i) => String(i) + " => Ok(" + value(item) + "),").join("\n");
const ownerChecks = ownerCases.map((row, i) => {
  const live = row.live
    ? "Some(DocumentIndexSource{instance:" + row.live.instance + ",document:" + rsString(row.live.document) + ",revision:[" + row.live.revision + "]})"
    : "None";
  return "assert_eq!(current_comparison(\"" + (i + cases.length) + "\"," + live + ").is_some()," + row.accept + "," + rsString(row.name) + ");";
}).join("\n");
const checks = cases.map((row, i) => "let valid = CompareReport::decode(\"" + i + "\").is_some(); if valid != " + String(row.valid) + " { eprintln!(\"{}\", " + rsString(row.name) + "); failures += 1; }").join("\n");
const runtime = [
'#![allow(dead_code)]',
'use std::ops::Index;',
'enum Value { Null, Number(u64), Text(String), Array(Vec<Value>), Object(Vec<(&\'static str, Value)>), Other }',
'impl Value {',
'    fn as_u64(&self) -> Option<u64> { if let Self::Number(value) = self { Some(*value) } else { None } }',
'    fn as_str(&self) -> Option<&str> { if let Self::Text(value) = self { Some(value) } else { None } }',
'    fn as_array(&self) -> Option<&Vec<Self>> { if let Self::Array(value) = self { Some(value) } else { None } }',
'    fn is_null(&self) -> bool { matches!(self, Self::Null) }',
'    fn get(&self, key: &str) -> Option<&Self> { if let Self::Object(values) = self { values.iter().find(|(name, _)| *name == key).map(|(_, value)| value) } else { None } }',
'}',
'impl Index<&str> for Value { type Output = Self; fn index(&self, key: &str) -> &Self { self.get(key).unwrap_or(&Value::Null) } }',
'impl PartialEq<&str> for Value { fn eq(&self, other: &&str) -> bool { self.as_str() == Some(*other) } }',
'mod serde_json { use super::Value; pub fn from_str(s: &str) -> Result<Value, ()> { match s.parse::<usize>().map_err(|_| ())? {',
catalog, '_ => Err(()), } } }',
'#[derive(Clone,Copy)] enum DifferenceKind { Inserted, Deleted, Changed, PageAdded, PageRemoved }',
'struct Difference { kind: DifferenceKind, earlier_page: Option<usize>, page: Option<usize>, navigation_page: Option<usize>, before: String, after: String, objects: Vec<String> }',
'struct CompareReportSource { instance: u32, document: String, revision: [u8; 32], action_token: String }',
'struct CompareReport { changes: Vec<Difference>, omitted: usize, active: Option<usize>, source: Option<CompareReportSource> }',
names, 'impl CompareReport {', decoder, ownerMethod, actionToken, '}',
'struct DocumentIndexSource<' + "\x27a" + '> { instance: u32, document: &' + "\x27a" + ' str, revision: [u8;32] }', reader, rowGuard,
'fn main() { let mut failures = 0;',
checks, ownerChecks, rowChecks, 'if failures != 0 { std::process::exit(1); } println!("Exact decoder matched all admission vectors"); }',
].join("\n");
const dir = path.join(__dirname, "🗑️generated");
const source = path.join(dir, "comparison-report-decoder.rs");
const binary = path.join(dir, process.platform === "win32" ? "comparison-report-decoder.exe" : "comparison-report-decoder");
fs.writeFileSync(source, runtime);
const run = (args, executable = "repo") => spawnSync(executable, args, { stdio: "inherit" }).status;
assert.equal(run(["run", "nightly-2026-07-20", "rustc", "--edition=2021", source, "-o", binary], "rustup"), 0);
const result = run([], binary);
if (mode === "--before") assert.equal(result, 1);
else assert.equal(result, 0);
