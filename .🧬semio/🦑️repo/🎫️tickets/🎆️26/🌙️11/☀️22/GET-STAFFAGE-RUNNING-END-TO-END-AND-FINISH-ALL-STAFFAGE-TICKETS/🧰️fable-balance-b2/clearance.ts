/** 👟️ A diagnosis, never a write: `bun clearance.ts <file.json> <clip id>` samples the clip 481 times and prints for heel, ball, ankle and knee of both legs the least distance to the shell of the case (the box `case-shell` of the 1:50 volume in the frame of its bone, all three axes) with its time, so a re-posed arm cannot pull the case into the trailing leg unnoticed.
 * @see ./geometry.ts — arm and case in the world */
import { readFileSync } from "node:fs";
import { sampleClip } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { solveChain } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

const [file, clipId] = process.argv.slice(2) as [string, string];
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const clip = asset.clips.find((c: any) => c.id === clipId);
const shell = asset.volumes["50"].body.find((s: any) => s.id === "case-shell");
const least = new Map<string, { d: number; t: number; local: number[] }>();
for (let i = 0; i <= 480; i++) {
  const t = Math.min((clip.durationS * i) / 480, clip.durationS - 1e-9);
  const q = sampleClip(asset, clip, t) as any;
  const frames = solveChain(asset.rig, q.offsets, q.root) as any;
  const world = (bone: string, x = 0, y = 0, z = 0): number[] => {
    const { o, u, v, w } = frames[bone].frame;
    return [0, 1, 2].map((k) => o[k] + u[k] * x + v[k] * y + w[k] * z);
  };
  const points: Record<string, number[]> = {};
  for (const side of ["l", "r"]) {
    for (const id of [`heel-${side}`, `ball-${side}`]) {
      const a = asset.anchors.find((x: any) => x.id === id);
      points[id] = world(a.bone, a.x, a.y, a.z ?? 0);
    }
    points[`ankle-${side}`] = world(`foot-${side}`);
    points[`knee-${side}`] = world(`shank-${side}`);
  }
  const { o, u, v, w } = frames.suitcase.frame;
  for (const [id, p] of Object.entries(points)) {
    const rel = [0, 1, 2].map((k) => p[k]! - o[k]);
    const local = [u, v, w].map((axis: number[]) => axis[0]! * rel[0]! + axis[1]! * rel[1]! + axis[2]! * rel[2]!);
    const out = local.map((c, k) => Math.max(0, Math.abs(c - shell.transform.translation[k]) - shell.size[k] / 2));
    const inside = Math.min(...local.map((c, k) => shell.size[k] / 2 - Math.abs(c - shell.transform.translation[k])));
    const d = Math.hypot(...out) || -inside;
    if (d < (least.get(id)?.d ?? Infinity)) least.set(id, { d, t, local });
  }
}
for (const [id, { d, t, local }] of least) console.log(`${id}: ${(d * 1000).toFixed(0)} mm from the shell at ${t.toFixed(3)} s (along ${(local[0]! * 1000).toFixed(0)}, across ${(local[1]! * 1000).toFixed(0)}, sideways ${(local[2]! * 1000).toFixed(0)} mm in the frame of the case)`);
