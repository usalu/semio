import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const cases = JSON.parse(readFileSync(new URL("./pack-test-source-work.json", import.meta.url), "utf8")) as Array<{depth:number;expected:number}>;
test("fixture source path quotes are bounded and the paid tests are mounted", () => {
  const db = new Database(":memory:");
  for (const c of cases) expect((db.query("select 16 * (?1 + 1) as work").get(c.depth) as {work:number}).work).toBe(c.expected);
  const p = "🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/🧪️tests/🦀️.rs";
  const source = readFileSync(p, "utf8");
  expect((source.match(/fn projection_work_demand\(/g) ?? []).length).toBe(9);
  expect((source.match(/fn projection_key_work_demand\(/g) ?? []).length).toBe(9);
  expect(source.includes('mod funded;')).toBe(true);
  db.close();
});
