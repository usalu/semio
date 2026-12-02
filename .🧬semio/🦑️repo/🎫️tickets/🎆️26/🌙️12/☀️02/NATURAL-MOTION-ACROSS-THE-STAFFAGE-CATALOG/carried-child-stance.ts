/** 👨‍👧 Roll from heel strike onto a planted forefoot and lift the sole clear while carrying the child. */
import {out,join,readFileSync,writeFileSync,native,position,solveChain,clamp} from "./animal-rig";
import {humans,screen} from "./static-work-support";import {fit,overrides} from "./support-ik";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
const ease=u=>u*u*(3-2*u);
for(const [slug,id] of [["parent-carrying-toddler","walk-carrying"],["parent-with-child-on-shoulders","walk-with-child-on-shoulders"]]){
 const file=join(humans,slug,"🔣️.json"),raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),a=doc.asset,c=a.clips.find(k=>k.id===id),cc=structuredClone(c),bones=Object.fromEntries(a.rig.bones.map(b=>[b.id,b])),poses=Object.fromEntries(a.poses.map(p=>[p.id,p]));
 const at=id=>a.anchors.find(x=>x.id===id),start=native(a,c,0),origin=start.point(at("heel-l")).x,stride=c.advanceM;
 const times=[...new Set([...Array.from({length:48},(_,i)=>+(i/48).toFixed(7)),...c.contacts.flatMap(s=>[s.fromS,s.toS]).filter(x=>x<1)])].sort((a,b)=>a-b);
 cc.keys=[];
 for(const t of times){const sample=native(a,c,t).s,root={...sample.root,x:stride*t,y:start.s.root.y-.057+.017*Math.sin(2*Math.PI*t)**2},offsets=sample.offsets;
  for(const [side,shift] of [["l",0],["r",.5]]){
   const f=t-shift,cycle=Math.floor(f),p=f-cycle,startX=origin+stride*(shift+cycle),heel=at("heel-"+side),toe=at("contact-"+side),length=Math.hypot(toe.x-heel.x,toe.y-heel.y);
   let pitch=0,x=startX,y=0;
   if(p<.06)pitch=17*(1-ease(p/.06));
   else if(p>=.36&&p<=.62){pitch=-30*ease((p-.36)/.26);x+=length*(1-Math.cos(pitch*Math.PI/180));y=-length*Math.sin(pitch*Math.PI/180);}
   else if(p>.62){const u=(p-.62)/.38,w=ease(u);pitch=-30+47*w;x+=length*(1-Math.cos(Math.PI/6))*(1-w)+stride*w;y=length*.5*(1-w)+.106*Math.sin(Math.PI*u)**2;}
   const z=start.point(heel).z,target=[new (start.point(heel).constructor)(x,y,z),new (start.point(heel).constructor)(x+length*Math.cos(pitch*Math.PI/180),y+length*Math.sin(pitch*Math.PI/180),z)];
   const params=["thigh","shank","foot"].map(n=>[n+"-"+side,"angleDeg"]);fit(bones,offsets,params,()=>{const fr=solveChain(a.rig,offsets,root);return [heel,toe].flatMap((q,i)=>position(fr[q.bone].frame,q).sub(target[i]).toArray())});
  }
  const pose=poses[c.keys.findLast(k=>k.t<=t).pose];cc.keys.push({t,pose:pose.id,ease:"smooth",bones:overrides(offsets,pose)});
 }
 a.clips[a.clips.indexOf(c)]=cc;writeFileSync(join(out,slug+"-walk.json"),JSON.stringify(cc));const rows=screen(a,cc),err=validateAsset(a);console.log(slug,rows,err.map(x=>[x.code,x.data?.bone]));
 if(err.length||rows.some(([id,x,y])=>x>6||y>6))continue;
 if(process.argv.includes("--apply")){if(raw!==readFileSync(file,"utf8"))throw Error("Changed "+slug);writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));}
}
