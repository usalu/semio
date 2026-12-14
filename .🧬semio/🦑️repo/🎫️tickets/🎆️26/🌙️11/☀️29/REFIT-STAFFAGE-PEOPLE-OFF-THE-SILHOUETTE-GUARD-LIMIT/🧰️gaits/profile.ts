/** 📈️ A diagnosis, never a write: `bun profile.ts <id|file.json> <clip id> <samples> [from s] [to s]` evaluates the clip at evenly spaced times of the window (default the whole clip) and prints per time the phase, the active contacts, the root x, the speed of the centre of mass, the horizontal and vertical d'Alembert sums, per active support the tangential and normal reaction with its friction limit μ·N, and the force residual against the tolerance of the check CLI. Run it through `run.sh` of lane A.
 * @see ../🧰️refit-D/residual.ts — the count the check CLI makes */
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const [name, clip, count, from, to] = process.argv.slice(2) as string[];
const asset = readDoc(name!).doc.asset;
const { durationS } = asset.clips.find((c: any) => c.id === clip) as { durationS: number };
const samples = Number(count);
const [t0, t1] = [Number(from ?? 0), Number(to ?? durationS)];
const friction = (anchor: string): number => asset.anchors.find((a: any) => a.id === anchor)?.support?.frictionCoefficient ?? Number.NaN;
for (let i = 0; i < samples; i++) {
  const timeS = t0 + ((t1 - t0) * i) / Math.max(1, samples - 1);
  const state = evaluate(asset, { kind: "clip", clip, timeS } as any) as any;
  const s = solveStructure(state) as any;
  const tolerance = Math.max(1e-6, s.totalMassKg * s.gravityMS2 * 1e-6);
  const bad = Math.abs(s.residual.fxN) > tolerance || Math.abs(s.residual.fyN) > tolerance;
  const fx = s.inertialForces.reduce((sum: number, f: any) => sum + f.fxN, 0) as number;
  const fy = s.inertialForces.reduce((sum: number, f: any) => sum + f.fyN, 0) as number;
  const reactions = s.reactions.filter((r: any) => r.active).map((r: any) => `${r.anchor} ${r.fxN.toFixed(0)}/${r.fyN.toFixed(0)}`).join(" ");
  console.log(`${timeS.toFixed(4)} ${state.phase ?? "-"} root ${state.root.x.toFixed(4)},${state.root.y.toFixed(4)} v ${state.kinematics.comVelocity.x.toFixed(3)},${state.kinematics.comVelocity.y.toFixed(3)} inertia ${fx.toFixed(0)},${fy.toFixed(0)} | ${reactions} | residual ${s.residual.fxN.toFixed(1)},${s.residual.fyN.toFixed(1)} ${bad ? "ABOVE" : "ok"}`);
}
