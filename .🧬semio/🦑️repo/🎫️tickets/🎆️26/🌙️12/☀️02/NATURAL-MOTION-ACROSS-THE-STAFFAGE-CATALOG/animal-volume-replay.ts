/** 🐎 Replay the neutral volume model at authored frame times and compare every bone with the drawing. */
import {dir,out,readFileSync,writeFileSync,readdirSync,join,Matrix4,Vector3} from "./animal-rig";
import {modelOf,frameTimes} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import {poseModel} from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
const rows=[];
for(const slug of readdirSync(dir).sort()){
 if(process.argv.length>2&&!process.argv.slice(2).includes(slug))continue;
 const a=JSON.parse(readFileSync(join(dir,slug,"🔣️.json"),"utf8")).asset;
 const doc=await modelOf(a,{style:"realistic",scale:50,view:"light-solid",poses:[]});
 let worst=0,probes=0;
 for(const clip of a.clips){
  const times=frameTimes(clip);
  for(const timeS of [times[0],times[Math.floor(times.length*.28)],times[Math.floor(times.length*.64)]]){
   const replay=poseModel(doc,{animation:clip.id,timeS}),state=evaluateDrawing(a,{kind:"clip",clip:clip.id,timeS});
   if(replay.issues.length)throw Error(JSON.stringify(replay.issues));
   for(const bone of a.rig.bones){
    const {o,u,v,w}=state.bones[bone.id].frame;
    const m=new Matrix4().makeBasis(new Vector3(u.z,u.y,u.x),new Vector3(v.z,v.y,v.x),new Vector3(-w.z,-w.y,-w.x)).setPosition(o.z,o.y,o.x);
    worst=Math.max(worst,...m.elements.map((n,i)=>Math.abs(n-replay.world[bone.id][i])));probes++;
   }
  }
 }
 if(!Number.isFinite(worst)||worst>.001)throw Error(slug+" "+worst);
 rows.push({slug,probes,worst});console.log(slug,probes,worst);
 writeFileSync(join(out,"animal-volume-replay.json"),JSON.stringify(process.argv.length>2?[...JSON.parse(readFileSync(join(out,"animal-volume-replay.json"),"utf8")).filter(x=>!rows.some(r=>r.slug===x.slug)),...rows]:rows,null,2));
}
