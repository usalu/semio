/** 🚧 Press and rock the breaker around its point, with both hands on the horizontal bar and both feet supporting the worker. */
import {join,readFileSync,writeFileSync,native,position,solveChain,Vector3} from "./animal-rig";
import {humans,screen} from "./static-work-support";import {fit,overrides} from "./support-ik";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
const file=join(humans,"worker-with-jackhammer","🔣️.json"),raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),a=doc.asset,c=a.clips.find(k=>k.id==="break-and-rock"),cc=structuredClone(c),bones=Object.fromEntries(a.rig.bones.map(b=>[b.id,b])),poses=Object.fromEntries(a.poses.map(p=>[p.id,p]));
const at=id=>a.anchors.find(x=>x.id===id),start=native(a,c,0),tip=at("chisel-tip"),plant=start.point(tip),targets={};
plant.y=0;
for(const side of ["l","r"]){
 const heel=start.point(at("heel-"+side));heel.y=0;if(side==="r")heel.x+=.10;
 const toe=heel.clone();toe.x+=at("contact-"+side).x-at("heel-"+side).x;
 targets[side]=[heel,toe];
}
cc.keys=[];
for(const t of [...new Set([...Array.from({length:51},(_,i)=>+(i*.08).toFixed(3)),...c.keys.map(k=>k.t)])].sort((a,b)=>a-b)){
 const s=native(a,c,t).s,root={...s.root,y:.895+.006*Math.cos(t*Math.PI)},offsets=s.offsets,frames=()=>solveChain(a.rig,offsets,root),orig=frames().breaker.frame;
 for(const side of ["l","r"]){
  const sites=[at("heel-"+side),at("contact-"+side)];
  fit(bones,offsets,["thigh","shank","foot"].map(n=>[n+"-"+side,"angleDeg"]),()=>{const f=frames();return sites.flatMap((p,i)=>position(f[p.bone].frame,p).sub(targets[side][i]).toArray())});
 }
 const future=plant.clone().addScaledVector(new Vector3(...orig.u),-.96);
 offsets.breaker.angleDeg=0;
 const arms=side=>["clavicle","upper-arm","forearm","hand"].flatMap(n=>["angleDeg","abductionDeg","twistDeg"].map(k=>[n+"-"+side,k]));
 fit(bones,offsets,arms("r"),()=>{const f=frames().breaker.frame;return [...position(f,tip).sub(plant).toArray(),...new Vector3(...f.o).sub(future).toArray(),...new Vector3(...f.v).sub(new Vector3(...orig.v)).multiplyScalar(.055).toArray()]});
 const hand=at("grip-l"),grip=position(frames().breaker.frame,{x:0,y:.26,z:0});
 fit(bones,offsets,arms("l"),()=>position(frames()[hand.bone].frame,hand).sub(grip).toArray());
 const pose=poses[c.keys.findLast(k=>k.t<=t).pose];cc.keys.push({t,pose:pose.id,ease:"smooth",bones:overrides(offsets,pose)});
}
a.clips[a.clips.indexOf(c)]=cc;const rows=screen(a,cc),err=validateAsset(a);let gap=0,tilts=[];
for(let i=0;i<=120;i++){const t=4*i/120,q=native(a,cc,t),f=solveChain(a.rig,q.s.offsets,q.s.root).breaker.frame;tilts.push(Math.atan2(f.u[0],-f.u[1])*180/Math.PI);for(const [side,y] of [["l",.26],["r",-.26]])gap=Math.max(gap,position(f,{x:0,y,z:0}).distanceTo(q.point(at("grip-"+side))));}
console.log(rows,"hand gaps",gap,"tilt range",Math.min(...tilts),Math.max(...tilts),err.map(x=>[x.code,x.data?.bone,x.data?.shapes]));
if(err.length||gap>.008||rows.some(([id,x,y])=>x>6||y>6))process.exit(1);
if(process.argv.includes("--apply")){if(raw!==readFileSync(file,"utf8"))throw Error("Changed "+file);writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));}
