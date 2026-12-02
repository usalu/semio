/** 🎭 Replay the affected contact clips in each rendition and check native catalog and volume semantics. */
import {readFileSync} from "node:fs";import {join} from "node:path";
import {dir} from "./animal-rig";import {humans,jobs} from "./static-work-support";import {cases} from "./animal-transfer-probe";import {folder as object} from "./football-shot";
import {validateRendition} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
const read=f=>JSON.parse(readFileSync(f,"utf8")),catalog=join(dir,"..");
export const requests=[...cases.map(([s,c])=>[join(dir,s),[c]]),...Object.entries({...jobs,"cyclist":["pedal-cycle","brake-and-stop"],"wheelchair-user":["push-cycle","ramp-roll"],"child-on-kick-scooter":["glide-and-brake"],"mobility-scooter-user":["drive-cruise"],"parent-carrying-toddler":["shift-toddler","walk-carrying"],"parent-with-child-on-shoulders":["walk-with-child-on-shoulders"],"person-with-rollator":["rest-at-the-grips"]}).map(([s,c])=>[join(humans,s),c]),[object,["shot-on-crossbar"]]];
let checks=0,probes=0,maxDelta=0;
if(import.meta.main)for(const [folder,clips] of requests){
 const a=read(join(folder,"🔣️.json")).asset;if(process.argv.length>2&&!process.argv.slice(2).includes(a.id))continue;
 const nativeIssues=validateAsset(a);if(nativeIssues.length){console.log(a.id,"realistic",nativeIssues.map(e=>e.code));process.exitCode=1;}
 for(const styleId of ["realistic","aquarell","manga","retro","goofy","futuristic"]){
  const styled=styleId==="realistic"?undefined:{style:read(join(catalog,"🎭️styles",styleId,"🔣️.json")).style,rendition:read(join(folder,"🎭️styles",styleId,"🔣️.json")).rendition};
  const issues=styled?validateRendition(a,styled.style,styled.rendition):[];
  if(issues.length){console.log(a.id,styleId,issues.map(e=>[e.code,e.path,e.data?.bone,e.data?.solid]));process.exitCode=1;}
  for(const id of clips){const c=a.clips.find(k=>k.id===id);for(const frac of [.05,.36,.63,.94]){
   const sel={kind:"clip",clip:id,timeS:c.durationS*frac},rep={kind:"scale",scale:{denominator:50}},q=evaluateDrawing(a,sel,rep,styled),r=evaluateDrawing(a,sel,rep);
   for(const s of c.contacts){const p=q.anchors[s.anchor],ref=r.anchors[s.anchor];maxDelta=Math.max(maxDelta,Math.hypot(p.at.x-ref.at.x,p.at.y-ref.at.y,p.z-ref.z));probes++;}
   if(!q.shapes.elevation.length||!q.shapes.front.length||!q.shapes.plan.length)throw Error(a.id+"/"+styleId+"/"+id+" missing projection");checks++;
  }}
 }
 console.log(a.id,"verified");
}
if(import.meta.main)console.log({checks,probes,maxDelta});if(maxDelta>1e-8)process.exitCode=1;
