/** 🧲️ A diagnosis, never a write: `bun residual.ts <id|file.json> <clip id> [samples]` evaluates the clip at evenly spaced times as the check CLI does and prints per time the travel of the root, the sum of the d'Alembert forces, the normal and tangential reaction of every active support and the force residual with the tolerance of the check (a millionth of the weight), then the count of times above it. As in the check, a time without an active support counts only outside a phase the clip declares ballistic. Run it through `run.sh` of lane A.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts — the check that reports `force residual` */
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const [name, clip, count] = process.argv.slice(2) as string[];
const asset = readDoc(name!).doc.asset;
const { durationS: duration, phases } = asset.clips.find((c: any) => c.id === clip) as { durationS: number; phases: any[] };
const samples = Number(count ?? 9);
let above = 0;
for (let i = 0; i < samples; i++) {
  const timeS = (duration * i) / Math.max(1, samples - 1);
  const state = evaluate(asset, { kind: "clip", clip, timeS } as any) as any;
  const s = solveStructure(state) as any;
  const tolerance = Math.max(1e-6, s.totalMassKg * s.gravityMS2 * 1e-6);
  const supported = s.reactions.some((r: any) => r.active);
  const flight = phases.some((p: any) => p.id === state.phase && p.ballistic === true);
  const bad = supported ? Math.abs(s.residual.fxN) > tolerance || Math.abs(s.residual.fyN) > tolerance : !flight;
  above += bad ? 1 : 0;
  const inertia = s.inertialForces.reduce((sum: number, f: any) => sum + f.fxN, 0) as number;
  const reactions = s.reactions.filter((r: any) => r.active).map((r: any) => `${r.anchor} ${r.fxN.toFixed(0)}/${r.fyN.toFixed(0)}`).join(" ");
  console.log(`${clip}@${timeS.toFixed(4)} mass ${s.totalMassKg.toFixed(1)} kg inertia fx ${inertia.toFixed(1)} N reactions fx/fy ${reactions} residual ${s.residual.fxN.toExponential(2)}, ${s.residual.fyN.toExponential(2)} N ${bad ? (supported ? "ABOVE" : "ABOVE: no active support outside a ballistic phase") : supported ? "ok" : "ok: ballistic phase, no support"}`);
}
console.log(`${asset.id} ${clip}: ${above} of ${samples} times above the tolerance`);
