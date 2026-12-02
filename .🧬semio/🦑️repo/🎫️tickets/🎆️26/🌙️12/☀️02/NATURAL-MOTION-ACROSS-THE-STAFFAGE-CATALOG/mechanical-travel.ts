/** 📐 Probes the complete mechanical catalogue for stroke and joint-limit excursions between authored keys. */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { sampleClip } = await import(join(staffage, "🔨️modules/🎞️animation/🟦️.ts"));
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const families = new Set(["machinery", "appliances", "objects", "components", "furniture"]);
const reports = [];
for (const entry of manifest.entries) {
  if (!families.has(entry.category)) continue;
  const folder = manifest.categories.find((category: { id: string }) => category.id === entry.category).folder;
  const asset = read(join(catalog, folder, entry.id, "🔣️.json")).asset;
  for (const clip of asset.clips) {
    const times = [...new Set<number>([0, clip.durationS, ...clip.keys.map((k: { t: number }) => k.t), ...clip.events.map((e: { t:number }) => e.t)])].sort((a,b) => a-b);
    const peaks = new Map<string,{bone:string,axis:string,time:number,excess:number}>();
    let samples=0;
    for (let i=1;i<times.length;i++) {
      for (let n=0;n<=8;n++) {
        const time=times[i-1]! + (times[i]!-times[i-1]!)*n/8;
        const state=sampleClip(asset,clip,time);
        samples++;
        for (const bone of asset.rig.bones) {
          const offset=state.offsets[bone.id], joint=bone.joint;
          const axes: [string,number,number|undefined,number|undefined][]=[];
          if (joint.type === "revolute") {
            axes.push(["angle",offset.angleDeg,joint.minDeg,joint.maxDeg]);
            if (!joint.continuousTwist) axes.push(["twist",offset.twistDeg,joint.twistMinDeg ?? -180,joint.twistMaxDeg ?? 180]);
          }
          if (joint.type === "prismatic") {
            const angle=joint.axisDeg*Math.PI/180;
            axes.push(["travel",offset.dx*Math.cos(angle)+offset.dy*Math.sin(angle),joint.minM,joint.maxM]);
          }
          for (const [axis,value,low,high] of axes) {
            if (!Number.isFinite(value)) throw Error(`${entry.id}/${clip.id}/${bone.id} at ${time}`);
            const excess=Math.max((low ?? -Infinity)-value,value-(high ?? Infinity),0);
            const key=bone.id+"."+axis;
            if (excess > (axis === "travel" ? .0001 : .01) && excess > (peaks.get(key)?.excess ?? 0)) peaks.set(key,{bone:bone.id,axis,time,excess});
          }
        }
      }
    }
    reports.push({asset:entry.id,category:entry.category,clip:clip.id,samples,peaks:[...peaks.values()]});
  }
}
writeFileSync(join(import.meta.dir,"🗑️generated","mechanical-travel.json"),JSON.stringify(reports));
console.log(`${reports.length} clips, ${reports.reduce((n,r)=>n+r.samples,0)} samples, ${reports.filter(r=>r.peaks.length).length} clips exceeded declared limits`);
