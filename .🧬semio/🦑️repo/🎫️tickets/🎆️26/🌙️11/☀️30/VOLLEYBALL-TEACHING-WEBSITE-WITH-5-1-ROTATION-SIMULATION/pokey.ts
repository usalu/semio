/** 🏐 Author an indoor knuckle attack on the player's existing jump. */
import { readFileSync, writeFileSync } from "node:fs";
import { deriveClips } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/📋️clips/🧮️derive/🟦️.ts";
const humans = "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/";
const file = humans + "volleyball-player/🔣️.json";
const read = (p: string) => JSON.parse(readFileSync(p, "utf8"));
const beach = read(humans + "beach-volleyball-player/🔣️.json").asset;
const model = beach.clips.find(c => c.id === "pokey");
const hand = beach.poses.find(p => p.id === "pokey-contact").bones["hand-r"];
const doc = read(file), a = doc.asset;
const jump = a.clips.find(c => c.id === "tip");
const finger = a.volumes["50"].body.find(v => v.id === "finger-2-r");
const joint = a.rig.bones.find(b => b.id === "fingers-r").joint;
const radius = 0.66 / (2 * Math.PI);
const anchor = {id:"ball-knuckles-r",bone:"fingers-r",x:finger.p1[0],y:finger.p1[1]-finger.r1-radius,z:finger.p1[2],kind:"attachment",title:{en:"Ball centre on the bent right middle knuckle",de:"Ballmittelpunkt am gebeugten rechten Mittelfingerknöchel"}};
const keys = jump.keys.map(key => {
  const weight = Math.max(0, Math.min(1, (key.t-0.8)/0.16, (1.3-key.t)/0.17));
  if (!weight) return key;
  const source = a.poses.find(p => p.id === key.pose).bones;
  const blend = (from=0,to=0) => +(from + (to-from)*weight*weight*(3-2*weight)).toFixed(3);
  return {...key,bones:{"fingers-r":{angleDeg:blend(source["fingers-r"]?.angleDeg,joint.maxDeg)},"hand-r":Object.fromEntries(Object.entries(hand).map(([field,target])=>[field,blend(source["hand-r"]?.[field],Number(target))]))}};
});
const hit = model.events.find(e=>e.target===anchor.id);
const clip = {...jump,id:model.id,title:model.title,description:model.description,keys,
  events:jump.events.filter(e=>e.target!=="contact-hitting-hand" || e.kind==="contact-on").map(e=>e.target==="contact-hitting-hand"?{...hit,t:1.05}:e),
  contacts:jump.contacts.filter(c=>c.anchor!=="contact-hitting-hand")};
const detail = a.volumes["50"].body.filter(v=>v.bone==="hand-r" || v.bone==="fingers-r");
const standard = a.volumes["200"].body;
const handIndex = standard.findIndex(v=>v.bone==="hand-r");
a.volumes["200"].body = standard.flatMap((v,i)=>i===handIndex ? detail : v.bone==="hand-r" || v.bone==="fingers-r" ? [] : [v]);
a.anchors = [...a.anchors.filter(v=>v.id!==anchor.id),anchor];
a.clips = [...a.clips.filter(v=>v.id!==clip.id),clip];
writeFileSync(file,JSON.stringify(doc,null,1)+"\n");
const derived = "🎓️teaching/🏐️volleyball/🗂️catalog/🎞️clips/🧮️derived/🔣️.json";
const contract = deriveClips({...a,clips:[clip]},read(derived).hz).pokey;
const data = read(derived);
data.players.indoor.clips.pokey = contract;
writeFileSync(derived,JSON.stringify(data)+"\n");
console.log(contract.contact);
