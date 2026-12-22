import { describe, expect, it } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { exampleLabels, nonDefaultExample, undoRedoWitness } from "./wfc-browser-scenario.ts";
const cases = JSON.parse(readFileSync(new URL("./wfc-browser-cases.json", import.meta.url), "utf8"));
const root = fileURLToPath(new URL("../../../../../../../", import.meta.url));
describe("undo and redo witness", () => {
 it("requires an edit that changed the input, an undo that restored it and a redo that reapplied it", () => {
  expect(undoRedoWitness("a", "b", "a", "b")).toEqual({ edited: true, undone: true, redone: true });
  expect(undoRedoWitness("a", "a", "a", "a")).toEqual({ edited: false, undone: false, redone: false });
  expect(undoRedoWitness(null, "b", null, "b")).toEqual({ edited: false, undone: false, redone: false });
  expect(undoRedoWitness("a", "b", "b", "b")).toEqual({ edited: true, undone: false, redone: true });
  expect(undoRedoWitness("a", "b", "a", null)).toEqual({ edited: true, undone: true, redone: false });
 });
 it("matches an independent SQLite truth table", () => {
  const db = new Database(":memory:");
  try {
   const query = db.query<{ edited: number; undone: number; redone: number }, [string | null, string | null, string | null, string | null]>("select (?1 is not null and ?2 is not null and ?1 != ?2) as edited, (?1 is not null and ?2 is not null and ?1 != ?2 and ?3 is not null and ?3 = ?1) as undone, (?1 is not null and ?2 is not null and ?1 != ?2 and ?4 is not null and ?4 = ?2) as redone");
   const values = [null, "a", "b"] as const;
   for (const before of values) for (const edited of values) for (const undone of values) for (const redone of values) {
    const oracle = query.get(before, edited, undone, redone)!;
    expect(undoRedoWitness(before, edited, undone, redone)).toEqual({ edited: !!oracle.edited, undone: !!oracle.undone, redone: !!oracle.redone });
   }
  } finally { db.close(); }
 });
});
describe("example selection", () => {
 it("never picks the example the picker already shows and never picks from nothing", () => {
  expect(nonDefaultExample([], "A")).toBeNull();
  expect(nonDefaultExample([{ id: "a", label: "A" }], " A ")).toBeNull();
  expect(nonDefaultExample([{ id: "a", label: "A" }, { id: "b", label: "B" }], "A")).toEqual({ id: "b", label: "B" });
  expect(nonDefaultExample([{ id: "a", label: "A" }, { id: "b", label: "B" }], "")).toEqual({ id: "a", label: "A" });
 });
 it("reads every example of every variant from its source module in both languages and covers every example folder", () => {
  for (const row of cases.variants) {
   const folders = readdirSync(root + row.examples.directory, { withFileTypes: true }).filter(entry => entry.isDirectory() && entry.name !== "🧪️tests").map(entry => entry.name);
   const independent: Record<string, { en: string; de: string }> = {};
   for (const folder of folders) {
    const text = readFileSync(root + row.examples.directory + "/" + folder + "/🦀️.rs", "utf8");
    const id = /pub const ID: &str = "([^"]+)"/u.exec(text)?.[1], label = /LocalizedLabel::native\(\s*"([^"]+)",\s*"([^"]+)"\s*\)/u.exec(text);
    if (id && label) independent[id] = { en: label[1]!, de: label[2]! };
   }
   expect(Object.keys(independent).sort()).toEqual([...row.examples.ids].sort());
   for (const locale of ["en", "de"] as const) expect(exampleLabels(row, locale)).toEqual(row.examples.ids.map((id: string) => ({ id, label: independent[id]![locale] })));
  }
 });
});
