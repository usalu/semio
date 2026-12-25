/** 🧪️ The numbers of `targets.ts` against the language-agnostic table `targets-statistics.json`, and its quartiles against `d3-array`. */
import { describe, expect, it } from "bun:test";
import { quantile as oracle } from "d3-array";
import table from "./targets-statistics.json";
import { quantile, reactBuild, spread } from "./targets-statistics.ts";

describe("targets statistics", () => {
  for (const row of table.spreads) it(`spreads ${row.name}`, () => {
    const got = spread(row.samples);
    for (const [key, value] of Object.entries(row.expected)) {
      if (value === null) expect(got[key as keyof typeof got]).toBeNull();
      else expect(got[key as keyof typeof got]!).toBeCloseTo(value, 10);
    }
    for (const share of [0, 0.25, 0.5, 0.75, 1]) {
      const theirs = oracle(row.samples, share);
      if (theirs === undefined) expect(quantile(row.samples, share)).toBeNull();
      else expect(quantile(row.samples, share)!).toBeCloseTo(theirs, 10);
    }
  });
  for (const row of table.builds) it(`judges ${row.name}`, () => {
    expect(reactBuild({ renderers: row.bundleTypes.map((bundleType) => ({ bundleType, version: "19", rendererPackageName: "react-dom" })), developmentModules: row.developmentModules })).toBe(row.expected as ReturnType<typeof reactBuild>);
  });
});
