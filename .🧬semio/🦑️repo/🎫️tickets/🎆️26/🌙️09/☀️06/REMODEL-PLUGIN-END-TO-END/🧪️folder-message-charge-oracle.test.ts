import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./🧫️folder-message-charge.schema.json";
import data from "./🧫️folder-message-charge.json";
test("message-charge examples match SQLite row retirement", () => {
  expect(new Ajv().validate(schema, data)).toBe(true);
  for (const row of data.cases) {
    const db = new Database(":memory:"); db.run("CREATE TABLE retained (id TEXT PRIMARY KEY)");
    for (const id of row.rows) db.query("INSERT INTO retained VALUES (?)").run(id);
    const actual = row.release.map(id => {
      db.query("DELETE FROM retained WHERE id = ?").run(id);
      const remaining = db.query("SELECT count(*) AS n FROM retained").get() as { n: number };
      return remaining.n ? [data.bytes, data.messages] : [0, 0];
    });
    expect(actual).toEqual(row.expected); db.close();
  }
});
