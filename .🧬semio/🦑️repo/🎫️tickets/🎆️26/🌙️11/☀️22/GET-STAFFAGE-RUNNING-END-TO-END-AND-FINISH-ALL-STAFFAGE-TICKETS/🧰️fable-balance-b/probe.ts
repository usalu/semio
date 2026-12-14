/** 🧭️ A diagnosis, never a write: `bun probe.ts <file.json> <clip id> <step s> <anchor>…` prints at every step of the clip the root (x less the mean advance, y) and for each named anchor its world place (x less the mean advance, y), so the path of the pelvis and of what it pulls or pushes shows.
 * @see ./lab.ts — the bench */
import { readFileSync } from "node:fs";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const [file, clipId, step, ...anchors] = process.argv.slice(2) as string[];
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const clip = asset.clips.find((c: any) => c.id === clipId);
const speed = (clip.advanceM ?? 0) / clip.durationS;
for (let t = 0; t <= clip.durationS + 1e-9; t += Number(step)) {
  const state = evaluate(asset, { kind: "clip", clip: clipId, timeS: Math.min(t, clip.durationS - 1e-9) } as any) as any;
  console.log(`${t.toFixed(4)} root ${((state.root.x - speed * t) * 1000).toFixed(2)} ${(state.root.y * 1000).toFixed(2)} ${anchors.map((id) => `${id} ${((state.anchors[id].at.x - speed * t) * 1000).toFixed(2)} ${(state.anchors[id].at.y * 1000).toFixed(2)}`).join(" ")} [${state.contacts.join(",")}]`);
}
