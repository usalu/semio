import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { HOST_WARDEN_POLICY_V1 } from "../../🟦️.ts";
import { decideHostMemorySafetyV1 } from "../../🪓️memory-safety/🟦️.ts";
import cases from "./compressor-headroom.json" with { type: "json" };

for (const row of cases) test(row.name, () => {
  const swap = 2000;
  using sql = new Database(":memory:");
  const oracle = sql.query(`
    WITH sample AS (SELECT ?1 * ?2 / 1048576 AS compressed)
    SELECT CASE
      WHEN ?3 * 4 < compressed + ?4 THEN 0
      WHEN compressed >= ?5 * 60 / 100 THEN 2
      WHEN compressed >= ?5 / 2 THEN 1
      ELSE 0
    END AS depth FROM sample
  `).get(row.pages, row.pageBytes, row.ownedMiB, swap, row.totalMiB);
  const result = decideHostMemorySafetyV1(HOST_WARDEN_POLICY_V1, {
    totalMegabytes: row.totalMiB,
    availableMegabytes: row.availableMiB,
    compressedMegabytes: Math.trunc(row.pages * row.pageBytes / 1048576),
    compressedOwnedMegabytes: row.ownedMiB,
    swapUsedMegabytes: swap,
    swapFreeMegabytes: 2000,
    swapVolumeFreeMegabytes: 28000,
    swapOutMegabytesPerSecond: 0,
    pressure: row.pressure as "normal" | "warn",
  }, [], { swapSustained: false });
  expect({depth: result.depth}).toEqual(oracle);
  expect(result.depth).toBe(row.depth);
});
