/** 🖐️ Author a sliding right-hand floor save from the shared lunge and recovery. */
import { readFileSync, writeFileSync } from "node:fs";
import { framesOf, solvePose, tx, type Variable, type V3 } from "../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
import { respirationOffsets, respirationState } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/💨️transport/🫁️respiration/🟦️.ts";
import { deriveClips } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/📋️clips/🧮️derive/🟦️.ts";
const dir = "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/";
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const template = read(dir + "volleyball-player/🔣️.json").asset;
const lunge = template.clips.find(c => c.id === "sprawl");
const id = "pancake", strike = 0.9;
const title = tx("Pancake save", "Handrückenabwehr");
const description = tx("Lunge, slide the open right palm onto the floor and rebound the descending ball from the back of the hand. Push up to recover.", "Nach vorn ausfallen, die offene rechte Handfläche über den Boden schieben und den fallenden Ball vom Handrücken abprallen lassen. Zum Aufstehen abstützen.");
const root = {x: 0, y: 0, angleDeg: 0};
const smooth = (v: number) => {const a = Math.min(1,Math.max(0,v)); return a*a*(3-2*a);};
const soleClearance: [number,number][] = [[0,0.004],[0.06,0.021],[0.15,0.047],[0.2,0.06],[0.25,0.06],[0.36,0.029],[0.42,0.022],[0.5,0.037],[0.6,0.054],[0.68,0.054],[0.75,0.047],[1.24,0.048],[1.3,0.03],[1.35,0.009],[1.45,0.01],[1.48,0.048],[1.52,0.048],[1.55,0.006],[2.2,0.006]];
function lift(t: number) {
  const i = soleClearance.findIndex(([end])=>end>=t);
  if(i<=0) return soleClearance[0][1];
  const [a,y] = soleClearance[i-1], [b,z] = soleClearance[i];
  return y+(z-y)*(t-a)/(b-a);
}
const variables: Variable[] = [["clavicle-r","angleDeg",3], ["upper-arm-r","angleDeg"], ["upper-arm-r","abductionDeg"], ["upper-arm-r","twistDeg"], ["forearm-r","angleDeg"], ["forearm-r","twistDeg"], ["hand-r","angleDeg"], ["hand-r","abductionDeg"]];
for (const discipline of ["indoor","beach"] as const) {
  const path = dir + (discipline === "beach" ? "beach-" : "") + "volleyball-player/🔣️.json";
  const asset = read(path).asset;
  const own = asset.clips.find(c=>c.id === "sprawl");
  const base = asset.poses.find(p=>p.id === own.keys[0].pose);
  const ownAnchors = new Set(asset.anchors.map(a=>a.id));
  const grip = asset.anchors.find(a=>a.id === "grip-r");
  const radius = (discipline === "indoor" ? 0.66 : 0.67)/(2*Math.PI);
  const thickness = 0.019;
  const anchor = {...grip,id:"ball-dorsum-r",kind:"attachment",x:0.065,y:0,z:-0.014-radius,title:tx("Ball centre on the back of the right hand","Ballmittelpunkt auf dem rechten Handrücken")};
  const slide = {...grip,id:"pancake-palm-r",kind:"contact",x:0.065,y:0,z:thickness,title:tx("Sliding right palm","Gleitende rechte Handfläche")};
  const contacts = [...lunge.contacts.filter(c=>ownAnchors.has(c.anchor) && !c.anchor.includes("hand")), {anchor:slide.id,fromS:0.7667,toS:1.0667}];
  const poses = [];
  const keys = lunge.keys.map((key,i) => {
    const {t} = key;
    const source = template.poses.find(p=>p.id===key.pose);
    let bones = structuredClone(source.bones);
    bones["hip-lift"].dy += 0.006+Math.max(0,lift(t)-(discipline==="beach" ? 0.004 : 0));
    const weight = smooth((t-0.18)/0.55)*smooth((1.55-t)/0.45);
    if (weight>0) {
      const frames = framesOf(asset,bones,root).frames;
      const shoulder = frames["upper-arm-r"].o;
      const point: V3 = [slide.x,0,slide.z];
      const target: V3 = [shoulder[0]+0.37+0.07*smooth((t-0.74)/0.16),(discipline==="indoor" ? 0.029 : 0.022)-0.007*smooth((t-0.70)/0.07)*smooth((1.17-t)/0.07),shoulder[2]-0.025];
      const solved = solvePose(asset,bones,variables,[
        {kind:"point",bone:"hand-r",p:point,target,weight:8},
        {kind:"axis",bone:"hand-r",axis:"w",dir:[0.12,-1,0],weight:1},
        {kind:"axis",bone:"hand-r",axis:"u",dir:[1,0.12,0],weight:1}
      ],{root,iterations:180,reg:0.00001}).offsets;
      for(const [bone,field] of variables) {
        bones[bone] ??= {};
        const start = bones[bone][field] ?? 0;
        bones[bone][field] = +(start+weight*((solved[bone]?.[field] ?? 0)-start)).toFixed(3);
      }
      const brace = frames["upper-arm-l"].o;
      const left = variables.map(([bone,axis,damping])=>[bone.replace("-r","-l"),axis,damping] as Variable);
      const support = solvePose(asset,bones,left,[
        {kind:"point",bone:"hand-l",p:point,target:[brace[0]+0.18,0.13,brace[2]+0.04],weight:7},
        {kind:"axis",bone:"hand-l",axis:"w",dir:[-0.1,1,0],weight:0.6}
      ],{root,iterations:150,reg:0.00005}).offsets;
      for(const [bone,field] of left) {
        bones[bone] ??= {};
        const start = bones[bone][field] ?? 0;
        bones[bone][field] = +(start+weight*((support[bone]?.[field] ?? 0)-start)).toFixed(3);
      }
      bones["fingers-r"] = {angleDeg: +( (bones["fingers-r"]?.angleDeg ?? 0)*(1-weight)-(discipline==="indoor" ? 49 : 0)*weight).toFixed(3)};
    }
    const pose = id+"-k"+String(i).padStart(2,"0");
    poses.push({...base,id:pose,title,description,key:true,root,ground:"authored",bones,contacts:contacts.filter(c=>c.fromS<=t && t<=c.toS).map(c=>c.anchor)});
    return {t,pose,ease:key.ease};
  });
  const clip = {...lunge,id,title,description,keys,contacts,
    phases:[{id:"lunge",fromS:0,toS:0.75,title:tx("Lunge and extend","Ausfallen und strecken")},{id:"slide",fromS:0.75,toS:1.1,title:tx("Slide the palm under the ball","Handfläche unter den Ball schieben")},{id:"recovery",fromS:1.1,toS:2.2,title:tx("Recover","Aufstehen")}],
    events:[{t:strike,kind:"contact-on",target:anchor.id,title:tx("Ball contact on the back of the hand","Ballkontakt auf dem Handrücken")},{t:strike+0.015,kind:"contact-off",target:anchor.id,title:tx("Ball leaves the hand","Ball verlässt die Hand")}],
    tracks:own.tracks.filter(t=>t.target==="activityMet")};
  const doc = read(path);
  doc.asset.clips = [...doc.asset.clips.filter(c=>c.id!==id),clip];
  doc.asset.poses = [...doc.asset.poses.filter(p=>!p.id.startsWith(id+"-k")),...poses];
  doc.asset.anchors = [...doc.asset.anchors.filter(a=>a.id!==anchor.id && a.id!==slide.id),anchor,slide];
  for(const [i,key] of keys.entries()){
    const breath = respirationState(doc.asset,{kind:"clip",clip:id,timeS:key.t});
    for(const [bone,offset] of Object.entries(breath ? respirationOffsets(doc.asset,breath) : {})){
      const part = poses[i].bones[bone] ??= {};
      part.angleDeg = +((part.angleDeg ?? 0)-offset.angleDeg).toFixed(4);
      part.dy = +((part.dy ?? 0)-offset.dy).toFixed(5);
    }
  }
  writeFileSync(path,JSON.stringify(doc,null,1)+"\n");
  const file = "🎓️teaching/🏐️volleyball/🗂️catalog/🎞️clips/🧮️derived/🔣️.json";
  const data = read(file);
  const contract = deriveClips({...doc.asset,clips:[clip]},data.hz)[id];
  data.players[discipline].clips[id] = contract;
  writeFileSync(file,JSON.stringify(data)+"\n");
  console.log(discipline,contract.contact);
}
