import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { openingCoversDocumentV1 } from "../🟦️.ts";
import corpus from "./🔣️covered-opening.json" with { type: "json" };

function oracle(bindings: readonly object[], programHoldsDocument: boolean): boolean {
  const db = new Database(":memory:");
  const row = db.query("select exists(select 1 from json_each(?1) where json_extract(value, '$.kind') = 'folder' and json_extract(value, '$.path') glob '/@browser/*') and not ?2 as covers").get(JSON.stringify(bindings), programHoldsDocument) as { covers: number };
  db.close();
  return row.covers === 1;
}

test.each(corpus.cases)("$name", ({ bindings, programHoldsDocument, covers }) => {
  expect(oracle(bindings, programHoldsDocument)).toBe(covers);
  expect(openingCoversDocumentV1(bindings as never, programHoldsDocument)).toBe(covers);
});
