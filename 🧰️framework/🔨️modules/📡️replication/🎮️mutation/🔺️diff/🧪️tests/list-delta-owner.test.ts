/** 📋️ Guards the one borrowed list-edit interface and its full operation set. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("the retained list editor has one complete delta view", () => {
  const source = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");
  const declarations = [...source.matchAll(/pub trait ListDeltaView\s*\{([^}]*)\}/gu)];
  expect(declarations).toHaveLength(1);
  const methods = [...declarations[0]![1]!.matchAll(/\bfn\s+(\w+)\s*\(/gu)].map(match => match[1]!);
  using db = new Database(":memory:");
  const expected = ["removed_len", "removed_key", "removed_index", "inserted_len", "inserted_index", "inserted_row", "moved_len", "moved_key", "moved_from", "moved_to", "modified_len", "modified_key", "modified_patch"];
  const counts = db.query("SELECT COUNT(DISTINCT value) AS count FROM json_each(?)").get(JSON.stringify(methods));
  expect(counts).toEqual({ count: expected.length });
  expect(methods.toSorted()).toEqual(expected.toSorted());
  for (const name of ["Row", "Key", "Patch"]) expect(declarations[0]![1]).toContain(`type ${name};`);
});
