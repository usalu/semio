import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import cases from "./fingerprint.json";
import schema from "./fingerprint.schema.json";

test("the preview fingerprint vectors match an independent SQLite implementation", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    const hash = db.query(`WITH RECURSIVE
      input(data) AS (SELECT hex(CAST(?1 AS BLOB))),
      offsets(i) AS (SELECT 1 UNION ALL SELECT i + 2 FROM offsets, input WHERE i + 2 <= length(data)),
      octets(i, n) AS (
        SELECT i, 16 * (instr('0123456789ABCDEF', substr(data, i, 1)) - 1) +
          instr('0123456789ABCDEF', substr(data, i + 1, 1)) - 1
        FROM offsets, input WHERE i <= length(data)
      ),
      hash(i, hi, lo) AS (
        VALUES(1, 0xcbf29ce4, 0x84222325)
        UNION ALL
        SELECT hash.i + 2,
          (hi * 435 + ((lo | n) - (lo & n)) * 256 + (((lo | n) - (lo & n)) * 435 >> 32)) & 0xffffffff,
          (((lo | n) - (lo & n)) * 435) & 0xffffffff
        FROM hash JOIN octets ON octets.i = hash.i
      )
      SELECT printf('%08x%08x', hi, lo) AS digest FROM hash ORDER BY i DESC LIMIT 1`);
    for (const { parts, digest } of cases) expect(hash.get(parts.join(""))).toEqual({ digest });
  } finally {
    db.close();
  }
});
