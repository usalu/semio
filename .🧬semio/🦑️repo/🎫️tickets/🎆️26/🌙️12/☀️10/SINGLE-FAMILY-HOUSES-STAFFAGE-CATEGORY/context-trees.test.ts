import { test, expect } from "bun:test";
import { Vector2, Vector3 } from "three";
import { getHouseSite } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseContext } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import data from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";

for (const [id] of data.sites) test(id, () => {
  const tree = getHouseSite(id)!.garden.plants.tree;
  const form = data.treeScaffolds.find(a=>a.species===tree.scientificName)!;
  const warm = houseContext({ id },7), cold = houseContext({ id },1);
  const trunks = warm.solids.filter(s=>s.id.endsWith("-trunk"));
  expect(trunks.length).toBeGreaterThan(0);
  for (const trunk of trunks) {
    const prefix = trunk.id.slice(0,-6);
    const branches = warm.solids.filter(s=>s.id.startsWith(prefix+"-fork-"));
    expect(branches.length).toBe(form.limbs);
    const shape = warm.plan.find(p=>p.id===prefix)!;
    for (const [i, branch] of branches.entries()) {
      const tip = warm.solids.find(s=>s.id===prefix+"-tip-"+i)!;
      expect(new Vector3(...tip.p0).distanceTo(new Vector3(...branch.p1))).toBeLessThan(1e-8);
      expect(tip.p1[1]<tip.p0[1]).toBe(form.drooping);
      expect(cold.solids.find(s=>s.id===tip.id)).toEqual(tip);
    }
    const crowns = warm.solids.filter(s=>s.id.startsWith(prefix+"-crown-"));
    expect(crowns.length).toBe(form.limbs+1);
    for(const point of shape.points){
      const offset = crowns.map(c=>new Vector2(...point).distanceTo(new Vector2(c.transform.translation[0],c.transform.translation[2]))-c.radii[0]);
      expect(Math.abs(Math.min(...offset))).toBeLessThan(1e-6);
    }
    if(tree.habit==="deciduous"){
      expect(cold.solids.some(s=>s.id.startsWith(prefix+"-crown-"))).toBeFalse();
      expect(cold.plan.filter(p=>p.id.startsWith(prefix+"-fork-")&&!p.filled).length).toBe(form.limbs);
    }
  }
});
