import {dir,out,clamp,position,native,limb,measure,readFileSync,writeFileSync,readdirSync,join,sampleClip,solveChain,Vector3} from "./animal-rig";
export function rhythm(asset,c){
 const legs=asset.anchors.filter(a=>c.contacts.some(q=>q.anchor===a.id)),frames=96,dt=c.durationS/frames;
 const ground=new Map();let maxSpeed=0,maxChange=0,maxHipSpeed=0,clearance=0;
 const angles=[];for(let i=0;i<frames+2;i++){
  const q=native(asset,c,i*dt),pts=legs.map(a=>q.point(a));
  for(let n=0;n<legs.length;n++){
   const id=legs[n].id,p=pts[n],old=ground.get(id),v=old?p.clone().sub(old.p).divideScalar(dt):null;
   if(v)maxSpeed=Math.max(maxSpeed,v.length());
   if(v&&old.v)maxChange=Math.max(maxChange,v.distanceTo(old.v)/dt);
   ground.set(id,{p,v});clearance=Math.max(clearance,p.y);
  }
  angles.push(q.s.offsets);
 }
 return {maxSpeed,maxChange,clearance};
}
