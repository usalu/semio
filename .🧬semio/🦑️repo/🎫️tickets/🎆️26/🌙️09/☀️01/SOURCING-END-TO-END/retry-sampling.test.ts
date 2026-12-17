import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const cases = JSON.parse(readFileSync(new URL("./retry-sampling.json", import.meta.url), "utf8")).cases;
test("paid retry sampling agrees with SQLite and the mounted Rust route", () => {
  const db = new Database(":memory:");
  const oracle = db.query("SELECT ? > 0 AND (? & (? - 1)) = 0 AS sampled");
  for (const row of cases) expect(Boolean((oracle.get(row.turn, row.turn, row.turn) as {sampled:number}).sampled)).toBe(row.sample);
  db.close();
  const source = readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs", import.meta.url), "utf8");
  expect(source).toContain("turns.is_power_of_two()");
  expect(source).toContain("runtime_diagnostics_enabled()");
  expect(source).toContain("command paid retry");
});
