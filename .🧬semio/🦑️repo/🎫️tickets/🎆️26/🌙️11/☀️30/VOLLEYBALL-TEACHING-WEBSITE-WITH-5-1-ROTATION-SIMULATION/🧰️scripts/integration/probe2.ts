import { readFileSync } from "node:fs";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
for (const id of ["volleyball-player", "beach-volleyball-player"]) {
  const a = JSON.parse(readFileSync(`/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/${id}/🔣️.json`, "utf8")).asset;
  const t0 = performance.now();
  let n = 0;
  for (const c of a.clips) {
    const frames = Math.ceil(c.durationS * 60) + 1;
    const p0 = (evaluate(a, { kind: "clip", clip: c.id, timeS: 0 } as any) as any).bones.pelvis.frame.o;
    let maxF = 0, maxL = 0, endF = 0, endL = 0;
    for (let f = 0; f < frames; f++) { const s: any = evaluate(a, { kind: "clip", clip: c.id, timeS: Math.min(c.durationS, f * c.durationS / (frames - 1)) } as any); const o = s.bones.pelvis.frame.o; maxF = Math.max(maxF, Math.abs(o.x - p0.x)); maxL = Math.max(maxL, Math.abs(o.z - p0.z)); endF = o.x - p0.x; endL = o.z - p0.z; n++; }
    console.log(id, c.id, c.loop, "pelvis0", JSON.stringify(p0), "maxF", maxF.toFixed(2), "maxL", maxL.toFixed(2), "end", endF.toFixed(2), endL.toFixed(2), "adv", c.advanceM);
  }
  console.log(id, "ms/eval", ((performance.now() - t0) / n).toFixed(2), n);
}
