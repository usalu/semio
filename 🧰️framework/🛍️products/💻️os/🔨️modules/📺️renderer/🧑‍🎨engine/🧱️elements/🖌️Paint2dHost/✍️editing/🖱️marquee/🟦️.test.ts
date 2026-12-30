import { expect, test } from "bun:test";
import { marqueeReleaseV1, staleSelectionSourceV1 } from "./🟦️.ts";
import cases from "./🔣️.json";

for (const row of cases.releases) test(row.name, () => {
  const outcome = marqueeReleaseV1(row.start, row.end, row.zoom, row.mode as "replace" | "add", row.selected);
  expect(outcome).toBe(row.outcome);
  const moved = Bun.fileURLToPath(import.meta.url) && Math.sqrt((row.end[0]! - row.start[0]!) ** 2 + (row.end[1]! - row.start[1]!) ** 2) * row.zoom > 3;
  expect(outcome === "select").toBe(Boolean(moved));
});

test("only the changed source asks for a retry", () => {
  for (const row of cases.refusals) expect(staleSelectionSourceV1(row.result)).toBe(row.stale);
});
