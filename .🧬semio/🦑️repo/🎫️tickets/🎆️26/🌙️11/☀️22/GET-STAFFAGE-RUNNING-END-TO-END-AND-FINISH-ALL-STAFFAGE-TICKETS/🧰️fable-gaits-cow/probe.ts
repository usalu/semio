/** 🩻️ A diagnosis, never a write: `bun probe.ts <id|file.json> <clip id> [dense steps] [csv out]` solves the clip at the evenly spaced times of the check CLI for 9, 17, 33, 65 and 129 samples and on a dense grid, prints every time whose force residual exceeds the tolerance of the check (a millionth of the weight) and the counts, and writes one row per dense time (root, centre of mass, d'Alembert sum, reactions, residual) as tab-separated values.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts — the check that reports `force residual` */
import { writeFileSync } from "node:fs";
import { readDoc } from "../🧰️matrix/MR/lib.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const [name, clip, dense, out] = process.argv.slice(2) as string[];
const asset = readDoc(name!).doc.asset;
const { durationS: duration, phases } = asset.clips.find((c: any) => c.id === clip) as { durationS: number; phases: any[] };
const cache = new Map<number, { bad: boolean; row: string; line: string }>();
function at(timeS: number) {
  const hit = cache.get(timeS);
  if (hit !== undefined) return hit;
  const state = evaluate(asset, { kind: "clip", clip, timeS } as any) as any;
  const s = solveStructure(state) as any;
  const tolerance = Math.max(1e-6, s.totalMassKg * s.gravityMS2 * 1e-6);
  const live = s.reactions.filter((r: any) => r.active);
  const flight = phases.some((p: any) => p.id === state.phase && p.ballistic === true);
  const bad = live.length > 0 ? Math.abs(s.residual.fxN) > tolerance || Math.abs(s.residual.fyN) > tolerance : !flight;
  const ix = s.inertialForces.reduce((sum: number, f: any) => sum + f.fxN, 0) as number;
  const iy = s.inertialForces.reduce((sum: number, f: any) => sum + f.fyN, 0) as number;
  const reactions = live.map((r: any) => `${r.anchor} ${r.fxN.toFixed(0)}/${r.fyN.toFixed(0)}`).join(" ");
  const root = state.bones[asset.rig.bones[0].id];
  const row = [timeS.toFixed(5), state.root?.x ?? root?.origin?.x ?? "", s.centreOfMass.x.toFixed(5), s.centreOfMass.y.toFixed(5), ix.toFixed(1), iy.toFixed(1), s.residual.fxN.toFixed(2), s.residual.fyN.toFixed(2), s.residual.mzNm.toFixed(2), state.contacts.join(","), reactions, bad ? "ABOVE" : "ok"].join("\t");
  const line = `${clip}@${timeS.toFixed(4)} inertia ${ix.toFixed(0)}/${iy.toFixed(0)} N contacts ${state.contacts.join(",")} reactions ${reactions} residual ${s.residual.fxN.toFixed(1)}, ${s.residual.fyN.toFixed(1)} N, mz ${s.residual.mzNm.toFixed(1)} Nm`;
  const value = { bad, row, line };
  cache.set(timeS, value);
  return value;
}
for (const samples of [9, 17, 33, 65, 129]) {
  const badTimes: string[] = [];
  for (let i = 0; i < samples; i++) {
    const v = at((duration * i) / Math.max(1, samples - 1));
    if (v.bad) badTimes.push(v.line);
  }
  console.log(`${asset.id} ${clip}: ${badTimes.length} of ${samples} times above the tolerance`);
  for (const line of badTimes) console.log(`  ${line}`);
}
const steps = Number(dense ?? 0);
if (steps > 0) {
  const rows: string[] = ["t\trootX\tcomX\tcomY\tinertiaFx\tinertiaFy\tresFx\tresFy\tresMz\tcontacts\treactions\tverdict"];
  let above = 0;
  for (let i = 0; i <= steps; i++) {
    const v = at((duration * (i + 0.37)) / (steps + 1));
    rows.push(v.row);
    if (v.bad) {
      above += 1;
      console.log(`  dense ${v.line}`);
    }
  }
  console.log(`${asset.id} ${clip}: ${above} of ${steps + 1} dense times above the tolerance`);
  if (out !== undefined) writeFileSync(out, rows.join("\n") + "\n");
}
