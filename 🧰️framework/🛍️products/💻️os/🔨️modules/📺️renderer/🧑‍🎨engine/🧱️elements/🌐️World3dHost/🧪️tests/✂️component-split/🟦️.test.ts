/** ✂️ Solids with owned topology share draws like any other mesh; only the picked and hovered ones are split off while components are picked. */
import { worldInstanceOpacityRequiresNodeV1 } from "../../🎨️mesh-render/🌫️instance-opacity/🟦️.ts";
import { describe, expect, it } from "vitest";
import { planWorldInstanceDraws, worldComponentSplitIds } from "../../🧱️instance-layers/🧩️instance-batches/🟦️.ts";

const scene = (count: number) => Array.from({ length: count }, (_, index) => ({ id: `box-${index}`, meshId: `box-${index}`, componentSource: { handle: `h${index}`, revision: "r" } }));
const nodes = (count: number, componentMode: boolean, held: readonly string[], hovered: string | null) => {
  const split = worldComponentSplitIds({ componentMode, held, hovered: [hovered], shown: [] });
  const instances = scene(count);
  const plan = planWorldInstanceDraws(instances, { structural: () => false, transient: (instance) => split.has(instance.id), bakeable: () => true });
  return { detailed: plan.detailed.map((index) => instances[index]!.id), drawnTogether: plan.merged.length - plan.suppressed.size + plan.batches.reduce((sum, batch) => sum + batch.indexes.length, 0) };
};

describe("component split", () => {
  for (const count of [1000, 5000]) {
    it(`draws ${count} solids together while whole objects are picked`, () => {
      expect(nodes(count, false, ["box-3"], "box-7")).toEqual({ detailed: [], drawnTogether: count });
    });

    it(`splits only the held and hovered of ${count} solids while components are picked`, () => {
      expect(nodes(count, true, ["box-3"], "box-7")).toEqual({ detailed: ["box-3", "box-7"], drawnTogether: count - 2 });
    });
  }

  it("splits a solid whose components are shown in any mode", () => {
    expect([...worldComponentSplitIds({ componentMode: false, held: ["a"], hovered: ["b"], shown: [new Set(["c"]), ["d"]] })]).toEqual(["c", "d"]);
  });
});

it("keeps translucent instances individually drawn without removing opaque peers", () => {
  const instances=Array.from({length:600},(_,i)=>({id:`item-${i}`,meshId:"shared",opacity:i===3?0.35:1}));
  const plan=planWorldInstanceDraws(instances,{structural:item=>worldInstanceOpacityRequiresNodeV1(item.opacity),transient:()=>false,bakeable:()=>true});
  expect(plan.detailed).toEqual([3]);
  expect(plan.batches.reduce((n,b)=>n+b.indexes.length,0)+plan.merged.length).toBe(599);
});
