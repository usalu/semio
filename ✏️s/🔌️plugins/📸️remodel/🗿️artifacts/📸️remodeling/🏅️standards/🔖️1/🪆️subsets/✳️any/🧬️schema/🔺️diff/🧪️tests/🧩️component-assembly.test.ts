import { expect, test } from "bun:test";
import { z } from "zod";
import cases from "./🧫️component-assembly/🔣️.json";
import { applyRemodelingDiff, remodelingLane } from "../🟦️.ts";
import { defaultRemodelingScene, type RemodelingComponentAssembly } from "../../📸️snapshot/🟦️.ts";

const fixture = z.object({ cases: z.array(z.object({ id: z.string(), before: z.array(z.string()), after: z.array(z.string()), content: z.string() })) }).parse(cases);
test("assembly assignment and inverse retain shared mesh children", () => {
  for (const row of fixture.cases) {
    const assembly = (ids: string[]): RemodelingComponentAssembly | null => ids.length ? {
      schema: "remodeling.reusable-assembly.v1",
      components: ids.map(id => ({ id, name: id, mesh: { childId: row.content, target: { artifactId: "remodeling-mesh-content:1", dialect: { artifactKind: "s.stdio.semio", standard: "v1", subset: "mesh" } } } })),
      instances: [],
    } : null;
    const before = defaultRemodelingScene();
    before.componentAssembly = assembly(row.before);
    before.durableArtifacts[row.content] = { kind: "mesh", mime: null, width: 0, height: 0, chunks: [new Uint8Array([1])] };
    const inverse = remodelingLane({ componentAssembly: { value: structuredClone(before.componentAssembly) } });
    const after = applyRemodelingDiff(remodelingLane({ componentAssembly: { value: assembly(row.after) } }), before);
    expect(after.componentAssembly).toEqual(assembly(row.after));
    expect(after.durableArtifacts).toEqual(before.durableArtifacts);
    expect(applyRemodelingDiff(inverse, after)).toEqual(before);
  }
});
