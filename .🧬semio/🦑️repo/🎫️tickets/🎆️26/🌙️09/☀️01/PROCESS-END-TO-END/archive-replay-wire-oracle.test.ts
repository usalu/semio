import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./archive-replay-wire-fixture.json";
import { resolve } from "node:path";

const wire = await import(resolve(process.env.SEMIO_ARCHIVE_WIRE_TEST_CHECKOUT ?? process.cwd(),
  "🧰️framework/🔨️modules/🧾️app-channel/📜️replay-coverage-wire/🟦️.ts"));

const database = new Database(":memory:");
const byteString = database.query<{ bytes: string }, [string]>(`
  WITH RECURSIVE field(position, value, kind) AS (
    SELECT CAST(key AS INTEGER), value, type FROM json_each(?)
  ), varint(position, rest, bytes) AS (
    SELECT position, value, '' FROM field WHERE kind = 'integer'
    UNION ALL
    SELECT position, CASE WHEN rest < 128 THEN -1 ELSE rest >> 7 END,
           bytes || printf('%02x', (rest & 127) | CASE WHEN rest < 128 THEN 0 ELSE 128 END)
      FROM varint WHERE rest >= 0
  ), encoded(position, bytes) AS (
    SELECT position, bytes FROM varint WHERE rest = -1
    UNION ALL
    SELECT position, lower(hex(value)) FROM field WHERE kind = 'text'
  )
  SELECT group_concat(bytes, '' ORDER BY position) AS bytes FROM encoded
`);

for (const direction of ["command", "reply"] as const) {
  for (const [kind, example, fields] of fixture[direction] as [string, string, (number | string)[]][]) {
    test(`${direction} ${kind} ${example} round trips with SQLite wire parity`, () => {
      expect(byteString.get(JSON.stringify(fields))?.bytes).toBe(example);
      const bytes = new Uint8Array(Buffer.from(example, "hex"));
      if (direction === "command") {
        const value = wire.decodeReplayCommandBody(bytes);
        expect(value.kind).toBe(kind);
        expect(wire.encodeReplayCommandBody(value)).toEqual(bytes);
      } else {
        const value = wire.decodeReplayReplyBody(bytes);
        expect(value.kind).toBe(kind);
        expect(wire.encodeReplayReplyBody(value)).toEqual(bytes);
      }
    });
  }
}

test("the TypeScript reader rejects the archive Rust test's malformed payloads", () => {
  for (const example of fixture.malformed) {
    expect(() => wire.decodeReplayCommandBody(new Uint8Array(Buffer.from(example, "hex")))).toThrow();
  }
});
