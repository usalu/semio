/** 🫳 Hold both soles as a parent hoists a child and as a standing user rests on the rollator handles. */
import {join,readFileSync,writeFileSync,native,position,solveChain} from "./animal-rig";import {humans,screen} from "./static-work-support";import {fit,overrides} from "./support-ik";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
for(const [slug,id] of [["parent-carrying-toddler","shift-toddler"],["person-with-rollator","rest-at-the-grips"]]){
 const file=join(humans,slug,"🔣️.json"),raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),a=doc.asset,c=a.clips.find(k=>k.id===id),cc=structuredClone(c),bones=Object.fromEntries(a.rig.bones.map(b=>[b.id,b])),poses=Object.fromEntries(a.poses.map(p=>[p.id,p]));
 const base=native(a,c,0),at=id=>a.anchors.find(x=>x.id===id),aid=slug==="person-with-rollator";
 const spans=c.contacts.map(s=>at(s.anchor)),targets=Object.fromEntries(spans.map(s=>{const p=base.point(s);p.y=0;return [s.id,p]}));
 cc.keys=[];const times=[...new Set([...c.keys.map(k=>k.t),...Array.from({length:Math.floor(c.durationS*8)+1},(_,i)=>i/8).filter(t=>t<c.durationS)])].sort((a,b)=>a-b);
 for(const t of times){const sample=native(a,c,t).s,root=sample.root,offsets=sample.offsets;
  for(const side of ["l","r"]){const sites=spans.filter(s=>s.id.endsWith("-"+side));fit(bones,offsets,["thigh","shank","foot"].map(n=>[n+"-"+side,"angleDeg"]),()=>{const f=solveChain(a.rig,offsets,root);return sites.flatMap(s=>position(f[s.bone].frame,s).sub(targets[s.id]).toArray())});}
  if(aid){
   offsets["aid-slide"].dx=base.s.offsets["aid-slide"].dx;
   for(const side of ["l","r"]){const hand=at("grip-"+side),goal=base.point(hand);
    fit(bones,offsets,["arm","forearm","hand"].flatMap(n=>["angleDeg","abductionDeg"].map(k=>[n+"-"+side,k])),()=>position(solveChain(a.rig,offsets,root)[hand.bone].frame,hand).sub(goal).toArray());}
  }
  const pose=poses[c.keys.findLast(k=>k.t<=t).pose];cc.keys.push({t,pose:pose.id,ease:"smooth",bones:overrides(offsets,pose)});
 }
 a.clips[a.clips.indexOf(c)]=cc;const rows=screen(a,cc),err=validateAsset(a);console.log(slug,rows,err.map(e=>e.message.en));
 if(err.length||rows.some(([id,x,y])=>x>5||y>5))continue;
 if(process.argv.includes("--apply")){if(raw!==readFileSync(file,"utf8"))throw Error("Changed "+slug);writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));}
}
