/** 🧲 Prints where contact anchors are over a clip (or in every pose): world x and y of each named anchor and whether the state lists it as a contact, so a contact span can be decided from the motion.
 * Usage: `bun anchor-track.ts <asset document json> <clip id | --poses> <anchor,anchor> [t0 t1 step]`. */
import { readFileSync } from "node:fs";
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const [file, clip, names, t0 = "0", t1, step = "0.25"] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset as Asset;
const anchors = names!.split(",");
const row = (label: string, state: ReturnType<typeof evaluate>): void =>
  console.log(`${label} ${anchors.map((a) => `${a} x ${state.anchors[a]!.at.x.toFixed(4)} y ${state.anchors[a]!.at.y.toFixed(4)} ${state.contacts.includes(a) ? "on" : "off"}`).join(" | ")}`);
if (clip === "--poses") for (const pose of asset.poses) row(pose.id, evaluate(asset, { kind: "pose", pose: pose.id }));
else {
  const end = t1 === undefined ? asset.clips.find((c) => c.id === clip)!.durationS : Number(t1);
  for (let t = Number(t0); t <= end + 1e-9; t += Number(step)) row(`t ${t.toFixed(3)}`, evaluate(asset, { kind: "clip", clip: clip!, timeS: t }));
}
