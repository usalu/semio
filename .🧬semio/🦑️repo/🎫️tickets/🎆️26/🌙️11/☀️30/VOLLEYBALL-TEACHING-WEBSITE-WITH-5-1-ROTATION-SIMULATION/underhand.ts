/** 🏐️ Author the grounded underhand serve on each player rig with the shared limb solver. */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { solvePose } from "../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
import { anchorPoint, legVars } from "../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/athlete.ts";
import { footSpans, sampleTimes, solveAt, type Design } from "./🧰️scripts/VP/motion.ts";
import { respirationOffsets, respirationState } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/💨️transport/🫁️respiration/🟦️.ts";
import { deriveClips } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/📋️clips/🧮️derive/🟦️.ts";

const clipsPath = "🎓️teaching/🏐️volleyball/🗂️catalog/🎞️clips/🧮️derived/🔣️.json";
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const tx = (en: string, de: string) => ({ en, de });
const id = "underhand-serve";
const title = tx("Underhand serve", "Aufschlag von unten");
const description = tx("Step onto the left foot. Release the ball from the left palm and swing the right arm from behind the hip through the underside of the ball.", "Auf den linken Fuß treten. Den Ball von der linken Hand lösen und den rechten Arm von hinter der Hüfte nach vorn gegen die Ballunterseite schwingen.");
const durationS = 1.8, release = 0.81, strike = 0.99;
const design: Design = {
  id, durationS, loop: false, dt: 0.05, extra: [release, strike],
  hip: [[0,[0,0.89,0]], [0.35,[0,0.86,-0.025]], [0.68,[0.09,0.83,0]], [strike,[0.21,0.86,0.03]], [1.32,[0.23,0.86,0.04]], [1.8,[0.23,0.86,0.04]]],
  pitch: [[0,-8],[0.68,-15],[strike,-10],[1.32,-5],[1.8,-5]],
  trunk: [[0,{t:-4,c:-2,n:7,h:6}],[1.8,{t:-4,c:-2,n:7,h:6}]],
  L: [[0,{b:[0.13,0.19]}],[0.29,{b:[0.13,0.19]}],[0.48,{b:[0.32,0.19],y:0.065}],[0.68,{b:[0.5,0.19]}],[1.8,{b:[0.5,0.19]}]],
  R: [[0,{b:[0.13,-0.19]}],[1.8,{b:[0.13,-0.19]}]],
  lh: [[0,{m:[0.32,-0.43,-0.05],palm:[0,1,0]}],[0.68,{m:[0.33,-0.44,-0.09],palm:[0,1,0]}],[release,{m:[0.34,-0.41,-0.10],palm:[0,1,0]}],[strike,{m:[0.13,-0.43,0.17]}],[1.8,{m:[0.20,-0.42,0.23]}]],
  rh: [[0,{m:[0.09,-0.59,-0.22]}],[0.50,{m:[-0.42,-0.44,-0.21]}],[0.72,{m:[-0.49,-0.39,-0.21]}],[0.89,{m:[-0.02,-0.64,-0.20],palm:[1,0.15,0]}],[strike,{m:[0.35,-0.49,-0.12],palm:[0.72,0.69,0]}],[1.17,{m:[0.60,-0.03,-0.13]}],[1.4,{m:[0.51,0.10,-0.14]}],[1.8,{m:[0.2,-0.42,-0.23]}]],
};
const contacts = footSpans(design);
for (const discipline of ["indoor","beach"] as const) {
  const name = discipline === "beach" ? "beach-volleyball-player" : "volleyball-player";
  const path = join("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans",name,"🔣️.json");
  const asset = read(path).asset;
  const length = (id: string) => asset.rig.bones.find(b => b.id === id).lengthM;
  const anchor = (id: string) => asset.anchors.find(a => a.id === id);
  const rig = { asset, upperArm:length("upper-arm-r"), foreArm:length("forearm-r")+anchor("grip-r").x, armReach:0.7, thigh:length("thigh-r"), shank:length("shank-r"), openDeg:-40 };
  const existing = asset.clips.find(c => c.id === "float-serve");
  const ref = asset.poses.find(p => p.id === existing.keys[0].pose);
  const releaseAnchor = discipline === "beach" ? "underhand-ball-left" : "contact-off-hand";
  const hitAnchor = discipline === "beach" ? "underhand-ball-right" : "contact-hitting-hand";
  const anchors = discipline === "beach" ? [[releaseAnchor,"ball-palm-l",-1],[hitAnchor,"contact-hitting-hand",1]].map(([id,source,side]) => ({...anchor(source),id,z:anchor(source).z + Number(side)*0.105, title:tx("Ball centre on the palm","Ballmittelpunkt auf der Handfläche")})) : [];
  const poses = [];
  let previous = null;
  const keys = sampleTimes(design).map((t,index) => {
    const solved = solveAt(rig, design, t, previous);
    for (const side of ["l","r"] as const) {
      const foot = `foot-${side}`;
      const target = solved.feet[side].p;
      solved.offsets = solvePose(asset,solved.offsets,legVars([side]),[
        {kind:"point",bone:foot,p:anchorPoint(asset,`contact-${side}`),target,weight:16},
        {kind:"axis",bone:foot,axis:"v",dir:[0,1,0],weight:0.6}
      ],{root:{x:0,y:0,angleDeg:0},iterations:80,reg:0.00001}).offsets;
    }
    previous = solved.offsets;
    const bones = Object.fromEntries(Object.entries(solved.offsets).filter(([id]) => asset.rig.bones.some(b => b.id === id)));
    const pose = id + "-k" + String(index).padStart(2,"0");
    poses.push({...ref,id:pose,key:true,title,description,bones,contacts:contacts.filter(c=>c.fromS<=t && c.toS>=t).map(c=>c.anchor)});
    return {t,pose,ease:"smooth"};
  });
  const clip = {...existing,id,title,description,durationS,keys,contacts,
    phases:[
      {id:"backswing",fromS:0,toS:0.68,title:tx("Step and backswing","Schritt und Ausholen")},
      {id:"strike",fromS:0.68,toS:strike,title:tx("Release and strike","Loslassen und Schlagen")},
      {id:"follow",fromS:strike,toS:durationS,title:tx("Follow through","Ausschwingen")}],
    events:[
      {t:release,kind:"contact-off",target:releaseAnchor,title:tx("Ball leaves the left palm","Ball verlässt die linke Handfläche")},
      {t:strike,kind:"contact-on",target:hitAnchor,title:tx("Ball contact with the right palm heel","Ballkontakt mit dem rechten Handballen")},
      {t:strike+0.01,kind:"contact-off",target:hitAnchor,title:tx("Ball leaves the right hand","Ball verlässt die rechte Hand")}]
  };
  const doc = read(path);
  doc.asset.anchors = [...doc.asset.anchors.filter(a=>!anchors.some(b=>a.id===b.id)),...anchors];
  doc.asset.poses = [...doc.asset.poses.filter(p=>!p.id.startsWith(id+"-k")),...poses];
  doc.asset.clips = [...doc.asset.clips.filter(c=>c.id!==id),clip];
  for (const [index,key] of keys.entries()) {
    const breath = respirationState(doc.asset, {kind:"clip",clip:id,timeS:key.t});
    const motion = breath && respirationOffsets(doc.asset,breath).pelvis;
    const pelvis = poses[index].bones.pelvis;
    pelvis.angleDeg = Number(((pelvis.angleDeg ?? 0) - (motion?.angleDeg ?? 0)).toFixed(4));
    pelvis.dy = Number(((pelvis.dy ?? 0) - (motion?.dy ?? 0)).toFixed(5));
  }
  writeFileSync(path,JSON.stringify(doc,null,1)+"\n");
  const derived = read(clipsPath);
  const contract = deriveClips({...doc.asset,clips:[clip]},derived.hz)[id];
  derived.players[discipline].clips[id] = contract;
  writeFileSync(clipsPath,JSON.stringify(derived)+"\n");
  console.log(discipline,contract.release,contract.contact);
}
