/** ⏱️ A measurement with timers, never a write: `bun hot.ts <id> <scale> [subjects]` draws the first subjects of the matrix of an asset (default 8, spread over poses and clip instants) in every mode and language twice, once as the matrix does (`resolveViews` per mode and language: a fresh evaluation each time) and once through one `drawingsOf` of the subject (the state, the analysis solves and the prepared shapes shared), prints the seconds of both, the seconds of `evaluate` alone times the number of calls, and whether every scene of the two routes is the same JSON. The CPU profiler of bun was tried first and grew to 4.2 GB on one person, so timers it is.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🔭️multiview-coverage/🟦️.ts — `renderSubject`, the loop that is measured
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔭️multiview/🟦️.ts — `drawingsOf` */
import { drawOptions, loadAsset, subjects } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🔭️multiview-coverage/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { drawingsOf, resolveViews } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔭️multiview/🟦️.ts";
import { PLANAR_VIEWPOINTS } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";

const [id, scaleArg, countArg] = process.argv.slice(2) as string[];
const asset = loadAsset(id!)!;
const denominator = Number(scaleArg);
const source = { kind: "scale", denominator } as const;
const all = subjects(asset, denominator);
const count = Number(countArg ?? 8);
const picked = Array.from({ length: Math.min(count, all.length) }, (_, i) => all[Math.floor((i * all.length) / Math.min(count, all.length))]!);
const scenes = (multi: any): string => JSON.stringify(PLANAR_VIEWPOINTS.map((v) => (multi.views[v].kind === "drawing" ? multi.views[v].scene : multi.views[v])));
let fresh = 0, shared = 0, alone = 0, calls = 0, same = 0, differ = 0;
for (const subject of picked) {
  const a: string[] = [];
  let t = performance.now();
  for (const language of subject.languages) for (const mode of subject.modes) a.push(scenes(resolveViews(asset, subject.query, source, mode, drawOptions(mode, denominator, false, language))));
  fresh += performance.now() - t;
  const b: string[] = [];
  t = performance.now();
  const drawings = drawingsOf(asset, subject.query);
  for (const language of subject.languages) for (const mode of subject.modes) b.push(scenes(drawings(PLANAR_VIEWPOINTS, source, mode, drawOptions(mode, denominator, false, language))));
  shared += performance.now() - t;
  t = performance.now();
  evaluate(asset, subject.query, { kind: "scale", scale: { denominator } } as any);
  alone += performance.now() - t;
  calls += a.length;
  a.forEach((scene, i) => (scene === b[i] ? same++ : differ++));
}
console.log(`${id} 1:${denominator}: ${picked.length} of ${all.length} subjects, ${calls} drawings of three views; resolveViews per mode and language ${(fresh / 1000).toFixed(1)} s, one drawingsOf per subject ${(shared / 1000).toFixed(1)} s (${(fresh / shared).toFixed(1)} times faster), evaluate alone ${(alone / 1000).toFixed(2)} s per ${picked.length} subjects; scenes the same: ${same}, different: ${differ}`);
