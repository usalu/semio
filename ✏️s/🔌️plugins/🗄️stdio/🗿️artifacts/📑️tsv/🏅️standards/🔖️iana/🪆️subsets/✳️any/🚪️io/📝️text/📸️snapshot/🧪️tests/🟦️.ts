/** 🧪️ Bounded TSV cursor cases with d3-dsv as the independent oracle where grammars agree. */
import { test, expect } from "bun:test";
import { tsvParseRows } from "d3-dsv";
import fixture from "./🧫️fixtures/🔣️cursor.json";
import { TsvTextCursor } from "../🟦️.ts";

test("bounded cursor preserves TSV split semantics across byte grants", () => {
  const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
  for (const item of fixture.cases) for (const budget of fixture.budgets) {
    const cursor = new TsvTextCursor(new TextEncoder().encode(item.text)), records: string[][] = [], row: string[] = [];
    let done = false, calls = 0;
    while (!done) {
      const next = cursor.advance(budget);
      expect(next.work).toBeLessThanOrEqual(budget);
      expect(next.work).toBeGreaterThan(0);
      if (next.event?.kind === "field") row.push(decoder.decode(cursor.bytes.subarray(next.event.start, next.event.end)));
      if (next.event?.kind === "row") records.push(row.splice(0));
      if (next.event?.kind === "end") {
        expect([next.event.lineEnding, next.event.trailingNewline]).toEqual([item.lineEnding, item.trailingNewline]);
        done = true;
      }
      if (++calls > item.text.length * 20 + 100) throw Error(item.name + ": cursor stalled");
    }
    expect(records).toEqual(item.records);
    if (item.oracle) expect(records).toEqual(tsvParseRows(item.text));
  }
});

test("detection emits nothing until later CRLF fixes the separator", () => {
  const cursor = new TsvTextCursor(new TextEncoder().encode("a\nb\r\nc"));
  for (let i = 0; i < 4; i++) expect(cursor.advance(1).event).toBeUndefined();
});

test("large UTF-8 fields can be scanned and canceled within each grant", () => {
  const text = "雪".repeat(50_000) + "\nsecond", bytes = new TextEncoder().encode(text);
  const canceled = new TsvTextCursor(bytes);
  expect(canceled.advance(0)).toEqual({ work: 0 });
  expect(canceled.advance(7)).toEqual({ work: 7 });
  expect(canceled.progress()).toEqual({ stage: "detect", offset: 7, total: bytes.length });
  const cursor = new TsvTextCursor(bytes), decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }), fields: string[] = [];
  for (;;) {
    const next = cursor.advance(37);
    expect(next.work).toBeGreaterThan(0);
    expect(next.work).toBeLessThanOrEqual(37);
    if (next.event?.kind === "field") fields.push(decoder.decode(bytes.subarray(next.event.start, next.event.end)));
    if (next.event?.kind === "end") break;
  }
  expect(fields).toEqual(["雪".repeat(50_000), "second"]);
  expect(cursor.progress().stage).toBe("done");
});

test("all short byte patterns retain global separator semantics", () => {
  const alphabet = ["a", "\t", "\r", "\n"], decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
  for (let length = 0; length <= 5; length++) for (let code = 0; code < 4 ** length; code++) {
    let n = code, text = "";
    for (let i = 0; i < length; i++) { text += alphabet[n % 4]; n = Math.floor(n / 4); }
    const sep = text.includes("\r\n") ? "\r\n" : "\n", trailing = text.endsWith(sep);
    const body = trailing ? text.slice(0, -sep.length) : text;
    const expected = body === "" ? [] : body.split(sep).map(row => row.split("\t"));
    for (const budget of [1, 3]) {
      const cursor = new TsvTextCursor(new TextEncoder().encode(text)), rows: string[][] = [], row: string[] = [];
      for (;;) {
        const next = cursor.advance(budget);
        if (next.event?.kind === "field") row.push(decoder.decode(cursor.bytes.subarray(next.event.start, next.event.end)));
        else if (next.event?.kind === "row") rows.push(row.splice(0));
        else if (next.event?.kind === "end") break;
      }
      expect(rows).toEqual(expected);
    }
  }
});
