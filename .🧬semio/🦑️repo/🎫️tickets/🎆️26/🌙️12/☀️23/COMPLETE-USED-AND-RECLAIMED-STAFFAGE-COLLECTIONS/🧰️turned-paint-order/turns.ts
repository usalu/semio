/** 🔄️ Lists for the default pose of every asset the drawn bones whose view direction is turned against rest, per view, with the largest turn in degrees. */
import { VIEWS, files, load } from "./common.ts";

const { solveChain, restFrames } = await load("🦴️rig/🟦️.ts");
const { sampleOf } = await load("🧮️evaluation/🟦️.ts");
const AXIS = { elevation: 2, front: 0, plan: 1 } as const;
let assets = 0, turnedAssets = 0, poses = 0, turnedPoses = 0;
const worst: [number, string][] = [];
for (const { asset } of (await files.loadCatalogFromFiles()).loaded) {
  assets++;
  const rest = restFrames(asset.rig);
  for (const pose of asset.poses) {
    const sample = sampleOf(asset, { kind: "pose", pose: pose.id });
    const now = solveChain(asset.rig, sample.offsets, sample.root);
    const drawn = new Set<string>(Object.values<any>(asset.representations).flatMap((r) => (r.geometry === undefined ? [] : VIEWS.flatMap((v) => (r.geometry[v] ?? []).map((s: any) => s.bone)))));
    let turn = 0;
    for (const bone of drawn) for (const view of VIEWS) {
      const i = AXIS[view], a = rest[bone]?.frame, b = now[bone]?.frame;
      if (a === undefined) continue;
      turn = Math.max(turn, (Math.acos(Math.min(1, a.u[i] * b.u[i] + a.v[i] * b.v[i] + a.w[i] * b.w[i])) * 180) / Math.PI);
    }
    poses++;
    if (turn > 0.5) turnedPoses++;
    if (pose.id === asset.presentation.defaultPose && turn > 0.5) { turnedAssets++; worst.push([turn, `${asset.id}:${pose.id}`]); }
  }
}
console.log(`assets ${assets}, default pose turned ${turnedAssets}; poses ${poses}, turned ${turnedPoses}`);
console.log(worst.sort((a, b) => b[0] - a[0]).map(([t, n]) => `${t.toFixed(0)} ${n}`).join("\n"));
