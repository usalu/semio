/** 🧪️ Probe: rest frames of the source jogger (world origin and axes of every bone). bun probe-rest.ts */
import { loadHuman, framesOf } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
const a = (await loadHuman(process.argv[2] ?? "jogger")).asset;
const { frames } = framesOf(a, {}, { x: 0, y: 0, angleDeg: 0 });
const f = (v: number[]) => v.map((x) => x.toFixed(3).padStart(7)).join("");
for (const [id, fr] of Object.entries(frames)) console.log(id.padEnd(14), "o", f(fr.o), " u", f(fr.u), " v", f(fr.v), " w", f(fr.w));
