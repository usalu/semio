const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const { DatabaseSync } = require("node:sqlite");
const [page] = process.argv.slice(2);
const program = fs.readFileSync(path.join(page, "../🫧️transient/🧵️work/🦀️.rs"), "utf8");
const branch = program.match(/^            if action == "commit-text-edit" \{[\s\S]+?\n            \}/m)[0];
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "inline-text-commit-cases.json"), "utf8"));
const db = new DatabaseSync(":memory:");
const query = db.prepare("SELECT CASE WHEN ? = ? AND ? IS NOT NULL AND typeof(?) = 'text' AND ? != ? THEN 1 ELSE 0 END AS publish");
const quoted = value => 'r###"' + value + '"###';
for (const row of cases) {
  const valid = query.get(row.editing, row.object, row.stored, row.input, row.stored, row.input).publish === 1;
  assert.deepEqual(valid ? [3, row.object, row.input] : null, row.expected, row.name);
}
const checks = cases.map(row => {
  const stored = row.stored === null ? "None" : "Some(" + quoted(row.stored) + ")";
  const input = row.input === null ? "Slot::Null" : typeof row.input === "string" ? "Slot::Text(" + quoted(row.input) + ")" : "Slot::Number";
  const expected = row.expected === null ? "vec![]" : "vec![(3," + quoted(row.object) + ".to_owned()," + quoted(row.input) + ".to_owned())]";
  return "assert_eq!(commit(\"commit-text-edit\", State { editing: " + quoted(row.editing) + " }, Value(Slot::Text(" + quoted(row.object) + ")," + input + "), " + stored + ").unwrap(), " + expected + ", " + quoted(row.name) + ");";
}).join("\n");
const runtime = [
'#[macro_export] macro_rules! json { ({ "page": $p:expr, "object": $o:expr, "text": $t:expr }) => { ($p, $o.to_owned(), $t.to_owned()) } }',
'mod serde_json { pub use crate::json; }',
'mod semio_framework_value { pub type DslValue = (usize, String, String); }',
'enum Slot { Null, Number, Text(&\'static str) }',
'impl Slot { fn as_str(&self) -> Option<&str> { if let Self::Text(text)=self { Some(*text) } else { None } } }',
'struct Value(Slot, Slot);',
'impl std::ops::Index<&str> for Value { type Output = Slot; fn index(&self, key: &str) -> &Slot { if key == "object" { &self.0 } else { &self.1 } } }',
'mod page { pub const WINDOW_KIND_ID: &str = "page"; pub struct Found { pub text: String, pub page: usize }',
'pub fn find_object(value: &Option<&str>, _: &str) -> Option<Found> { value.map(|text| Found { text: text.to_owned(), page: 2 }) }',
'pub fn page_number(page: usize) -> usize { page + 1 } }',
'struct State { editing: &\'static str }',
'type Effect = semio_framework_value::DslValue;',
'const PAGE_EDIT_REQUEST: usize = 0;',
'fn window_action(_: usize, _: &str, action: &str, args: Effect) -> Effect { assert_eq!(action,"set-text"); args }',
'fn forwarded(effects: Vec<Effect>) -> Result<Vec<Effect>, ()> { Ok(effects) }',
'fn commit(action: &str, current: State, value: Value, page_model: Option<&str>) -> Result<Vec<Effect>, ()> { let mut effects=Vec::new();',
branch, 'Ok(effects) }',
'fn main() {', checks, '}',
].join("\n");
const out = path.join(__dirname, "🗑️generated");
const file = path.join(out, "inline-text-commit.rs");
const binary = path.join(out, process.platform === "win32" ? "inline-text-commit.exe" : "inline-text-commit");
fs.writeFileSync(file, runtime);
const run = (executable, args) => spawnSync(executable, args, { stdio: "inherit" }).status;
assert.equal(run("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", file, "-o", binary]), 0);
assert.equal(run(binary, []), 0);
console.log("Exact commit branch and SQLite agree on", cases.length, "cases");