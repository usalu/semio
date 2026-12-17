import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { hostBackingPressureMegabytesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import cases from "./host-backing-pressure-vectors.json" with { type: "json" };

test("backing memory totals match the ownership alarm and SQLite", () => {
  using db = new Database(":memory:");
  const oracle = db.query<{ total: number }, [number | null, number | null]>("select round(coalesce(?,0)) + round(coalesce(?,0)) as total");
  for (const row of cases) {
    expect(oracle.get(row.compressed, row.swap)?.total).toBe(row.expected);
    expect(hostBackingPressureMegabytesV1({ compressedMegabytes: row.compressed, swapUsedMegabytes: row.swap })).toBe(row.expected);
  }
  expect(hostBackingPressureMegabytesV1({ swapUsedMegabytes: null })).toBe(0);
});
