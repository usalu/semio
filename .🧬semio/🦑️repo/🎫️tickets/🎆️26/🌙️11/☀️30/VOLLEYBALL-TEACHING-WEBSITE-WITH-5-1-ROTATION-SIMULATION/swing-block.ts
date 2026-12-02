/** 👐 Author the final crossover and block jump, reusing planted foot and contact poses on each rig. */
import { readFileSync, writeFileSync } from "node:fs";
import { framesOf, solvePose } from "../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
import { anchorPoint, armVars } from "../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/athlete.ts";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { sampleClip } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { deriveClips } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/📋️clips/🧮️derive/🟦️.ts";
const read = p => JSON.parse(readFileSync(p, "utf8"));
const save = (p, doc, pretty) => writeFileSync(p, JSON.stringify(doc,null,pretty)+"\n");
const staffage = "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog";
const contractPath = "🎓️teaching/🏐️volleyball/🗂️catalog/🎞️clips/🧮️derived/🔣️.json";
const text = (en, de) => ({en, de});
const armBone = id => /^(?:upper-arm|forearm|hand|clavicle)-[lr]$/.test(id);
const smooth = u => u*u*(3-2*u);
const pathAt = (points, t) => {
  const end = points.findIndex(p => p[0] >= t);
  if (end < 0) return points.at(-1).slice(1);
  if (!end) return points[0].slice(1);
  const a = points[end-1], b = points[end], u = smooth((t-a[0])/(b[0]-a[0]));
  return a.slice(1).map((v,i)=>v+(b[i+1]-v)*u);
};
for (const discipline of ["indoor","beach"]) {
  const assetId = discipline === "beach" ? "beach-volleyball-player" : "volleyball-player";
  const assetPath = staffage+"/👤️humans/"+assetId+"/🔣️.json", asset = read(assetPath).asset;
  const variants = [];
  for (const close of [true,false]) {
    const original = asset.clips.find(c=>c.id === (close ? "crossover-left" : "block-jump"));
    const id = close ? "swing-block-close" : "swing-block-jump";
    const title = close ? text("Swing block closing step","Stemmschritt beim Schwungblock") : text("Swing block jump","Blocksprung mit Armschwung");
    const description = close ? text("Cross to the block and sweep both arms behind the hips.","Mit einem Kreuzschritt schließen und beide Arme hinter die Hüfte führen.") : text("Finish the backswing as the knees load, drive both arms forward and up at takeoff, then press over the net.","Beim Beugen der Knie fertig ausholen, beim Absprung beide Arme nach vorne oben schwingen und über das Netz greifen.");
    const takeoff = original.phases.find(p=>p.ballistic)?.fromS;
    const cycle = original.durationS;
    const repeat = (items, offset) => items.map(k => ({...k,t:k.t+offset}));
    const sourceKeys = close ? [...original.keys,...repeat(original.keys,cycle),{...original.keys[0],t:2*cycle}] : original.keys;
    const extra = !close && discipline === "beach" ? [0.19,0.39] : close && discipline === "beach" ? [0.11,0.33,cycle+0.11,cycle+0.33] : [];
    const times = [...new Set([...sourceKeys.map(k=>k.t),...extra])].sort((a,b)=>a-b);
    let prior;
    const keys = times.map(t=>{
      const key = sourceKeys.find(k=>k.t===t);
      if ((!close && t>=takeoff+0.07)) return key;
      const sample = sampleClip(asset,original,t);
      const ref = key ?? {...sourceKeys.filter(k=>k.t<t).at(-1),t};
      const phase = close ? t/cycle-1 : t/takeoff;
      let [x,y,z] = close ? pathAt([[0,0.18,-0.36,0.09],[0.48,0.10,-0.45,0.10],[1,-0.20,-0.52,0.09]],phase) :
        pathAt([[0,-0.20,-0.52,0.09],[0.54,-0.42,-0.43,0.07],[0.78,0.08,-0.57,0.09],[1,0.34,0.25,0.06],[1.14,0.20,0.53,0.04]],phase);
      const reach = close ? 0.40+0.27*Math.max(0,phase) : 0.68;
      z = close ? 0.30 : 0.11+0.13*(1-Math.min(1,Math.max(0,(phase-0.7)/0.22)));
      const scale = Math.sqrt(reach*reach-z*z)/Math.hypot(x,y);
      x*=scale; y*=scale;
      let offsets = {...sample.offsets};
      if(prior) for(const [bone,v] of Object.entries(prior)) if(armBone(bone)) offsets[bone]=v;
      const neutral = framesOf(asset, sample.offsets, sample.root).frames;
      for(const side of ["l","r"]) {
        const sign = side==="l"?1:-1, hand = "hand-"+side, upper = "upper-arm-"+side, shoulder = neutral[upper].o;
        const target = [shoulder[0]+x,shoulder[1]+y,shoulder[2]+sign*z];
        const goals = [{kind:"point",bone:hand,p:anchorPoint(asset,"grip-"+side),target,weight:16},
          {kind:"point",bone:"forearm-"+side,p:[0,0,0],target:[shoulder[0]+x*0.48-0.03,shoulder[1]+y*0.48,shoulder[2]+sign*(z*0.48+0.05)],weight:0.6}];
        offsets = solvePose(asset,offsets,armVars(side),goals,{root:sample.root,iterations:120,reg:0.00005}).offsets;
      }
      prior=offsets;
      const overrides = key ? {...key.bones} : Object.fromEntries(Object.entries(sample.offsets).map(([bone,v])=>[bone,Object.fromEntries(Object.entries(v).filter(([k,val])=>val!==0))]));
      if (!key) for (const toe of ["toe-l","toe-r"]) if (overrides[toe]?.angleDeg < 0) overrides[toe].angleDeg=0;
      for(const [bone,v] of Object.entries(offsets)) if(armBone(bone)) overrides[bone]=Object.fromEntries(Object.entries(v).filter(([k])=>["angleDeg","abductionDeg","twistDeg"].includes(k)).map(([k,val])=>[k,Number(val.toFixed(3))]));
      return {...ref,bones:overrides};
    });
    const spans = (items) => [...items,...items.map(s=>({...s,fromS:s.fromS+cycle,toS:s.toS+cycle,...(s.id ? {id:s.id+"-close"} : {})}))];
    variants.push({...original,id,title,description,loop:false,keys,...(close?{durationS:2*cycle,contacts:spans(original.contacts),phases:spans(original.phases),events:[...original.events,...repeat(original.events,cycle)]}:{})});
  }
  const doc=read(assetPath);
  const ids = variants.map(c=>c.id);
  doc.asset.clips=[...doc.asset.clips.filter(c=>!ids.includes(c.id)),...variants];
  const jump=variants.find(c=>c.id==="swing-block-jump");
  jump.events=jump.events.map(e=>({...e}));
  const hit=jump.events.find(e=>e.title.en.startsWith("Ball contact"));
  const palm=doc.asset.anchors.find(a=>a.id===hit.target);
  const frame=evaluate(doc.asset,{kind:"clip",clip:jump.id,timeS:hit.t}).bones[palm.bone].frame;
  const dx=discipline==="indoor"?0.004938:-0.001375;
  const six=n=>Number(n.toFixed(6));
  const anchor={...palm,id:"swing-block-ball-centre",x:six(palm.x+dx*frame.u.x),y:six(palm.y+dx*frame.v.x),z:six((palm.z??0)+dx*frame.w.x),title:text("Ball centre at the swing block","Ballmittelpunkt beim Schwungblock")};
  doc.asset.anchors=[...doc.asset.anchors.filter(a=>a.id!==anchor.id),anchor];
  hit.target=anchor.id;
  save(assetPath,doc,1);
  const contract=read(contractPath);
  Object.assign(contract.players[discipline].clips,deriveClips({...doc.asset,clips:variants},contract.hz));
  save(contractPath,contract,undefined);
  const manifestPath=staffage+"/🔣️.json", manifest=read(manifestPath);
  manifest.entries.find(e=>e.id===assetId).clips=doc.asset.clips.map(c=>c.id);
  save(manifestPath,manifest,2);
}
