import assert from "node:assert/strict";
import { Vector3, Box3 } from "three";
import { readFileSync } from "node:fs";
import cases from "./visitor-cases.json";
import { visitorFigure } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🧍️visitor/🟦️.ts";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const {asset} = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/corner-football-house/🔣️.json","utf8"));
const state = evaluate(asset,{kind:"pose", pose:asset.presentation.defaultPose},{kind:"scale",scale:{denominator:50}});
let worst = 0;
const poses = new Set();
for(const [activity,outfit,sport,umbrella,...parts] of cases){
  for (const yaw of [0,Math.PI/2,2.4,-1.7]) {
  const c=Math.cos(yaw),s=Math.sin(yaw);
  const at = (x,y,z)=>[x*c-z*s+13,y+1,z*c+x*s-6];
  const {solids,footprint} = visitorFigure({activity,outfit,sport,umbrella,at,paint:c=>c});
  const get = part => solids.find(s=>s.id==="visitor-"+part);
  for(const name of parts) assert.ok(get(name),activity+" "+name);
  assert.equal(!!get("umbrella"),umbrella);
  assert.equal(new Set(solids.map(s=>s.id)).size,solids.length);
  const hands = [];
  for(const side of ["left","right"]){
    const hand=get("hand-"+side).transform.translation;
    hands.push(hand);
    for(const limb of ["sleeve","forearm","thigh","calf"]){
      const {p0,p1}=get(limb+"-"+side);
      const length = new Vector3(...p0).distanceTo(new Vector3(...p1));
      assert.ok(limb==="thigh"||limb==="calf"?length>=.34&&length<=.47:length>=.205&&length<=.355,[activity,sport,limb,side,length].join(" "));
    }
    assert.deepEqual(hand,get("forearm-"+side).p1);
  }
  if(!yaw)poses.add(JSON.stringify(hands));
  const variant = {...asset,volumes:{50:{...asset.volumes[50],body:solids}}};
  const bodies=worldSolids(variant,state.bones,50,"body");
  const bounds = id=>new Box3().setFromArray(bodies.find(s=>s.id==="visitor-"+id).positions);
  const mesh = umbrella ? bounds("umbrella") : bounds("jacket").union(bounds("sleeve-left")).union(bounds("sleeve-right"));
  assert.ok(footprint?.length>=12);
  const marker = new Box3().setFromPoints(footprint.map(([x,z])=>new Vector3(x,0,z)));
  for(const corner of ["min","max"]) for(const axis of ["x","z"]){
    const error = Math.abs(marker[corner][axis]-mesh[corner][axis]);
    worst = Math.max(worst,error);
    assert.ok(error < 0.012,[activity,yaw,corner,axis,error].join(" "));
  }
  for(const [i,[x,z]] of footprint.entries()){
    const [a,b]=footprint[(i+1)%footprint.length];
    const [u,v]=footprint[(i+2)%footprint.length];
    assert.ok((a-x)*(v-b)-(b-z)*(u-a)>0);
  }
  for(const s of bodies) assert.ok(s.positions.length && s.positions.every(Number.isFinite),s.id);
  for(const side of ["left","right"])assert.ok(Math.abs(bounds("shoe-"+side).min.y-1)<.01);
  if(umbrella) assert.ok(bounds("umbrella").min.y>bounds("head").max.y);
  const held = umbrella?"grip":({garden:"handle-front",harvest:"handle-front",rest:"bottle",indoor:"book-right",play:({badminton:"racket",basketball:"basketball",football:null})[sport]??(!sport?"disc":null)})[activity];
  if(held) assert.ok(bounds("hand-right").intersectsBox(bounds(held)),held);
  if(activity==="indoor"){
    for(const side of ["left","right"]){
      assert.ok(bounds("book-"+side).intersectsBox(bounds("binding")));
      assert.ok(bounds("book-"+side).intersectsBox(bounds("hand-"+side)));
    }
  }
  if(!yaw)console.log(activity,outfit,sport,umbrella,solids.length);
  }
}
assert.equal(poses.size,cases.length);

console.log("Maximum plan extent error in metres",worst);
