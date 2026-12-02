/** 🫁 Raise the fox's airborne clearance and model the cow's resting flank against the ground. */
import {dir,join,readFileSync,writeFileSync,native} from "./animal-rig";import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
for(const [slug,id] of [["dairy-cow","lie-down"],["red-fox","mousing-pounce"]]){
 const file=join(dir,slug,"🔣️.json"),raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),a=doc.asset,c=a.clips.find(k=>k.id===id);
 if(slug==="dairy-cow"){
  a.rig.bones.find(b=>b.id==="abdominal-wall").joint.maxM=.026;
  for(const key of c.keys.filter(k=>k.t>=7.0)){
   const u=Math.min(1,Math.max(0,(key.t-7.0)/.68));key.bones["abdominal-wall"]={dy:+(.024*u*u*(3-2*u)).toFixed(6)};
  }
 }else{
  const flight=a.poses.find(p=>p.id==="pounce-flight");flight.root.y+=.08;
  for(const k of c.keys.filter(k=>k.t>=2.2)){const s=native(a,c,k.t).s;k.bones.head={...k.bones.head,angleDeg:+(s.offsets.head.angleDeg+2.6).toFixed(5)};}
 }
 const e=validateAsset(a);if(e.length)throw Error(JSON.stringify(e));if(raw!==readFileSync(file,"utf8"))throw Error("Changed "+slug);
 writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));
}