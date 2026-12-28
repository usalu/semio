import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv from "ajv";

const read = (path: string) => Bun.file(new URL(path, import.meta.url)).json();

test("a push is out of order exactly when SQLite ranks its key at or below a held one, else refused only without room", async () => {
  const law = await read("../../🧫️fixtures/🚦️map-push/🔣️.json");
  expect(new Ajv({ strict: true, allowUnionTypes: true }).compile(await read("../../🧬️schema/🚦️map-push/🔣️.json"))(law)).toBe(true);
  const db = new Database(":memory:");
  try {
    const verdict = db.query("SELECT CASE WHEN EXISTS(SELECT 1 FROM json_each(?1) WHERE value >= ?2) THEN 'outOfOrder' WHEN json_array_length(?1) >= 32 THEN 'noRoom' END AS cause");
    for (const row of law.rows) expect({ name: row.name, ...(verdict.get(JSON.stringify(row.held), row.next) as object) }).toEqual({ name: row.name, cause: row.cause });
  } finally {
    db.close();
  }
});
