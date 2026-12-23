import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("a ToolRun receipt is covered by the widest of its quote and its posted effects", async () => {
  const law = await Bun.file(new URL("../🧫️fixtures/🔣️.json", import.meta.url)).json();
  const schema = await Bun.file(new URL("../🧬️schema/🔣️.json", import.meta.url)).json();
  expect(new Ajv({ strict: true }).compile(schema)(law)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of law.cases) {
      db.run("DROP TABLE IF EXISTS receipt");
      db.run("CREATE TABLE receipt(items INT, copy INT, capacity INT, release INT)");
      for (const receipt of row.receipts) db.query("INSERT INTO receipt VALUES (?1,?2,?3,?4)").run(...receipt);
      const total = db.query("SELECT SUM(items) a, SUM(copy) b, SUM(capacity) c, SUM(release) d FROM receipt").values()[0] as number[];
      const grant = db.query("SELECT MAX(?1,?5), MAX(?2,?6), MAX(?3,?7), MAX(?4,?8), MAX(?9,1)").values(...row.grant.slice(0, 4), ...total, row.grant[4])[0];
      expect({ name: row.name, grant, progress: total }).toEqual({ name: row.name, ...row.covered });
    }
  } finally {
    db.close();
  }
});
