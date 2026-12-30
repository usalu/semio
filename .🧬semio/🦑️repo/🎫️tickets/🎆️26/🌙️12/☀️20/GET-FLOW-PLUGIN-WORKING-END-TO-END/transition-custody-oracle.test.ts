import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("transition custody cases reject a changed row", async () => {
  const pattern = "*framework/*products/*os/*modules/*store/*engine/*derived-replay/*replay-probe/transition-custody.json";
  const paths = Array.from(new Bun.Glob(pattern).scanSync("."));
  expect(paths).toHaveLength(1);
  const fixture = await Bun.file(paths[0]).json();
  const schema = await Bun.file(paths[0].replace(".json", ".schema.json")).json();
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE history (id INTEGER PRIMARY KEY, actor TEXT NOT NULL)");
    for (const row of fixture.cases) {
      db.exec("DELETE FROM history; INSERT INTO history VALUES (1, 'alice')");
      if (row.action === "stale-key") db.exec("DELETE FROM history WHERE id = 1");
      const prior = db.query("SELECT actor FROM history WHERE id = 1").get();
      if (row.action !== "none" && row.action !== "stale-key") db.exec("UPDATE history SET actor = 'mallory' WHERE id = 1");
      const current = db.query("SELECT actor FROM history WHERE id = 1").get();
      expect(JSON.stringify(current) === JSON.stringify(prior), row.id).toBe(row.valid);
    }
  } finally { db.close(); }
});
