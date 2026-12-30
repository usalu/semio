/** 🔬 Select the baseline or reused triangulation evaluator for an isolated test. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import patch from "./ifc-reuse-triangulation-validation-patch.json";

/** 🔁 Reconstruct either exact evaluator from the matching checked source seams. */
export function registerIfcTriangulationVariant(root: string, optimized: boolean): void {
  const sources = new Map([
    [resolve(root, "geometry.ts"), { edits: patch.geometry, marker: "validatedTriangulatedSources=new Set<bigint>()" }],
    [resolve(root, "geometry", "triangulated.ts"), { edits: patch.triangulated, marker: "*validationSteps(requireSolid=true)" }],
  ]);
  Bun.plugin({
    name: "test-ifc-triangulation-variant",
    setup(builder) {
      const paths = [...sources.keys()].map(path => path.replace(/[.*+?^\$\{\}()|[\]\\]/g, "\\$&"));
      builder.onLoad({ filter: new RegExp("^(?:" + paths.join("|") + ")$", "u") }, async ({ path }) => {
        const source = sources.get(path);
        assert.ok(source);
        let contents = await Bun.file(path).text();
        const integrated = contents.includes(source.marker);
        const edits = optimized === integrated ? [] : optimized ? source.edits : source.edits.toReversed();
        for (const [before, after] of edits) {
          const [anchor, update] = optimized ? [before, after] : [after, before];
          assert.equal(contents.split(anchor!).length, 2, anchor);
          contents = contents.replace(anchor!, () => update!);
        }
        return { contents, loader: "ts" };
      });
    },
  });
}
