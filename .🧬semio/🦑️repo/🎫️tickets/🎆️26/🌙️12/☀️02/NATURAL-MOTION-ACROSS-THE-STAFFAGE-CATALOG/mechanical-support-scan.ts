/** 🧱 Finds contact spans whose anchors leave and return to the same point during a mechanical clip. */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Vector3 } from "three";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluateDrawing } = await import(join(staffage, "🔨️modules/🧮️evaluation/🟦️.ts"));
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const families = new Set(["machinery", "appliances", "objects", "components", "furniture"]);
const reports = [];
let clips = 0, spans = 0;
for (const entry of manifest.entries) {
  if (!families.has(entry.category)) continue;
  const folder = manifest.categories.find((category: { id: string }) => category.id === entry.category).folder;
  const asset = read(join(catalog, folder, entry.id, "🔣️.json")).asset;
  for (const clip of asset.clips) {
    clips++;
    const active = new Map<number,Record<string,Vector3>>();
    const anchors = (timeS: number) => {
      const known = active.get(timeS);
      if (known) return known;
      const frame = evaluateDrawing(asset,{kind:"clip",clip:clip.id,timeS});
      const coordinates:Record<string,Vector3> = {};
      for (const item of asset.anchors) {
        const {at,z} = frame.anchors[item.id];
        coordinates[item.id] = new Vector3(at.x,at.y,z);
      }
      active.set(timeS,coordinates);
      return coordinates;
    };
    for (const {anchor,fromS,toS} of clip.contacts) {
      spans++;
      const end = Math.max(fromS,toS-.000001);
      const origin = anchors(fromS)[anchor]!;
      if (origin.distanceTo(anchors(end)[anchor]!) > .001) continue;
      const keyTimes = clip.keys.map((k: {t:number})=>k.t).filter((t:number)=>t>fromS&&t<end);
      const times = [fromS,...keyTimes,end];
      let excursionM = 0, heightM = 0, atS=fromS;
      for (let i=1;i<times.length;i++) {
        for (let step=0;step<=8;step++) {
          const t = times[i-1]+(times[i]-times[i-1])*step/8;
          const p = anchors(t)[anchor]!;
          const d = origin.distanceTo(p);
          if (d>excursionM) {excursionM=d;atS=t;}
          heightM=Math.max(heightM,Math.abs(p.y-origin.y));
        }
      }
      if (excursionM>.002) {
        const ref=asset.anchors.find((a:{id:string})=>a.id===anchor);
        reports.push({asset:entry.id,clip:clip.id,anchor,title:ref.title.en,fromS,toS,atS,excursionM,heightM});
      }
    }
  }
}
writeFileSync(join(import.meta.dir,"🗑️generated","mechanical-support-scan.json"),JSON.stringify(reports));
console.log(`${clips} clips, ${spans} contact spans, ${reports.length} returning excursions over 2 mm`);
