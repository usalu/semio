/** 🖋️ The synthesis corpus painted by the TypeScript twin, its ink measured with polygon-clipping. */
import polygonClipping from "polygon-clipping";
import { describe, expect, it } from "vitest";
import corpus from "../🧫️fixtures/🖋️synthesis.json" with { type: "json" };
import { weightedSegment } from "../../🟦️.ts";

type Step = Parameters<typeof weightedSegment>[4] extends (step: number) => infer Segment | undefined ? Segment : never;

describe("layout synthesis corpus", () => {
  it("repeats the contour once per offset and inks their union", () => {
    const contour = corpus.contour as unknown as Step[];
    const side = Math.max(...contour.flatMap((step) => ("to" in step ? [step.to[0]] : [])));
    for (const row of corpus.cases) {
      const painted: Step[] = [];
      for (let step; (step = weightedSegment(contour.length, corpus.size, row.weight, painted.length, (at) => contour[at])); ) painted.push(step);
      expect(painted.length, row.name).toBe(contour.length * row.offsets.length);
      const rings = row.offsets.map((_, copy) => [painted.slice(copy * contour.length, (copy + 1) * contour.length).flatMap((step) => ("to" in step ? [[step.to[0], step.to[1]] as [number, number]] : []))]);
      const [first, ...rest] = rings;
      const ring = polygonClipping.union(first!, ...rest)[0]![0]!;
      const area = Math.abs(ring.slice(1).reduce((sum, [x, y], at) => sum + ring[at]![0] * y - x * ring[at]![1], 0)) / 2;
      const grown = row.weight >= 600 ? side + corpus.size * 0.03 : side;
      expect(area, row.name).toBeCloseTo(grown * grown, 9);
    }
  });
});
