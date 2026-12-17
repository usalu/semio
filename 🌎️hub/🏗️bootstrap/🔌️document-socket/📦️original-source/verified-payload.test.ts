import { expect, test } from "bun:test";
import fixture from "./verified-payload.json";

test("verified payload ranges match independent byte slicing", () => {
  const bytes = Buffer.concat(fixture.pages.map(page => Buffer.from(page)));
  for (const row of fixture.cases) {
    const end = row.offset + row.length;
    const actual = row.length > 0 && end <= bytes.length ? bytes.subarray(row.offset, end).toString() : null;
    expect(actual).toBe(row.expected);
  }
});
