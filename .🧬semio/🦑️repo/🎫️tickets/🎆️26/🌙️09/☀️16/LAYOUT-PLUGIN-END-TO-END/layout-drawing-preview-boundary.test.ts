import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(process.env.SEMIO_LAYOUT_TEST_SOURCE ?? join(import.meta.dir, "../../../../../../.."));
const editor = join(root, "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor");

test("retained Drawing artboard writes check the addressed window before starting work", () => {
  const fixture = JSON.parse(readFileSync(join(editor, "🧪️tests/🔬️unit/window-scope.json"), "utf8"));
  const database = new Database(":memory:");
  try {
    database.exec("CREATE TABLE policy (command TEXT PRIMARY KEY, blueprint TEXT, preview TEXT)");
    const add = database.prepare("INSERT INTO policy VALUES (?, ?, ?)");
    for (const row of fixture.verbs) add.run(row.verb, row.blueprint, row.preview);
    expect(database.query("SELECT blueprint, preview FROM policy WHERE command = ?").get("patchPage"))
      .toEqual({ blueprint: "accepted", preview: "refused" });
  } finally {
    database.close();
  }

  const source = readFileSync(join(editor, "🧵️retained-command-factories/🦀️.rs"), "utf8");
  const entry = source.indexOf("    fn step(");
  const end = source.indexOf("        let addressed_window =", entry);
  expect(entry).toBeGreaterThanOrEqual(0);
  expect(end).toBeGreaterThan(entry);
  const dispatch = source.slice(entry, end);
  const guard = dispatch.indexOf("window_refuses(input.command.command_id(), addressed_window_kind(window))");
  const drawing = dispatch.search(/self\.page_drawing\.step\(input,\s*cx\)\?/);
  expect(guard).toBeGreaterThanOrEqual(0);
  expect(drawing).toBeGreaterThan(guard);
});
