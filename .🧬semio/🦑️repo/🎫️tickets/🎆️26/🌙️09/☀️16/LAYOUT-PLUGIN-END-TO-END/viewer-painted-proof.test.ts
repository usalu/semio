import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "./viewer-painted-proof.json";
import { verifyPaintedProducer } from "./viewer-painted-proof.mjs";

test("matches the painted test and the artifact creation window", () => {
  const database = new Database(":memory:");
  try {
    const verify = database.query(`
      SELECT coalesce(
        $exit = 0 AND $time BETWEEN $start AND $finish
        AND EXISTS (SELECT 1 FROM json_each($lines) WHERE value = 'test ' || $name || ' ... ok')
        AND EXISTS (SELECT 1 FROM json_each($lines) WHERE value LIKE 'test result: ok. 1 passed; 0 failed;%'),
        false
      ) AS accepted
    `);
    for (const row of fixture.cases) {
      const exitCode = "exit" in row ? row.exit : 0;
      const { startedAtMs, finishedAtMs } = fixture;
      const result = verify.get({ $exit: exitCode, $time: row.time, $start: startedAtMs, $finish: finishedAtMs,
        $lines: JSON.stringify(row.lines), $name: fixture.name });
      expect(result, row.name).toEqual({ accepted: Number(row.expected) });
      const action = () => verifyPaintedProducer({ exitCode, startedAtMs, finishedAtMs }, row.lines.join("\n"), row.time);
      if (row.expected) expect(action, row.name).not.toThrow();
      else expect(action, row.name).toThrow();
    }
  } finally {
    database.close();
  }
});
