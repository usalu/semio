import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";

const path = process.argv[2];
if (!path) throw new Error("Provide the workpiece hover fixture path");
const { step, shown, expected } = await Bun.file(path).json();
const database = new Database(":memory:", { strict: true });
try {
  const row = database.query<{ piece: string }, [string, string]>(`
    SELECT value AS piece FROM json_each(?)
    WHERE substr(value, 1, instr(value, '#') - 1) = ?
    ORDER BY CAST(substr(value, instr(value, '#') + 1) AS INTEGER)
    LIMIT 1
  `).get(JSON.stringify(shown), step);
  assert.equal(row?.piece, expected);
  console.log(`SQLite agrees on ${row?.piece}`);
} finally {
  database.close();
}
