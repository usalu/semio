import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync, existsSync } from "node:fs";

const root = import.meta.dir + "/🗑️generated";
const review = root + "/bim-table-width-review.json";
const before = "80d4778042212e37c84aed2bf7c68e7ac00e55e2faa733a5a8eff57ed9906d02";
const object = Bun.env.SEMIO_BIM_TABLE_WIDTH_OBJECT ?? (existsSync(review) ? root + "/sheet-objects/" + JSON.parse(readFileSync(review, "utf8")).changes[0].after : root + "/am/04/objects/" + before);

test("canonical width scan caps each cell and heading without changing SQLite widths", () => {
  const source = readFileSync(object, "utf8");
  expect(source).toContain("cell.chars().take(40).count()");
  expect(source).toContain("column.key.token().chars().take(40).count()");
  expect(source).toContain("heading.chars().take(40 * HEADER_LINES).count().div_ceil(HEADER_LINES)");
  const db = new Database(":memory:");
  const query = db.query("SELECT min(40, max(5, max(length(?1), length(?2)), CASE WHEN ?3 IS NULL THEN length(?4) ELSE (length(?3) + 1) / 2 END)) AS n");
  const count = (s: string, cap: number) => Array.from(s).slice(0, cap).length;
  const cases = ["", "a".repeat(4), "a".repeat(5), "x".repeat(39), "x".repeat(40), "x".repeat(41), "🧬".repeat(100000), "e\u0301".repeat(41), "日本語".repeat(30)];
  const headings = [null, "", "😀".repeat(79), "😀".repeat(80), "😀".repeat(81), "文".repeat(100000)];
  for (const a of cases) for (const b of cases) for (const heading of headings) {
    const token = "k".repeat(120);
    const expected = (query.get(a, b, heading, token) as {n: number}).n;
    const actual = Math.min(40, Math.max(5, count(a, 40), count(b, 40), heading === null ? count(token, 40) : Math.ceil(count(heading, 80) / 2)));
    expect(actual).toBe(expected);
  }
  db.close();
});
