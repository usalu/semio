/** 🏐 Check the floor projection of the two Aquarell volleyball washes. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (file: string) => import(pathToFileURL(join(staffage, file)).href);
const { evaluateDrawing } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
for(const slug of ["volleyball-player","beach-volleyball-player"]){const folder=join(catalog,"👤️humans",slug),{asset}=read(join(folder,"🔣️.json")),style=read(join(catalog,"🎭️styles/aquarell/🔣️.json")).style,rendition=read(join(folder,"🎭️styles/aquarell/🔣️.json")).rendition;let mismatch=0,probes=0;
for(const scale of [50,100,200,500])for(const clip of ["approach-spike","pancake"]){const c=asset.clips.find(c=>c.id===clip);const states=[0,...c.events.map(e=>e.t),c.durationS].map(timeS=>evaluateDrawing(asset,{kind:"clip",clip,timeS},textlessDepictionOptions("aquarell","light-solid",scale,"elevation","light").representation,{style,rendition}));const base=states[0];for(const d of states){const p=d.bones.pelvis.frame.o,q=base.bones.pelvis.frame.o;for(const view of ["elevation","front","plan"]){const get=s=>s.shapes[view].find(x=>x.shape.id==="ground-pool").rings[0][0],a=get(base),b=get(d),x=view==="front"?p.z-q.z:p.x-q.x,y=view==="plan"?p.z-q.z:0;mismatch=Math.max(mismatch,Math.abs(b.x-a.x-x),Math.abs(b.y-a.y-y));probes++;}}}
console.log(slug,{mismatch,probes});if(mismatch>1e-8)process.exitCode=1;}
