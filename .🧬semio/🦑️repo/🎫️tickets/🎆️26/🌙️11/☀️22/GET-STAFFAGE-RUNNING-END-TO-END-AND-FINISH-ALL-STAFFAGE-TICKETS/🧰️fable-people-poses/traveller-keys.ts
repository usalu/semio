/** 🦵️ Gives the six key poses of the walk of `traveller-with-rolling-suitcase` the legs, trunk, arm and case that the clip `pull-walk` has at their time of the cycle: `bun traveller-keys.ts <catalog file> <out file>` states in each key pose every channel of the key of that time (the pose the key builds on with the key's own channels over it; the spin of the case wheels is left out, a pose has none), proves that the clip samples to the same offsets and root as before at 481 instants, prints every channel it changed and writes the document in the form of the catalog file. The clip is not touched.
 * @see ../🧰️fable-balance-b2/repose.ts — arm and case of the same poses */
import { readFileSync, writeFileSync } from "node:fs";
import { sampleClip } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";

const [file, out] = process.argv.slice(2) as [string, string];
const text = readFileSync(file, "utf8");
const doc = JSON.parse(text);
if (JSON.stringify(doc, null, 1) + "\n" !== text) throw new Error("the catalog file is not in the form this tool writes");
const asset = doc.asset;
const clip = asset.clips.find((c: any) => c.id === "pull-walk");
const WALK: Record<string, number> = { "contact-left": 0, "loading-left": 0.15, "passing-left": 0.3, "contact-right": 0.6, "loading-right": 0.75, "passing-right": 0.9 };
const instants = Array.from({ length: 481 }, (_, i) => (clip.durationS * i) / 481);
const sampled = (): string => JSON.stringify(instants.map((t) => { const s = sampleClip(asset, clip, t) as any; return [s.offsets, s.root]; }));
const before = sampled();
const stated = Object.fromEntries(Object.entries(WALK).map(([id, t]) => {
  const key = clip.keys.find((k: any) => Math.abs(k.t - t) < 1e-9);
  const base = asset.poses.find((p: any) => p.id === key.pose).bones;
  const bones: Record<string, Record<string, number>> = structuredClone(base);
  for (const [bone, channels] of Object.entries(key.bones ?? {}) as [string, Record<string, number>][]) if (bone !== "case-wheels") bones[bone] = { ...bones[bone], ...channels };
  return [id, bones];
}));
let changed = 0;
for (const [id, bones] of Object.entries(stated)) {
  const pose = asset.poses.find((p: any) => p.id === id);
  if (pose.key !== true) throw new Error(`${id} is no key pose`);
  for (const bone of new Set([...Object.keys(pose.bones), ...Object.keys(bones)]))
    for (const channel of new Set([...Object.keys(pose.bones[bone] ?? {}), ...Object.keys(bones[bone] ?? {})])) {
      const [was, now] = [pose.bones[bone]?.[channel], bones[bone]?.[channel]];
      if (was === now) continue;
      changed++;
      console.log(`${id} ${bone}.${channel}: ${was} -> ${now}`);
    }
  pose.bones = Object.fromEntries([...Object.keys(pose.bones), ...Object.keys(bones).filter((b) => !(b in pose.bones))].filter((b) => b in bones).map((b) => [b, bones[b]]));
}
if (sampled() !== before) throw new Error("the clip changed");
console.log(`${changed} channel(s) restated, pull-walk samples as before at ${instants.length} instants`);
writeFileSync(out, JSON.stringify(doc, null, 1) + "\n");
