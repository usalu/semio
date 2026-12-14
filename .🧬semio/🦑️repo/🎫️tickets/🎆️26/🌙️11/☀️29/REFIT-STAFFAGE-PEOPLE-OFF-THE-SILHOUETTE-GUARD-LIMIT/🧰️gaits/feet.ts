/** 👣️ A diagnosis, never a write: `bun feet.ts <id|file.json> <clip id> <samples|keys> <anchor>…` evaluates the clip at evenly spaced times (or at its key times with `keys`) and prints per time the contacts, the root, the world position of every named anchor in millimetres and the world angle of the bone each anchor sits on, so sliding of a planted anchor, a foot that is not flat and a pelvis path that is not smooth can be read off. Run it through `run.sh` of lane A.
 * @see ./profile.ts — the forces of the same times */
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const [name, clip, count, ...anchors] = process.argv.slice(2) as string[];
const asset = readDoc(name!).doc.asset;
const found = asset.clips.find((c: any) => c.id === clip) as { durationS: number; keys: { t: number }[] };
const times = count === "keys" ? found.keys.map((key) => key.t) : Array.from({ length: Number(count) }, (_, i) => (found.durationS * i) / Math.max(1, Number(count) - 1));
for (const timeS of times) {
  const state = evaluate(asset, { kind: "clip", clip, timeS } as any) as any;
  const at = anchors.map((id) => `${id} ${(state.anchors[id].at.x * 1000).toFixed(2)},${(state.anchors[id].at.y * 1000).toFixed(2)} ${((state.bones[state.anchors[id].anchor.bone].angleRad * 180) / Math.PI).toFixed(3)}°`).join(" | ");
  console.log(`${timeS.toFixed(4)} [${state.contacts.join(" ")}] root ${(state.root.x * 1000).toFixed(2)},${(state.root.y * 1000).toFixed(2)} | ${at}`);
}
