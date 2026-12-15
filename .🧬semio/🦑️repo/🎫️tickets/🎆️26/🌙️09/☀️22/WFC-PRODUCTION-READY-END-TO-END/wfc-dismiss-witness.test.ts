import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { dismissedPreviewWitness } from "./wfc-browser-scenario.ts";
import cases from "./wfc-dismiss-witness.json" with { type: "json" };

test("requires a solved projection and its identity after the exact run disappears", () => {
  using db = new Database(":memory:");
  const oracle = db.query<{ retained: number }, [number, string | null, string | null]>(
    "select (?1 = 1 and ?2 is not null and ?3 is not null and ?2 = ?3) as retained",
  );
  for (const { id, removed, solved, rendered, expected } of cases) {
    expect(dismissedPreviewWitness(removed, solved, rendered), id).toBe(expected);
    expect(Boolean(oracle.get(Number(removed), solved, rendered)?.retained), id).toBe(expected);
  }
});
