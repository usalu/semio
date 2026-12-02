/** 🐾 Fit the physical pad and claw meshes with each weight-bearing anchor fixed during the final clearance pass. */
import {join,readFileSync,writeFileSync,native,position,solveChain,dir,out,limb} from "./animal-rig";import {cases,probe} from "./animal-transfer-probe";import {fit} from "./support-ik";
import {solidOf} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import {tessellateSolid} from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
for(const [slug,id] of cases){
 if(process.argv[2]&&process.argv[2]!=='--apply'&&process.argv[2]!==slug)continue;
 const file=join(dir,slug,"🔣️.json"),raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),a=doc.asset,c=a.clips.find(k=>k.id===id),cc=structuredClone(c),bones=Object.fromEntries(a.rig.bones.map(b=>[b.id,b])),vertices={};
 for(const s of a.volumes["50"].body.filter(s=>/-[fh][nf]$/.test(s.bone)&&!s.texture)){
  const mesh=tessellateSolid(solidOf(s,s.material),{chordM:.0007,minSegments:12,maxSegments:48}),arr=vertices[s.bone]??=[];vertices[s.bone]=arr;
  for(let i=0;i<mesh.positions.length;i+=3)arr.push([mesh.positions[i],mesh.positions[i+1],-mesh.positions[i+2]]);
 }
 for(const [bone,pts] of Object.entries(vertices)){const hits=new Set();
  for(let i=0;i<90;i++)for(const dz of [-.3,0,.3]){const u=Math.cos(i*Math.PI/45),v=Math.sin(i*Math.PI/45);let at,min=Infinity;for(const p of pts){const value=p[0]*u+p[1]*v+p[2]*dz;if(value<min){min=value;at=p;}}hits.add(at);}
  vertices[bone]=[...hits];
 }
 if(slug==="dairy-cow")for(const side of ["hn","hf"]){
  const original=a.anchors.find(x=>x.id==="contact-"+side),name="contact-heel-"+side;
  a.anchors.push({...original,id:name,x:-.0057,y:-.09704,title:{en:"Heel edge of the "+(side==="hn"?"near":"far")+" hind claw",de:"Ballenrand der "+(side==="hn"?"nahen":"fernen")+" Hinterklaue"}});
  const span=cc.contacts.find(s=>s.anchor===original.id);
  cc.contacts.push({...span,anchor:name,fromS:7.15});span.toS=7.15;
 }
 if(slug==="dairy-cow")for(const t of [2.20833,2.22,8.5,8.55]){
  const ref=c.keys.findLast(k=>k.t<=t),pose=a.poses.find(p=>p.id===ref.pose),q=native(a,c,t);
  const fields={};for(const [id,o] of Object.entries(q.s.offsets)){const p=Object.fromEntries(Object.entries(o).filter(([attr,x])=>Math.abs(x-(pose.bones[id]?.[attr]??0))>1e-5).map(([k,x])=>[k,id==='udder-attachment'?x:+x.toFixed(5)]));if(Object.keys(p).length)fields[id]=p;}
  cc.keys.push({t,pose:ref.pose,ease:"smooth",bones:fields});
 }
 cc.keys.sort((l,r)=>l.t-r.t);
 for(const k of cc.keys){
  const t=k.t,q=native(a,c,t),root=q.s.root,os=q.s.offsets;
  if(slug==="red-fox"&&t>=2.6){k.bones.neck={...k.bones.neck,angleDeg:+(os.neck.angleDeg+3).toFixed(5)};}
  for(const side of ["fn","ff","hn","hf"]){const anchor=a.anchors.find(x=>x.id==="contact-"+side),chain=limb(anchor,bones),points=chain.filter(id=>vertices[id]?.length),active=cc.contacts.filter(s=>s.anchor.endsWith("-"+side)&&s.fromS<=t&&s.toS>=t).map(s=>a.anchors.find(x=>x.id===s.anchor));
   const targets=active.map(s=>q.point(s)),params=chain.map(id=>[id,"angleDeg"]),initial=params.map(([id,k])=>os[id][k]);
   for(const [i,s] of active.entries())if(s.id.startsWith("contact-heel-")){
    const heel=native(a,c,7.15).point(s);targets[i].copy(heel);targets[i].y=0;
   }
   const residual=()=>{const f=solveChain(a.rig,os,root);
    return [...active.flatMap((s,i)=>position(f[s.bone].frame,s).sub(targets[i]).multiplyScalar(5).toArray()),...points.map(id=>{const {o,u,v,w}=f[id].frame;let low=0;for(const p of vertices[id])low=Math.min(low,o[1]+u[1]*p[0]+v[1]*p[1]+w[1]*p[2]+.0007);return low;}),...params.map(([id,k],i)=>(os[id][k]-initial[i])*.000035)];
   };
   fit(bones,os,params,residual);
   for(const [i,[bone,field]] of params.entries())if(Math.abs(os[bone][field]-initial[i])>.015){k.bones??={};k.bones[bone]={...k.bones[bone],[field]:+os[bone][field].toFixed(5)};}
  }
 }
 a.clips[a.clips.indexOf(c)]=cc;const rows=probe(a,cc),err=validateAsset(a);console.log(slug,Math.max(...rows.map(s=>s.max)),Math.max(...rows.map(s=>s.height)),err.map(e=>[e.code,e.path,e.message.en]));
 if(err.length||rows.some(s=>s.max>6||s.height>7))continue;
 writeFileSync(join(out,slug+"-skin.json"),JSON.stringify(cc));if(slug==='dairy-cow')writeFileSync(join(out,'cow-skin-anchors.json'),JSON.stringify(a.anchors));
 if(process.argv.includes("--apply")){if(raw!==readFileSync(file,"utf8"))throw Error("Changed "+slug);writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));}
}
