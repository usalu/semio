import { readFileSync } from 'node:fs';
import { Box3, Ray, Vector3 } from 'three';
import { evaluate } from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts';
import { worldSolids } from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts';
import { getHouseSite } from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts';
import { houseContext, withHouseContext } from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts';
import { houseSun } from '../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌍️climate/☀️solar/🟦️.ts';
import check from './rack-check.json';
const v=(p,i)=>new Vector3().fromArray(p,i*3);
for(const [id,count] of Object.entries(check.sites)){
 const raw=JSON.parse(readFileSync('🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/'+id+'/🔣️.json','utf8')).asset;
 const site=getHouseSite(id);
 const {solids,plan}=houseContext(raw,3);
 let edge=Infinity,drain=Infinity;
 for (const p of solids.filter(s=>s.id.startsWith('pv-roof-'))){
   const [minX,maxX,minZ,maxZ,h]=check.roofBounds[id][Number(p.id.split('-')[2])];
   const box=new Box3().setFromPoints(p.vertices.map(v=>new Vector3(...v)));
   edge=Math.min(edge,box.min.x-minX,maxX-box.max.x,box.min.z-minZ,maxZ-box.max.z,box.min.y-h);
   for(const [x,z] of check.drains[id]??[])drain=Math.min(drain,box.distanceToPoint(new Vector3(x,box.min.y,z))-0.1);
   const mount=solids.find(s=>s.id==='mount-'+p.id);
   const center=p.vertices.slice(0,4).reduce((s,v)=>s.add(new Vector3(...v)),new Vector3()).multiplyScalar(.25);
   if(mount.p0[1]!==h||center.clone().setY(h).distanceTo(new Vector3(...mount.p0))>1e-6||Math.abs(center.distanceTo(new Vector3(...mount.p1))-.065)>1e-6)throw Error(p.id);
   const face=plan.find(s=>s.id===p.id);
   if(JSON.stringify(face.points)!==JSON.stringify(p.vertices.slice(0,4).map(([x,,z])=>[x,z])))throw Error(p.id);
 }
 console.log(id,edge,drain);
 if(edge<0.05||drain<0.1)throw Error(id);
 for(const [month,hour] of check.windows){
  const day=21;
  const asset=withHouseContext(raw,month,'walk');
  const state=evaluate(asset,{kind:'pose',pose:asset.presentation.defaultPose},{kind:'scale',scale:{denominator:50}});
  const worlds=worldSolids(asset,state.bones,50,'body');
  const meshes=worlds.map(w=>{const box=new Box3();for(let i=0;i<w.positions.length;i+=3)box.expandByPoint(new Vector3().fromArray(w.positions,i));return {...w,box}});
  const panels=meshes.filter(w=>w.id.startsWith('pv-roof-'));
  if(panels.length!==count)throw Error(id);
  const sun=houseSun(site,{year:2026,month,day,hour});if(!sun||sun.elevation<=0)throw Error(id);
  const dir=new Vector3(...sun.direction).normalize();
  const results=[];
  for(const panel of panels){
   const idx=panel.indices, pos=panel.positions;
   const a=v(pos,idx[0]),b=v(pos,idx[1]),c=v(pos,idx[2]);
   const normal=b.clone().sub(a).cross(c.clone().sub(a)).normalize();
   if(normal.y<=0)throw Error('wrong panel face '+panel.id+' '+normal.toArray());
   const incidence=normal.dot(dir); let blocked=0,total=0; const reasons={};
   if(incidence>0){for(let t=0;t<6;t+=3){const A=v(pos,idx[t]),B=v(pos,idx[t+1]),C=v(pos,idx[t+2]);for(let i=0;i<5;i++)for(let j=0;j<5-i;j++){
    const u=(i+1/3)/5,w=(j+1/3)/5;const pt=A.clone().multiplyScalar(1-u-w).addScaledVector(B,u).addScaledVector(C,w).addScaledVector(normal,0.001);
    const ray=new Ray(pt,dir);let near=Infinity,ob;
    for(const mesh of meshes){if(mesh===panel||!ray.intersectsBox(mesh.box))continue;const ps=mesh.positions,is=mesh.indices;for(let k=0;k<is.length;k+=3){const hit=ray.intersectTriangle(v(ps,is[k]),v(ps,is[k+1]),v(ps,is[k+2]),false,new Vector3());if(hit){const d=hit.distanceTo(pt);if(d>0.001&&d<near){near=d;ob=mesh.id}}}}
    total++;if(ob){blocked++;reasons[ob]=(reasons[ob]??0)+1}
   }}}
   results.push({id:panel.id,inc:+incidence.toFixed(3),blocked,total,reasons});
  }
  const inc=Math.min(...results.map(r=>r.inc));
  const shaded=results.filter(r=>r.blocked>0);
  const hits=shaded.reduce((s,r)=>s+r.blocked,0);
  console.log(id,month,hour,inc,shaded.length,hits,JSON.stringify(shaded[0]?.reasons??{}));
  if(inc<check.minimumIncidence||hits&&check.clearWindows.some(([m,h])=>month===m&&hour===h))process.exitCode=1;
 }
}
