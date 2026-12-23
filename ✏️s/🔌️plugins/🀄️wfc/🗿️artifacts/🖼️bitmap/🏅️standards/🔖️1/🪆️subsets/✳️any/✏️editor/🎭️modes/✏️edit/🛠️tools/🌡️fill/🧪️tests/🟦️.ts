/** 🧩️ The changed-pixel records and part counts of the portable cases, recomputed with Node's own buffer codec. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const fixture = JSON.parse(readFileSync(resolve(import.meta.dir, "🧫️fixtures/🧩️ticks/🔣️.json"), "utf8"));

test("changed pixels travel as fixed little-endian records", () => {
  const bytes = Buffer.alloc(fixture.records.length * fixture.recordBytes);
  fixture.records.forEach((cell: { index: number; decided: boolean; color: number; count: number; blend: number[] }, row: number) => {
    const at = row * fixture.recordBytes;
    bytes.writeUInt32LE(cell.index, at);
    bytes.set([Number(cell.decided), cell.color, cell.count, ...cell.blend], at + 4);
  });
  expect(bytes.toString("base64")).toBe(fixture.encoded);
});

test("a tick is split only when its records exceed one part", () => {
  const perPart = Math.floor((fixture.partBytes / 4) * 3 / fixture.recordBytes);
  for (const row of fixture.splits) {
    expect(row.parts, `${row.changed}`).toBe(row.changed <= perPart ? 0 : Math.ceil(row.changed / perPart));
    expect(Buffer.alloc(perPart * fixture.recordBytes).toString("base64").length).toBeLessThanOrEqual(fixture.partBytes);
  }
});
