import { expect, test } from "bun:test";

import fixture from "../🧫️fixtures/🧱️canvas2d-layer-chunks/🔣️.json";
import { canvas2dFoldedLayersJson, canvas2dLayerRecords, rememberCanvas2dLayerChunks } from "../../🛤️lanes/🟦️.ts";

type Row = { readonly id: string; readonly value: number; readonly label: string; readonly replaces?: true };

test("replacing overlay records fold to the full picture after random edits", () => {
  for (const seed of fixture.seeds) {
    let state = seed;
    const word = (bound: number) => (state = (state * 48271) % 2147483647) % bound;
    const base: Row[] = Array.from({ length: fixture.records }, (_, index) => ({ id: `layer-${index}`, value: word(1000), label: "x".repeat(word(40)) }));
    const baseText = JSON.stringify(base);
    const overlay = new Map<string, Row>();
    for (let step = 0; step < fixture.steps; step += 1) {
      const id = `layer-${word(fixture.records)}`;
      overlay.set(id, { id, value: word(1000), label: "y".repeat(word(40)), replaces: true });
      const meta = { id: "meta:utility", role: "meta" };
      const folded = JSON.parse(canvas2dFoldedLayersJson(baseText, JSON.stringify([meta, ...overlay.values()]))) as unknown;
      expect(folded).toEqual([...base.map((row) => overlay.get(row.id) ?? row), meta]);
    }
  }
});

test("records assembled from chunks equal a parse of the whole text and keep untouched records", () => {
  const rows: Row[] = Array.from({ length: fixture.records }, (_, index) => ({ id: `chunked-${index}`, value: index, label: "x" }));
  const chunked = (values: readonly Row[]) => {
    const chunks: string[] = [];
    for (let at = 0; at < values.length; at += 16) chunks.push(`${at ? "" : "["}${values.slice(at, at + 16).map((row) => JSON.stringify(row)).join(",")}${at + 16 < values.length ? "," : "]"}`);
    const text = chunks.join("");
    rememberCanvas2dLayerChunks(text, chunks);
    return text;
  };
  const before = canvas2dLayerRecords(chunked(rows));
  expect(before).toEqual(rows);
  const edited = rows.map((row, index) => (index === 40 ? { ...row, value: -1 } : row));
  const text = chunked(edited);
  const after = canvas2dLayerRecords(text);
  expect(after).toEqual(JSON.parse(text));
  expect(after.filter((record, index) => record !== before[index]).length).toBeLessThanOrEqual(16);
  const moved = { ...edited[5]!, value: -2, replaces: true as const };
  const folded = canvas2dFoldedLayersJson(text, JSON.stringify([moved]));
  expect(canvas2dLayerRecords(folded)).toEqual(JSON.parse(folded));
  expect(canvas2dLayerRecords(folded)[100]).toBe(after[100]);
});
