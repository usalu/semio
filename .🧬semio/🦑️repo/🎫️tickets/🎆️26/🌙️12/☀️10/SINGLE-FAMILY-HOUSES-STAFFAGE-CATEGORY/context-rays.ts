import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { Ray, Vector3 } from "three";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { sceneOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🧊️model/🔦️scene/🟦️.ts";
import { getHouseSite, houseViewVector } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { withHouseContext } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { withHouseLandscape } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🏞️landscape/🟦️.ts";

const eyes={
  "corner-football": [1.1,5,0.8],
  "courtyard-pool": [19.9,2.50,6.75],
  "garden-veranda": [3.8,2.58,0.7],
  "hillside-badminton": [1.2,10.75,-11],
  "slope-cantilever": [9.45,4.95,0.7],
  "stacked-box": [-1.5,-1.15,-5.7],
  "street-court": [-11.6,1.75,0],
  "twin-cantilever": [7.50,5,8.52]
};
const selected = process.argv.slice(2);
const denominator=Number(selected.find(s=>s.startsWith("scale="))?.slice(6)??50);
for(const [name,expected] of Object.entries(eyes)){
  if(selected.length && !selected.some(a=>name.startsWith(a)))continue;
  const id=name+"-house";
  const raw = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/"+id+"/🔣️.json", "utf8")).asset;
  const site=getHouseSite(id), [fx,fz]=houseViewVector(site);
  const {eye, support, label, depressionDeg} = site.outlook;
  const [x,y,z] = eye;
  assert.deepEqual(eye,expected);
  assert.ok(label.en.trim() && label.de.trim() && label.en !== label.de);
  assert.equal(depressionDeg,({"hillside-badminton":25,"slope-cantilever":25,"street-court":8,"twin-cantilever":12})[name]??5);
  const local=withHouseContext(raw,7,"walk"), asset=withHouseLandscape(local,undefined,true).asset;
  const state=evaluate(asset,{kind:"pose",pose:asset.presentation.defaultPose},{kind:"scale",scale:{denominator}});
  const worlds=worldSolids(asset,state.bones,denominator,"body");
  const scene=sceneOf(worlds);
  if(denominator!==50 || selected.includes("probe")){
    for (const shift of [0,0.5,2.1,2.5,2.65]) {
      const e=[x+fx*shift,y,z+fz*shift];
      console.log(shift,scene.column(e[0],e[2]).filter(a=>a.from<y).sort((a,b)=>b.to-a.to).slice(0,1).map(s=>[s.solid.id,s.to]),scene.spans(e,[e[0]+fx*45,y-45*Math.tan(depressionDeg*Math.PI/180),e[2]+fz*45]).map(s=>s.solid.id).slice(0,3));
    }
    const target=[x+fx*45,y-45*Math.tan(depressionDeg*Math.PI/180),z+fz*45];
    console.log(id,denominator,scene.column(x,z).map(s=>[s.solid.id,s.from,s.to]).slice(-5),scene.spans(eye,target).map(s=>[s.solid.id,s.from,s.to]).slice(0,6));
    continue;
  }
  const target=scene.column(x,z).filter(a=>a.from<y).sort((a,b)=>b.to-a.to)[0];
  assert.equal(target.solid.id,support);
  const ray = new Ray(new Vector3(...eye),new Vector3(0,-1,0));
  const {positions,indices} = target.solid;
  let distance = Infinity;
  for(let i=0;i<indices.length;i+=3){
    const vertex = j=>new Vector3().fromArray(positions,3*indices[i+j]);
    const hit = ray.intersectTriangle(vertex(0),vertex(1),vertex(2),false,new Vector3());
    if(hit)distance=Math.min(distance,y-hit.y);
  }
  assert.ok(Math.abs(distance - (y-target.to))<0.001);
  assert.ok(Math.abs(distance - (name==="hillside-badminton" ? 1.65 : 1.60))<0.001);
  const end = [x+fx*45,y-45*Math.tan(depressionDeg*Math.PI/180),z+fz*45];
  const principal=scene.spans(eye,end);
  if(name==="twin-cantilever"){
    assert.deepEqual(principal.map(a=>a.solid.material),["landscape-water"]);
    const waterDistance=(y+1.55)/Math.sin(depressionDeg*Math.PI/180);
    assert.ok(Math.abs(principal[0]!.from-waterDistance)<0.001);
  } else assert.deepEqual(principal.filter(a=>!/^landscape-(relief|foothill|plain)/.test(a.solid.material)&&!a.solid.id.startsWith("landscape-allotment-")).map(a=>a.solid.id),[]);
  if(name==="street-court")assert.equal(principal[0]?.solid.id,"landscape-allotment-34");
  const col=scene.column(x,z).filter(a=>a.to<y).sort((a,b)=>b.to-a.to).slice(0,2).map(s=>s.solid.id+"@"+s.to.toFixed(3));
  const trace = (dx,dy,dz,d) => scene.spans(eye,[x+dx*d,y+dy*d,z+dz*d]).map(a=>a.solid.id+"@"+a.from.toFixed(2)).slice(0,4);
  console.log(name,eye,col.join(","),"rear",trace(-fx,0,-fz,10).join(","),"front",trace(fx,0,fz,45).join(","));
  for (const pitch of [0,-5,-12]){
    const results=[];
    for (const yaw of [-15,-8,0,8,15]){
      const u=Math.tan(yaw*Math.PI/180),v=Math.tan(pitch*Math.PI/180);
      results.push(trace(fx-fz*u,v,fz+fx*u,45)[0]??"-");
    }
    console.log("pitch",pitch,results.join(" "));
  }
}
