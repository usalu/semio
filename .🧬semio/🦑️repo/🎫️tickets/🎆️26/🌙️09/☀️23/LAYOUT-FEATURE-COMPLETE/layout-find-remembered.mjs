/** 🧾️ Compares authored remembered replace-all commands with the JavaScript regular-expression engine. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔎️find-text";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/remembered-replace.json"), "utf8"));
for (const row of fixture) {
  const pattern = RegExp.escape(row.query);
  const wrapped = row.wholeWord ? `(?<![\\p{L}\\p{M}\\p{N}_])${pattern}(?![\\p{L}\\p{M}\\p{N}_])` : pattern;
  const replacement = row.replacement ?? row.before;
  let changed = 0;
  const result = row.text.replace(new RegExp(wrapped, row.matchCase ? "gu" : "giu"), match => {
    if (match !== replacement) changed++;
    return replacement;
  });
  assert.deepEqual([result, changed], [row.result, row.edits], row.name);
}
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const owners = ["fold", "combining", "word", "matches", "remembered", "edit", "say", "replace_all"];
const functions = owners.map(name => {
  const body = source.match(new RegExp(`^(?:pub )?fn ${name}\\b[\\s\\S]*?^\\}`, "mu"))?.[0];
  assert.ok(body, name);
  return body;
}).join("\n");
const generated = fileURLToPath(new URL("./🗑️generated/layout-find-remembered", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "remembered.exe" : "remembered");
const option = value => value == null ? "None" : `Some(${JSON.stringify(value)})`;
writeFileSync(rust, `
#[derive(Default, Clone)]
struct LayoutFindState { query: String, replacement: String, story_id: String, match_case: bool, whole_word: bool, at: u32, length: u32 }
struct Fault;
struct Missing;
static FIND_QUERY_REQUIRED: Missing = Missing;
impl Missing { fn fault(&self) -> Fault { Fault } }
struct FindRequest<'a> { query: Option<&'a str>, replacement: Option<&'a str>, match_case: Option<bool>, whole_word: Option<bool> }
struct TextStory { id: String, content: String }
struct LayoutSnapshot { stories: Vec<TextStory> }
#[derive(Clone, Copy)]
enum Locale { En, De }
struct EditStory { id: String, offset: usize, delete: usize, insert: String }
enum LayoutMutation { EditStory(EditStory) }
struct FindStep { mutations: Vec<LayoutMutation>, state: LayoutFindState, target: Option<()>, probe: Option<()>, notice: String }
fn story_locks(_: &LayoutSnapshot, _: impl Fn(&str) -> bool) -> std::collections::HashMap<&str, bool> { std::collections::HashMap::new() }

${functions}

fn main() {
    for (text, query, previous, replacement, match_case, whole_word) in [
        ${fixture.map(row => `(${JSON.stringify(row.text)}, ${JSON.stringify(row.query)}, ${JSON.stringify(row.before)}, ${option(row.replacement)}, ${option(row.matchCase)}, ${option(row.wholeWord)})`).join(", ")}
    ] {
        let doc = LayoutSnapshot { stories: vec![TextStory { id: "one".into(), content: text.into() }] };
        let request = FindRequest { query: None, replacement, match_case, whole_word };
        let stored = LayoutFindState { query: query.into(), replacement: previous.into(), ..LayoutFindState::default() };
        let state = remembered(request, Some(&stored)).ok().expect("remembered query");
        let step = replace_all(&doc, state, Locale::En);
        let mut result: Vec<char> = text.chars().collect();
        let count = step.mutations.len();
        for LayoutMutation::EditStory(edit) in step.mutations {
            result.splice(edit.offset..edit.offset + edit.delete, edit.insert.chars());
        }
        println!("{}\\t{}\\t{}", result.into_iter().collect::<String>(), count, step.notice);
    }
}
`);
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const observed = execFileSync(binary, {encoding:"utf8"}).trimEnd().split(/\r?\n/u);
for (const [at, row] of fixture.entries()) {
  const [result, count, notice] = observed[at].split("\t");
  const quantity = row.edits === 1 ? "match" : "matches";
  assert.deepEqual([result, Number(count), notice], [row.result, row.edits, `Replaced ${row.edits} ${quantity}.`], row.name);
}
console.log(JSON.stringify({ cases: fixture.length, verifiedEdits: fixture.reduce((sum, row) => sum + row.edits, 0) }));
