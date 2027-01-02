import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";

const owners = ["✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🧵️run-job/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🧵️run-job/🎟️variant/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🎛️variation/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🎛️variation/🧪️tests/🔬️unit/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🎛️variation/🧪️tests/🧫️fixtures/capture-setting.json","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🎛️variation/🧪️tests/🧫️fixtures/capture-setting.schema.json"];
const source = (index: number) => readFileSync(owners[index]!, "utf8");

test("captured window examples match an independently ordered SQLite selection", () => {
  const fixture = JSON.parse(source(4));
  const validate = new Ajv().compile(JSON.parse(source(5)));
  expect(validate(fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE window(rank INTEGER PRIMARY KEY, id INTEGER UNIQUE, compatible INTEGER)");
    const add = db.query("INSERT INTO window VALUES (?, ?, ?)");
    for (const [rank, row] of fixture.rows.entries()) add.run(rank, row.id, Number(row.compatible));
    const first = db.query(`SELECT rank, compatible FROM window WHERE
      id = ?1 OR (?1 IS NULL AND NOT compatible) ORDER BY rank LIMIT 1`);
    const changed = db.query(`SELECT id FROM window WHERE compatible AND rank <= ?2
      AND (id = ?1 OR ?1 IS NULL) ORDER BY rank`);
    for (const example of fixture.cases) {
      const row = first.get(example.target) as {rank: number; compatible: number} | null;
      const reason = row ? row.compatible ? "complete" : "ineffective"
        : example.target === null && fixture.rows.length > 0 ? "complete" : "targetMissing";
      const rank = row?.rank ?? fixture.rows.length;
      expect({reason, steps: rank + 1, changed: changed.all(example.target, rank).map(item =>
        (item as {id: number}).id)}).toEqual({reason: example.reason, steps: example.steps, changed: example.changed});
    }
  } finally { db.close(); }
});

test("capture applies a bounded row only after retained work and fuel admission", async () => {
  const job = source(0);
  expect(job).toContain("self.admission_stage==1 && self.variation_cursor.pending(&self.variation)");
  expect(job).toMatch(/retained_work_can_enter\(demand\)[\s\S]*variation_cursor\.step\(model, &self\.variation\)[\s\S]*cx\.consume_fuel\(1\)/u);
  expect(job).not.toContain("crate::variation::apply(");
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const index of [0, 2, 3]) {
      const parsed = parser.parse(source(index));
      expect(parsed.rootNode.hasError()).toBe(false);
      parsed.delete();
    }
  } finally { parser.delete(); }
});
