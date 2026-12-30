import { Box3, Ray, Vector3 } from "three";
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { houseSun } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌍️climate/☀️solar/🟦️.ts";
import { getHouseSite } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseScene } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts";
import { withHouseLandscape } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🏞️landscape/🟦️.ts";

for (const name of process.argv.slice(2)) {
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
    const roofs = meshes.filter(m=>m.id.startsWith("pv-roof-"));
    const panels = roofs.length ? roofs : meshes.filter(m=>m.id.startsWith("pv-"));
    for (const hour of month === 12 ? [12] : [10,12,15]) {
      const sun=houseSun(site,{...calendar,hour})!;
      const dir=new Vector3(...sun.direction).normalize();
      const obstructions = {} as Record<string,number>, counts = {} as Record<string,number>;
      let opaque=0,min=1,hits=0,landscape=0,back=0;
      for(const panel of panels) {
        const a=panel.vertex(0), b=panel.vertex(1), c=panel.vertex(2);
        const n=b.clone().sub(a).cross(c.clone().sub(a)).normalize();
        const incidence=n.dot(dir);
        min=Math.min(min,incidence);
        if(incidence<=0){back++;continue;}
        for(const u of [.08,.36,.64,.92])for(const v of [.08,.36,.64,.92]){
          const p=a.clone().lerp(b,u).addScaledVector(c.clone().sub(b),v).addScaledVector(n,.001);
          const ray = new Ray(p,dir);
          let obstacle="",near=Infinity,far=false,shade=false;
          for(const m of meshes) {
            if(m===panel || !ray.intersectsBox(m.bounds)) continue;
            for(let k=0;k<m.count;k+=3){
              const hit=ray.intersectTriangle(m.vertex(k),m.vertex(k+1),m.vertex(k+2),false,new Vector3());
              if(!hit) continue;
              const d=hit.distanceTo(p);
              if(d<.001)continue;
              if(m.id.startsWith("landscape-")){far=true;break;}
              if(!scene.materials.some(mat=>mat.id===m.material && (mat.opacity ?? 1)<1))shade=true;
              if(d<near){near=d;obstacle=m.id;}
            }
          }
          if(shade)opaque++;
          if(far)landscape++;
          if(obstacle){hits++;const cause=obstacle.replace(/^pv-roof-.*/,"other-panel");obstructions[cause]=(obstructions[cause]??0)+1;counts[panel.id]=(counts[panel.id]??0)+1;}
        }
      }
      console.log(JSON.stringify({name,month,hour,n:panels.length,roof:roofs.length,min:+min.toFixed(3),back,hits,opaque,landscape,obstructions,worst:Object.entries(counts).sort((a,b)=>b[1]-a[1]).slice(0,3)}));
    }
  }
}
