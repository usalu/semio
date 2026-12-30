const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { DatabaseSync } = require("node:sqlite");

const root = process.argv[2];
const read = file => fs.readFileSync(path.join(root, file), "utf8");
const { textSelection: cases } = JSON.parse(read("🧪️tests/🔬️unit/🧪️view-controls.json"));
const db = new DatabaseSync(":memory:");
db.exec("CREATE TABLE bindings(id TEXT PRIMARY KEY, command TEXT UNIQUE, editor_only INT, en TEXT, de TEXT)");
const add = db.prepare("INSERT INTO bindings VALUES (?, ?, ?, ?, ?)");
for (const row of cases) add.run(row.id, row.text, Number(row.editorOnly), row.en, row.de);

const matrix = db.prepare(`
  SELECT id, command, CASE $locale WHEN 'en' THEN en ELSE de END AS title
  FROM bindings WHERE editor_only = 0 OR $editor = 1 ORDER BY command
`);
const viewer = matrix.all({ locale: "de", editor: 0 }).map(row => ({ ...row }));
assert.deepEqual(viewer, [{
  id: "pdf-view-select-all-text", command: "selectAll", title: "Gesamten Text auswählen",
}]);
for (const locale of ["en", "de"]) assert.equal(matrix.all({ locale, editor: 1 }).length, 5);
db.close();

const actions = read("🔭️view/🎬️actions/🦀️.rs");
assert.match(actions, /"text-selection" => vec!\[ActionArgDef::text\("text"[^\n]+\.required\(\)\]/u);
const markup = read("🔤️text-selection/🦀️.rs").match(/pub const MARKUP_KINDS: [^=]+ = (\[.*\]);/u);
assert.ok(markup);
assert.deepEqual(cases.filter(row => row.editorOnly).map(row => row.text), JSON.parse(markup[1]));
const render = read("🧭️view-controls/🔤️text-rows/🦀️.rs");
assert.match(render, /arguments.try_insert\("text"\.to_string\(\), UiValue::Text\(text\)\)/u);
assert.match(render, /bound_button\(id, label, controller_id, "text-selection", Some\(UiValue::Map\(arguments.finish\(\)\)\)/u);
console.log("Five bilingual controls agree with the declared text-selection payload and SQLite capability policy.");
