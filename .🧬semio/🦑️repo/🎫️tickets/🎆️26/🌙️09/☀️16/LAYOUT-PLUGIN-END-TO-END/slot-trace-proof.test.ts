import { readFileSync } from "node:fs";
import { expect, test } from "vitest";

test("slot trace fixture preserves the peak owner's first drain", () => {
  const rows = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/occupancy-trace-fixture.txt", "utf8").trim().split("\n");
  let peak = 0, owner: number | undefined;
  for (const row of rows) {
    const [instance, live, expectedPeak, expectedTrace] = row.split(/\s+/).map(Number) as [number, number, number, number];
    let trace = false;
    if (live > peak) { peak = live; owner = instance; trace = true; }
    else if (live === 0 && owner === instance) { owner = undefined; trace = true; }
    expect([peak, Number(trace)]).toEqual([expectedPeak, expectedTrace]);
  }
  expect(Array.from({ length: 33024 }, (_, i) => i).filter(i => i % 1024 === 0)).toHaveLength(33);
});
