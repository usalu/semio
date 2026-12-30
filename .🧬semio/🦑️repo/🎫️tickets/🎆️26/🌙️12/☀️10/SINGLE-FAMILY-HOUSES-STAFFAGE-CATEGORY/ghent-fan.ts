import { Box3, Ray, Vector3 } from "three";
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { houseSun } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌍️climate/☀️solar/🟦️.ts";
import { getHouseSite } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseScene } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts";
import { withHouseLandscape } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🏞️landscape/🟦️.ts";

import check from "./ghent-fan.json";
import assert from "node:assert/strict";

const {name}=check;
{
  const id = name + "-house";
  const asset = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/" + id + "/🔣️.json", "utf8")).asset;
  const site = getHouseSite(id)!;
  for (const month of [3,6,12]) {
    const calendar = { year: 2026, month, day: 21, hour: 12 };
    const scene = withHouseLandscape(houseScene(asset, site, calendar, { snowM: 0, rainShare: 0, rainMm: 0, windMS: 2 }), undefined, true).asset;
    const state = evaluate(scene, {kind:"pose",pose:scene.presentation.defaultPose}, {kind:"scale",scale:{denominator:50}});
    const meshes = worldSolids(scene, state.bones, 50, "body").map(m => ({
      id:m.id, material:m.material, bounds:new Box3().setFromArray(m.positions), count:m.indices.length,
      vertex:(i:number) => new Vector3().fromArray(m.positions,3*m.indices[i]!)
    }));
    const panels = meshes.filter(m=>m.id.startsWith("pv-fan-"));
    assert.equal(panels.length,check.modules);
    const fixed=new Set(meshes.filter(m=>!m.id.includes("pv-fan-")&&m.id!=="solar-mast"));
    const origin=meshes.find(m=>m.id==="solar-mast")!.bounds.getCenter(new Vector3()).x;
    const candidates = [...check.x,origin];
    for (const hour of month === 12 ? [12] : [9,10,11,12,13,14,15,16]) {
      const sun=houseSun(site,{...calendar,hour})!;
      const dir=new Vector3(...sun.direction).normalize();
      const totals=[];
      for (const x of candidates){
        const offset=new Vector3(x-origin,0,0);
        let hits=0;
        for(const panel of panels) {
        const a=panel.vertex(0), b=panel.vertex(1), c=panel.vertex(2);
        const n=b.clone().sub(a).cross(c.clone().sub(a)).normalize();
        const incidence=n.dot(dir);
        if(incidence<=0)continue;
        for(const u of check.grid)for(const v of check.grid){
          const p=a.clone().lerp(b,u).addScaledVector(c.clone().sub(b),v).addScaledVector(n,.001);
          const ray = new Ray(p,dir);
          const shifted = new Ray(p.clone().add(offset),dir);
          const target=new Vector3();
          if(meshes.some(m=>{
            const testRay=fixed.has(m)?shifted:ray;
            if(m===panel || !testRay.intersectsBox(m.bounds)) return false;
            for(let k=0;k<m.count;k+=3){
              if(testRay.intersectTriangle(m.vertex(k),m.vertex(k+1),m.vertex(k+2),false,target)&&target.distanceTo(testRay.origin)>.001)return true;
            }
            return false;
          }))hits++;
        }
      }
      totals.push(hits);
      }
      console.log(month,hour,totals.join(" "));
      const limit=check.maxHits[month][month===12?0:hour-9];
      assert(totals.at(-1)!<=limit, `Month ${month}, hour ${hour}, expected at most ${limit} hits`);
    }
  }
}
