/** 🚶 Place the two soles in successive steps as the shoulder presses into and leaves the wall. */
import {join,readFileSync,writeFileSync,solveChain,position,native,clamp} from "./animal-rig";
import {humans,screen} from "./static-work-support";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
const file=join(humans,"leaning-person","🔣️.json"),raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),a=doc.asset,c=a.clips.find(k=>k.id==="push-off"),cc=structuredClone(c);
const initial=native(a,c,0),bones=Object.fromEntries(a.rig.bones.map(b=>[b.id,b])),poses=Object.fromEntries(a.poses.map(p=>[p.id,p]));
const at=id=>a.anchors.find(x=>x.id===id),wall=at("wall-shoulder"),startWall=initial.point(wall);
const round=x=>+x.toFixed(5),ease=u=>u*u*(3-2*u),endPos={"l":.13,"r":.14},steps={"l":[1.45,1.98],"r":[2,2.52]};
cc.contacts=[...["l","r"].flatMap(side=>["heel","contact"].flatMap(loc=>[{anchor:loc+"-"+side,fromS:0,toS:steps[side][0]},{anchor:loc+"-"+side,fromS:steps[side][1],toS:c.durationS}])),...c.contacts.filter(s=>s.anchor==="wall-shoulder")];
cc.rootMotion="plant";
for(const [side,label,de] of [["l","Left","Linker"],["r","Right","Rechter"]])for(const [i,t] of steps[side].entries())cc.events.push({t,kind:i?"contact-on":"contact-off",target:"heel-"+side,title:{en:label+(i?" foot lands":" foot lifts"),de:de+(i?" Fuß setzt auf":" Fuß hebt ab")}});
cc.events.sort((l,r)=>l.t-r.t);
const times=[...new Set([0,.8,1.4,1.45,1.98,2,2.4,2.52,3.5,...Array.from({length:34},(_,i)=>round(.8+i*.055))])].sort((a,b)=>a-b);
cc.keys=[];let releaseX=0,releaseY=0;
for(const t of times){
 const src=native(a,c,t),s=src.s,pose=poses[c.keys.findLast(k=>k.t<=t).pose],root={...s.root};
 const origWall=src.point(wall);if(t<=1.4){root.x+=startWall.x-origWall.x;root.y+=startWall.y-origWall.y;if(t===1.4){releaseX=root.x;releaseY=root.y;}}
 else {const u=ease(clamp((t-1.4)/1.12,0,1));root.x=releaseX+(.434-releaseX)*u;root.y=releaseY+(.905-releaseY)*u-.022*Math.sin(u*Math.PI);}
 s.offsets.pelvis.angleDeg+=root.angleDeg-(pose.root?.angleDeg??0);root.angleDeg=pose.root?.angleDeg??0;
 for(const side of ["l","r"]){
  const [from,to]=steps[side],w=clamp((t-from)/(to-from),0,1),height=.068*Math.sin(Math.PI*w)**2;
  const ids=["thigh","shank","foot"].map(n=>n+"-"+side),sites=["heel","contact"].map(n=>at(n+"-"+side));
  const targets=sites.map(p=>{const target=initial.point(p);target.x+=endPos[side]*ease(w);target.y=height;return target});
  s.offsets[ids[0]].angleDeg+=10;s.offsets[ids[1]].angleDeg-=20;s.offsets[ids[2]].angleDeg+=10;
  const metric=()=>{const f=solveChain(a.rig,s.offsets,root);return sites.flatMap((p,i)=>{const v=position(f[p.bone].frame,p).sub(targets[i]);return [v.x,v.y]})};
  const dot=(a,b)=>a.reduce((n,x,i)=>n+x*b[i],0);
  for(let iter=0;iter<45;iter++){
   const v=metric(),prev=ids.map(id=>s.offsets[id].angleDeg);if(dot(v,v)<1e-10)break;
   const J=ids.map((id,i)=>{s.offsets[id].angleDeg+=.01;const w=metric();s.offsets[id].angleDeg=prev[i];return w.map((x,j)=>(x-v[j])/.01)});
   const m=J.map((r,i)=>[...J.map((q,j)=>dot(r,q)+(i===j?1e-7:0)),-dot(r,v)]);
   for(let i=0;i<3;i++){const d=m[i][i];for(let j=i;j<4;j++)m[i][j]/=d;for(let k=0;k<3;k++)if(k!==i){const f=m[k][i];for(let j=i;j<4;j++)m[k][j]-=f*m[i][j];}}
   for(const [i,id] of ids.entries())s.offsets[id].angleDeg=clamp(prev[i]+clamp(m[i][3],-8,8),bones[id].joint.minDeg,bones[id].joint.maxDeg);
  }
 }
 const patch={};
 for(const [id,o] of Object.entries(s.offsets)){
  const fields=Object.fromEntries(Object.entries(o).filter(([attr,x])=>Math.abs(x-(pose.bones[id]?.[attr]??0))>.00001).map(([k,x])=>[k,round(x)]));if(Object.keys(fields).length)patch[id]=fields;
 }
 cc.keys.push({t,pose:pose.id,ease:"smooth",bones:patch});
}
a.clips[a.clips.indexOf(c)]=cc;console.log(screen(a,cc));const errors=validateAsset(a);console.log(errors);
const values=screen(a,cc);if(errors.length||values.some(([id,x,y,dy])=>id==="wall-shoulder"?x>5||dy>6:x>6||y>6))process.exit(1);
if(process.argv.includes("--apply")){if(raw!==readFileSync(file,"utf8"))throw Error("Asset changed");writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));}
