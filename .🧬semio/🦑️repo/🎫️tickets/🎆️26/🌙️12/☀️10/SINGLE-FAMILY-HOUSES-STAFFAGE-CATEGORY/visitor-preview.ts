import assert from "node:assert/strict";
import { Vector3, Box3 } from "three";
import { readFileSync } from "node:fs";
import cases from "./visitor-cases.json";
import { visitorFigure } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🧍️visitor/🟦️.ts";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const {asset} = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/corner-football-house/🔣️.json","utf8"));
const state = evaluate(asset,{kind:"pose", pose:asset.presentation.defaultPose},{kind:"scale",scale:{denominator:50}});
import sharp from "sharp";
const paths = [];
let cell=0;
const poses = new Set();
for(const [activity,outfit,sport,umbrella,...parts] of cases){
  for (const yaw of [0,Math.PI/2,2.4,-1.7]) {
  const c=Math.cos(yaw),s=Math.sin(yaw);
  const at = (x,y,z)=>[x*c-z*s+13,y+1,z*c+x*s-6];
  const {solids} = visitorFigure({activity,outfit,sport,umbrella,at,paint:c=>c});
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
  if(!yaw){
    const U=cell%4*210+83, V=Math.floor(cell/4)*270+249;
    const project=(x,y,z)=>[U+93*(.88*(x-13)-.475*(z+6)),V-93*(y-1)+13*(.475*(x-13)+.88*(z+6)),.475*(x-13)+.88*(z+6)+.14*(y-1)];
    const tris=[];
    for(const body of bodies){
      const color=solids.find(o=>o.id===body.id).material;
      for(let i=0;i<body.indices.length;i+=3){
        const pts=[0,1,2].map(k=>{const n=body.indices[i+k]*3;return project(...body.positions.slice(n,n+3))});
        tris.push({z:pts.reduce((a,b)=>a+b[2],0),path:'<path d="M'+pts.map(([x,y])=>x.toFixed(2)+','+y.toFixed(2)).join('L')+'Z" stroke="'+color+'" stroke-width=".6" fill="'+color+'"/>'});
      }
    }
    paths.push(...tris.sort((a,b)=>a.z-b.z).map(x=>x.path)); cell++;
  }
  }
}
assert.equal(poses.size,cases.length);

console.log((await sharp(Buffer.from('<svg width="840" height="810" xmlns="http://www.w3.org/2000/svg"><rect width="840" height="810" fill="white"/>'+paths.join("")+'</svg>')).png().toBuffer()).toString("base64"));
