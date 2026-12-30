import assert from "node:assert/strict";
import { readFileSync } from 'node:fs';
import { Box3, Ray, Vector3 } from 'three';
import { evaluate } from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts';
import { worldSolids } from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts';
import { getHouseSite } from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts';
import { withHouseContext } from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts';
import { houseSun } from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌍️climate/☀️solar/🟦️.ts';
import fixture from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json';
const v=(p,i)=>new Vector3().fromArray(p,i*3);
for(const [id,form] of fixture.sites){
 if(id!=='twin-cantilever-house')continue;
 const raw=JSON.parse(readFileSync('🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/'+id+'/🔣️.json','utf8')).asset;
 const site=getHouseSite(id);
 for(const [month,day,hour] of [[3,21,12],[3,21,15],[6,21,10],[6,21,12],[6,21,15],[12,21,12]]){
  const asset=withHouseContext(raw,month,'walk');
  const state=evaluate(asset,{kind:'pose',pose:asset.presentation.defaultPose},{kind:'scale',scale:{denominator:50}});
  const worlds=worldSolids(asset,state.bones,50,'body');
  const meshes=worlds.map(w=>{const box=new Box3();for(let i=0;i<w.positions.length;i+=3)box.expandByPoint(new Vector3().fromArray(w.positions,i));return {...w,box}});
  const panels=meshes.filter(w=>w.id.startsWith(form?'pv-'+form+'-':'pv-roof-'));
  if(form) panels.push(...meshes.filter(w=>w.id.startsWith('pv-roof-')));
  const sun=houseSun(site,{year:2026,month,day,hour});if(!sun||sun.elevation<=0)continue;
  const dir=new Vector3(...sun.direction).normalize();
  const results=[];
  for(const pass of ['all','opaque']) for(const panel of panels.filter(x=>x.id.startsWith(process.argv[2]??'pv-roof-'))){
   const idx=panel.indices, pos=panel.positions;
   const a=v(pos,idx[0]),b=v(pos,idx[1]),c=v(pos,idx[2]);
   const normal=b.clone().sub(a).cross(c.clone().sub(a)).normalize();
   if(normal.y<=0)throw Error('wrong panel face '+panel.id+' '+normal.toArray());
   const incidence=normal.dot(dir); let blocked=0,total=0; const reasons={};
   if(incidence>0){for(let t=0;t<6;t+=3){const A=v(pos,idx[t]),B=v(pos,idx[t+1]),C=v(pos,idx[t+2]);for(let i=0;i<5;i++)for(let j=0;j<5-i;j++){
    const u=(i+1/3)/5,w=(j+1/3)/5;const pt=A.clone().multiplyScalar(1-u-w).addScaledVector(B,u).addScaledVector(C,w).addScaledVector(normal,0.001);
    const ray=new Ray(pt,dir);let near=Infinity,ob;
    for(const mesh of meshes){if(mesh===panel||(pass==='opaque' && asset.materials.some(m=>m.id===mesh.material && m.opacity!==undefined && m.opacity<1))||!ray.intersectsBox(mesh.box))continue;const ps=mesh.positions,is=mesh.indices;for(let k=0;k<is.length;k+=3){const hit=ray.intersectTriangle(v(ps,is[k]),v(ps,is[k+1]),v(ps,is[k+2]),false,new Vector3());if(hit){const d=hit.distanceTo(pt);if(d>0.001&&d<near){near=d;ob=mesh.id}}}}
    total++;if(ob){blocked++;reasons[ob]=(reasons[ob]??0)+1}
   }}}
   results.push({pass,id:panel.id,inc:+incidence.toFixed(3),blocked,total,reasons});
  }
  if(!process.argv[2]){
   const opaque=results.filter(s=>s.pass==="opaque");
   const budget={"3-12":10,"3-15":70,"6-10":32,"6-12":0,"6-15":0,"12-12":80};
   assert.equal(opaque.length,16);
   assert.ok(opaque.every(s=>s.inc>0&&s.total===30&&s.blocked<s.total));
   assert.ok(opaque.reduce((sum,s)=>sum+s.blocked,0)<=budget[month+"-"+hour]);
  }
  console.log(JSON.stringify({id,month,day,hour,elevation:sun.elevation,results}));
 }
}
