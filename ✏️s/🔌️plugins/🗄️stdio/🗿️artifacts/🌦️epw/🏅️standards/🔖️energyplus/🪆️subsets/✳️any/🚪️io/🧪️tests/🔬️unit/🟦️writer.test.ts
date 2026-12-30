import { test, expect } from "bun:test";
import { csvParseRows } from "d3-dsv";
import fixture from "./🧫️fixtures/semantic-retention.json";
test("canonical lexical fixture retains every EPW field", () => {
  const lines = [...fixture.headers, ...fixture.records.map(row => row.join(","))];
  const canonical = lines.join("\r\n") + "\r\n";
  const rows = csvParseRows(canonical);
  expect(rows[0][1]).toBe("Zürich🌍");
  expect(rows.slice(8)).toEqual(fixture.records);
  expect(rows[7]).toEqual(fixture.headers[7].split(","));
  expect(new TextDecoder("utf-8", { fatal: true }).decode(new TextEncoder().encode(canonical))).toBe(canonical);
});
