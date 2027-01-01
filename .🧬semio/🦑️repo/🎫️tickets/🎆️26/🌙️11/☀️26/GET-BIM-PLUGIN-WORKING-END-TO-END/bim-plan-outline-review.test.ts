import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
const root = import.meta.dir;
const dir = root + "/🗑️generated/plan-outline-objects/";
const review = JSON.parse(await readFile(root + "/bim-plan-outline-review.json", "utf8"));
const object = async (suffix: string) => {
  const entry = review.changes.find((row: { path: string }) => row.path.endsWith(suffix));
  if (!entry) throw new Error(suffix);
  const bytes = await readFile(dir + entry.after);
  expect(createHash("sha256").update(bytes).digest("hex")).toBe(entry.after);
  return bytes.toString();
};
test("neutral selection vector agrees with SQLite", async () => {
  const v = JSON.parse(await object("🗺️plan/🧪️tests/🔬️unit/outline.json"));
  const db = new Database(":memory:");
  db.run("CREATE TABLE candidates (id TEXT, kind TEXT, visible INTEGER, selected INTEGER)");
  const insert = db.prepare("INSERT INTO candidates VALUES (?, ?, ?, ?)");
  for (const row of v.candidates) insert.run(row.id, row.kind, Number(row.visible), Number(row.selected));
  const rows = db.query("SELECT DISTINCT id, kind AS granularity, selected FROM candidates WHERE visible = 1 AND id <> '' ORDER BY id").all().map((row: any) => ({...row, selected: Boolean(row.selected)}));
  expect(rows).toEqual(v.expected);
  db.close();
});
test("pinned stage preserves the underlaid scene and publishes its outline", async () => {
  const plan = await object("🗺️plan/🦀️.rs");
  const under = await object("🖇️underlays/🪟️windows/🦀️.rs");
  const app = await object("🖥️play-app/🦀️.rs");
  const scope = await object("🖥️play-app/🔄️refresh-scope/🦀️.rs");
  expect(plan).toContain("kept.outline == outline");
  expect(under).toContain("scene.selection_outline_json = outline");
  expect(app).toContain("cursor.outline_offset(&anchor), outline_selected");
  expect(scope).toContain("after.outline_offset != before.outline_offset");
  const planSignature = app.split("\n").find((line: string) => line.startsWith("pub fn plan_body("));
  const sectionSignature = app.split("\n").find((line: string) => line.startsWith("fn section_body("));
  expect(planSignature).toContain("elements: &[String], outline_selected: &[String], hover:");
  expect(sectionSignature).toContain("elements: &[String], hover:");
});
