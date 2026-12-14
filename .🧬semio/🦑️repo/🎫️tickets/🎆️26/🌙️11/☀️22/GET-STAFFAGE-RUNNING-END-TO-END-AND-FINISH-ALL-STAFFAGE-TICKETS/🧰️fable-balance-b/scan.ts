/** 🔬️ A diagnosis, never a write: `bun scan.ts <file.json> <clip id> <grid>… [--profile <from s> <to s> <count>]` solves the structure of one clip as the check CLI does on each named grid (a number is that many evenly spaced times, `fine` is every key, contact, phase and event time with the midpoints between them, `near` adds times 1 ms and 5 ms either side of each of those) and prints the times above the tolerance of the check; `--profile` prints per time the root, the speed of the centre of mass, the inertial sums and the active reactions.
 * @see ../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/scan.ts — the scan of a whole file */
import { readFileSync } from "node:fs";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const argv = process.argv.slice(2);
const at = argv.indexOf("--profile");
const [file, clipId, ...grids] = at < 0 ? argv : argv.slice(0, at);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const clip = asset.clips.find((c: any) => c.id === clipId);
const marksOf = (): number[] => [...new Set([0, clip.durationS, ...clip.keys.map((k: any) => k.t), ...clip.contacts.flatMap((s: any) => [s.fromS, s.toS]), ...clip.phases.flatMap((p: any) => [p.fromS, p.toS]), ...(clip.events ?? []).map((e: any) => e.t)].filter((t: number) => t >= 0 && t <= clip.durationS))].sort((a, b) => a - b) as number[];
const timesOf = (grid: string): number[] => {
  const marks = marksOf();
  if (grid === "fine") return marks.flatMap((t, i) => (i === 0 ? [t] : [(marks[i - 1]! + t) / 2, t]));
  if (grid === "near") return [...new Set(marks.flatMap((t) => [t - 0.005, t - 0.001, t, t + 0.001, t + 0.005]).filter((t) => t >= 0 && t <= clip.durationS))].sort((a, b) => a - b);
  return Array.from({ length: Number(grid) }, (_, i) => (clip.durationS * i) / Math.max(1, Number(grid) - 1));
};
const solve = (timeS: number) => {
  const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS } as any) as any;
  const s = solveStructure(state) as any;
  const tolerance = Math.max(1e-6, s.totalMassKg * s.gravityMS2 * 1e-6);
  const supported = s.reactions.some((r: any) => r.active);
  const flight = clip.phases.some((p: any) => p.id === state.phase && p.ballistic === true);
  return { state, s, tolerance, bad: supported ? Math.abs(s.residual.fxN) > tolerance || Math.abs(s.residual.fyN) > tolerance : !flight, supported };
};
for (const grid of grids) {
  const times = timesOf(grid);
  const above: string[] = [];
  for (const timeS of times) {
    try {
      const r = solve(timeS);
      if (r.bad) above.push(`${timeS.toFixed(4)}:${r.supported ? `${r.s.residual.fxN.toFixed(2)},${r.s.residual.fyN.toFixed(2)}` : "unsupported"}`);
    } catch (error) {
      above.push(`${timeS.toFixed(4)}:ERROR ${(error as Error).message.slice(0, 80)}`);
    }
  }
  console.log(`${asset.id} ${clip.id} ${grid} ${above.length}/${times.length} ${above.length ? above.slice(0, 40).join(" ") : "clean"}`);
}
if (at >= 0) {
  const [t0, t1, count] = argv.slice(at + 1).map(Number) as [number, number, number];
  for (let i = 0; i < count; i++) {
    const timeS = t0 + ((t1 - t0) * i) / Math.max(1, count - 1);
    const { state, s, bad } = solve(timeS);
    const fx = s.inertialForces.reduce((sum: number, f: any) => sum + f.fxN, 0) as number;
    const fy = s.inertialForces.reduce((sum: number, f: any) => sum + f.fyN, 0) as number;
    const reactions = s.reactions.filter((r: any) => r.active).map((r: any) => `${r.anchor} ${r.fxN.toFixed(0)}/${r.fyN.toFixed(0)}`).join(" ");
    console.log(`${timeS.toFixed(4)} ${state.phase ?? "-"} root ${state.root.x.toFixed(4)},${state.root.y.toFixed(4)} v ${state.kinematics.comVelocity.x.toFixed(3)},${state.kinematics.comVelocity.y.toFixed(3)} inertia ${fx.toFixed(0)},${fy.toFixed(0)} | ${reactions} | residual ${s.residual.fxN.toFixed(2)},${s.residual.fyN.toFixed(2)} ${bad ? "ABOVE" : "ok"}`);
  }
}
