/** 🦾️ A diagnosis, never a write: `bun geometry.ts <file.json> <clip id> <count>` prints at evenly spaced times of the clip the pelvis, the left shoulder, elbow and grip, the handle and the wheel patch of the case in the world (mm), the angles of arm, forearm, hand and case, the reach from shoulder to grip against the straight arm and the angle between the line shoulder to grip and the line handle to wheel.
 * @see ../🧰️fable-balance-b/audit.ts — limits, wheel speed and hand-to-handle distance */
import { readFileSync } from "node:fs";
import { sampleClip } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { solveChain } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

const [file, clipId, count] = process.argv.slice(2) as [string, string, string];
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const clip = asset.clips.find((c: any) => c.id === clipId);
const mm = (p: { x: number; y: number }) => `${(p.x * 1000).toFixed(0)},${(p.y * 1000).toFixed(0)}`;
for (let i = 0; i < Number(count); i++) {
  const t = (clip.durationS * i) / Number(count);
  const q = sampleClip(asset, clip, t) as any;
  const frames = solveChain(asset.rig, q.offsets, q.root) as any;
  const origin = (bone: string) => ({ x: frames[bone].frame.o[0], y: frames[bone].frame.o[1] });
  const anchor = (id: string) => {
    const a = asset.anchors.find((x: any) => x.id === id);
    const { o, u, v, w } = frames[a.bone].frame;
    return { x: o[0] + u[0] * a.x + v[0] * a.y + w[0] * (a.z ?? 0), y: o[1] + u[1] * a.x + v[1] * a.y + w[1] * (a.z ?? 0) };
  };
  const [shoulder, elbow, grip, handle, wheel] = [origin("arm-l"), origin("forearm-l"), anchor("grip-l"), anchor("case-handle"), anchor("case-wheel-patch")];
  const reach = Math.hypot(grip.x - shoulder.x, grip.y - shoulder.y);
  const kink = ((Math.atan2(grip.y - shoulder.y, grip.x - shoulder.x) - Math.atan2(wheel.y - handle.y, wheel.x - handle.x)) * 180) / Math.PI;
  const o = q.offsets;
  console.log(`${t.toFixed(3)} root ${mm(q.root)} shoulder ${mm(shoulder)} elbow ${mm(elbow)} grip ${mm(grip)} handle ${mm(handle)} wheel ${mm(wheel)} | arm ${o["arm-l"].angleDeg.toFixed(2)} forearm ${o["forearm-l"].angleDeg.toFixed(2)} hand ${o["hand-l"].angleDeg.toFixed(2)} case ${o.suitcase.angleDeg.toFixed(2)} lift ${(o["case-lift"].dx * 1000).toFixed(1)} slide ${(o["case-slide"].dx * 1000).toFixed(1)} torso ${o.torso.angleDeg.toFixed(2)} | reach ${(reach * 1000).toFixed(1)} kink ${kink.toFixed(1)}`);
}
