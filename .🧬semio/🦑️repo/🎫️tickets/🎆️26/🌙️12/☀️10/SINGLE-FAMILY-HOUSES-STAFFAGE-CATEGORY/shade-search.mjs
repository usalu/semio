import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve("🎓️teaching/🏛️architecture/🧍️staffage");
const house = root + "/🔨️modules/🗂️catalog/🏠️house";
const folder = house + "/🌳️context/👥️staffage/📍️anchors";
const json = path => JSON.parse(readFileSync(path + "/🔣️.json", "utf8"));
const moduleAt = path => import(pathToFileURL(resolve(house, path, "🟦️.ts")).href);
const Ajv = createRequire(root + "/index.js")("ajv/dist/2020");
const validate = new Ajv().compile(json(folder + "/🧬️schema"));
const anchors = json(folder);
assert(validate(anchors), JSON.stringify(validate.errors));
assert.deepEqual(Object.keys(anchors).sort(), Object.keys(json(house + "/🌍️context")).sort());
const { evaluate } = await moduleAt("../../🧮️evaluation");
const { worldSolids } = await moduleAt("../🧊️volumes/🌓️silhouette");
const { sceneOf } = await moduleAt("🧊️model/🔦️scene");
const { point, inside, boundaryDistance } = await moduleAt("🗺️layout/📐️geometry");
const sites = json(house + "/🌍️context");
const { houseSun } = await moduleAt("../../🌍️climate/☀️solar");
for (const [id, anchor] of Object.entries(anchors)) {
  if (/street|courtyard|slope/.test(id)) continue;
  const { asset } = json(root + "/🗂️catalog/🏠️houses/" + id);
  const views = [50,100].map(denominator => {
    const {bones} = evaluate(asset, {kind:"pose", pose:asset.presentation.defaultPose}, {kind:"scale",scale:{denominator}});
    return sceneOf(worldSolids(asset,bones,denominator,"body"));
  });
  const targets = [6,7,8,9].flatMap(month => [11,12,13,14,15,16,17].flatMap(hour => {
    const {direction} = houseSun(sites[id],{year:2028,month,day:15,hour});
    return [1.1,1.65].map(h => [h,...direction.map(c=>c*50)]);
  }));
  function score([x,y,z],scene=views[0]) {
    return targets.filter(([h,u,v,w])=>scene.spans([x,y+h,z],[x+u,y+h+v,z+w]).some(s=>!/glaz|glass|net|wire|water/i.test(s.solid.material))).length;
  }
  function fits([x,y,z],support,cover,n) {
    for (let i=-n;i<=n;i++) for (let j=-n;j<=n;j++) {
      if(i*i+j*j>n*n) continue;
      const u=x+0.48*i/n,v=z+0.48*j/n;
      for(const scene of views) {
        const spans=scene.spans([u,y-.1,v],[u,y+4,v]);
        if(spans.some(s=>s.to>.100001 && s.from<2.2) || !spans.some(s=>s.solid.id===support && Math.abs(s.to-.1)<1e-6) || !spans.some(s=>s.solid.id===cover && s.from>=2.2)) return false;
      }
    }
    return true;
  }
  console.log(id,score(anchor.position));
  for (const storey of asset.building.storeys) for (const room of storey.layout.rooms) {
    if(!/loggia/.test(room.id)) continue;
    const ring=room.outline.map(point),y=storey.floorLevelM;
    const [ex,ey,ez]=sites[id].outlook.eye;
    const samples=[];
    const xs=ring.map(p=>p.x),zs=ring.map(p=>p.y);
    const step = id.startsWith("stacked") ? .05 : .15;
    for(let i=Math.ceil((Math.min(...xs)+.48)/step);i*step<=Math.max(...xs)-.48;i++) for(let j=Math.ceil((Math.min(...zs)+.48)/.25);j*.25<=Math.max(...zs)-.48;j++) {
      const x=+((step*i).toFixed(3)),z=j*.25,q=point([x,z]),dist=boundaryDistance(q,ring);
      if(!inside(q,ring)||dist<.48||Math.hypot(ex-x,ey-y-1.6,ez-z)<1)continue;
      const pos=[x,y,z],spans=views[0].spans([x,y-.1,z],[x,y+4,z]);
      const support=spans.find(s=>Math.abs(s.to-.1)<1e-6)?.solid.id,cover=spans.find(s=>s.from>=2.2)?.solid.id;
      if(!support||!cover||!fits(pos,support,cover,1))continue;
      samples.push({pos,support,cover,shade:score(pos),dist});
    }
    samples.sort((a,b)=>b.shade-a.shade || b.dist-a.dist);
    const best=[];
    for(const s of samples) {
      if(best.length>=4) break;
      if(best.some(b=>Math.hypot(s.pos[0]-b.pos[0],s.pos[2]-b.pos[2])<.6))continue;
      if(fits(s.pos,s.support,s.cover,10))best.push({...s,both:score(s.pos,views[1])});
    }
    console.log(storey.id,room.id,samples.length,JSON.stringify(best));
  }
}
