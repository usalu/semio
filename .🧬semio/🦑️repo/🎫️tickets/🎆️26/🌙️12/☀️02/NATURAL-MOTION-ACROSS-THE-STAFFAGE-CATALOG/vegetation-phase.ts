/** 🌿 Measures independent branch deflection against its parent in each native wind clip. */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Matrix4, Quaternion, Vector3 } from "three";
import vectors from "./vegetation-phase-vectors.json";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluateDrawing } = await import(join(staffage, "🔨️modules/🧮️evaluation/🟦️.ts"));
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
type Point = { x:number; y:number; z:number };
type Frame = {o: Point; u:Point; v:Point; w:Point};
const point = (p:Point) => new Vector3(p.x,p.y,p.z);
const rotation = (f:Frame) => new Quaternion().setFromRotationMatrix(new Matrix4().makeBasis(point(f.u),point(f.v),point(f.w)));
let failures = 0;
const measurements = [];
for (const v of vectors) {
  const entry = manifest.entries.find((e:{id:string})=>e.id===v.asset);
  const folder = manifest.categories.find((c:{id:string})=>c.id===entry.category).folder;
  const asset = read(join(catalog,folder,v.asset,"🔣️.json")).asset;
  for (const id of ["gust","wind-sway"]) {
    const clip = asset.clips.find((c:{id:string})=>c.id===id);
    const measuredBones = [...new Set([...v.bones, ...(v.groupBones ?? [])])];
    const parents = measuredBones.map(b=>asset.rig.bones.find((r:{id:string})=>r.id===b).parent);
    const duration = clip.durationS;
    const steps = Math.ceil(duration*25);
    const initial = evaluateDrawing(asset,{kind:"clip",clip:id,timeS:0}).bones;
    const local = (bones:typeof initial,i:number)=>rotation(bones[parents[i]].frame).invert().multiply(rotation(bones[measuredBones[i]].frame));
    const baseline = measuredBones.map((_,i)=>local(initial,i));
    const peaks = measuredBones.map(()=>({t:0,deg:0}));
    let drift=0;
    let closureDeg=0;
    for (let n=0;n<=steps;n++) {
      const t=duration*n/steps;
      const bones=evaluateDrawing(asset,{kind:"clip",clip:id,timeS:t}).bones;
      for (const b of v.fixedBones) {
        const a=initial[b].frame, f=bones[b].frame;
        drift=Math.max(drift,point(a.o).distanceTo(point(f.o)),rotation(a).angleTo(rotation(f)));
      }
      for (let i=0;i<peaks.length;i++) {
        const deg=baseline[i].angleTo(local(bones,i))*180/Math.PI;
        if (n===steps) closureDeg=Math.max(closureDeg,deg);
        if (deg>peaks[i].deg) peaks[i]={t,deg};
      }
    }
    const spread=Math.abs(peaks[0].t-peaks[1].t);
    const bounded=peaks.slice(0,v.bones.length).every((peak,i)=>peak.deg>=v.gustExcursionDeg[i][0]&&peak.deg<=v.gustExcursionDeg[i][1]);
    const staggered = id === "gust" ? bounded && spread >= v.gustPeakSpreadMinS : spread >= v.swayPeakSpreadMinS;
    const distinct = new Set((v.groupBones ?? []).map(bone => peaks[measuredBones.indexOf(bone)].t)).size;
    const groupPassed = id !== "gust" || distinct >= (v.minDistinctGustPeaks ?? 0);
    const pass = groupPassed && closureDeg < .001 && peaks.every(peak => peak.deg > .1) && drift < 1e-6 && staggered;
    console.log(v.asset,id,peaks.map(p=>[+p.t.toFixed(3),+p.deg.toFixed(3)]),pass?"PASS":"FAIL");
    measurements.push({asset:v.asset,clip:id,measuredBones,peaks,distinct,spread,drift,closureDeg,pass});
    if (!pass) failures++;
  }
}
writeFileSync(join(import.meta.dir,"🗑️generated",process.argv[2]==="baseline"?"vegetation-phase-before.json":"vegetation-phase.json"),JSON.stringify(measurements,null,2));
if (failures) process.exitCode=1;
