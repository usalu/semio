import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";

const path = "🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🧪️tests/🧫️fixtures/table-cell-pick.json";
const utf8 = new TextEncoder(), decode = new TextDecoder("utf-8", { fatal: true });
function parse(id: string) {
  const match = /^table-cell:(0|[1-9][0-9]*):(0|[1-9][0-9]*):(0|[1-9][0-9]*):(0|[1-9][0-9]*):([\s\S]*)$/.exec(id);
  if (!match) return null;
  const numbers = match.slice(1, 5).map(Number);
  if (numbers.some(n => !Number.isSafeInteger(n) || n > 4294967295)) return null;
  const [row, column, windowLength, tableLength] = numbers as [number, number, number, number];
  const bytes = utf8.encode(match[5]!);
  if (!windowLength || !tableLength || windowLength + tableLength >= bytes.length) return null;
  try {
    return { row, column, window: decode.decode(bytes.subarray(0, windowLength)), table: decode.decode(bytes.subarray(windowLength, windowLength + tableLength)), scope: decode.decode(bytes.subarray(windowLength + tableLength)) };
  } catch { return null; }
}

test("neutral selection cases match an independent UTF-8 byte parser", async () => {
  const fixture = JSON.parse(await readFile(path, "utf8"));
  expect(Array.isArray(fixture.selection)).toBe(true);
  for (const row of fixture.cases) expect(parse(row.id)).toEqual({row: row.row, column: row.column, window: row.window, table: row.table, scope: row.scope});
  for (const id of fixture.invalid) expect(parse(id)).toBeNull();
  for (const row of fixture.selection) {
    const id = row.ids.at(-1), parsed = typeof id === "string" ? parse(id) : null;
    expect(parsed?.window === row.window ? id : null).toBe(row.active);
  }
});
