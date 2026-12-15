import { describe, expect, it } from "bun:test";
import { Database } from "bun:sqlite";
import { bitmapPinnedWitness } from "./wfc-browser-scenario.ts";
describe("bitmap pinned archive witness", () => {
 it("requires a distinct stable pinned image and the same reopened image", () => {
  expect(bitmapPinnedWitness(null, "pins", "pins")).toEqual({ authored: false, reopened: false });
  expect(bitmapPinnedWitness("empty", "empty", "empty")).toEqual({ authored: false, reopened: false });
  expect(bitmapPinnedWitness("empty", "pins", null)).toEqual({ authored: true, reopened: false });
  expect(bitmapPinnedWitness("empty", "pins", "other")).toEqual({ authored: true, reopened: false });
  expect(bitmapPinnedWitness("empty", "pins", "pins")).toEqual({ authored: true, reopened: true });
 });
 it("matches an independent SQLite truth table", () => {
  const db = new Database(":memory:");
  try {
   const query = db.query<{ authored: number; reopened: number }, [string | null, string | null, string | null]>("select (?1 is not null and ?2 is not null and ?1 != ?2) as authored, (?1 is not null and ?2 is not null and ?1 != ?2 and ?3 is not null and ?3 = ?2) as reopened");
   for (const [empty, pinned, reopened] of [[null, "pins", "pins"], ["empty", "empty", "empty"], ["empty", "pins", null], ["empty", "pins", "other"], ["empty", "pins", "pins"]] as const) {
    const oracle = query.get(empty, pinned, reopened)!;
    expect(bitmapPinnedWitness(empty, pinned, reopened)).toEqual({ authored: !!oracle.authored, reopened: !!oracle.reopened });
   }
  } finally { db.close(); }
 });
});
