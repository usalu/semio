/** 🔎️ Prints the stand manoeuvre poses of a two-wheeler (root, anchors, hubs, world wheel rotation), to read the conventions its author used: `inspect-stand.ts <asset json>…`. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

for (const file of process.argv.slice(2)) {
  const asset = (JSON.parse(readFileSync(resolve(file), "utf8")) as AssetDocument).asset;
  console.log(asset.id);
  let once = true;
  for (const id of ["rolled-to-stop", "stand-touchdown", "rear-tyre-rising", "rock-onto-stand", "stand-upright", "parked-stopped", "parked-on-stand"]) {
    const state = evaluate(asset, { kind: "pose", pose: id });
    if (once) console.log(JSON.stringify(state.bones["wheel-f"])), (once = false);
    const pose = asset.poses.find((p) => p.id === id)!;
    const at = (a: string) => `${state.anchors[a]!.at.x.toFixed(6)},${state.anchors[a]!.at.y.toFixed(6)}`;
    console.log(`${id}: root ${state.root.x.toFixed(6)},${state.root.y.toFixed(6)},${state.root.angleDeg.toFixed(6)} stand ${pose.bones["stand"]?.angleDeg} wf ${pose.bones["wheel-f"]?.angleDeg} wr ${pose.bones["wheel-r"]?.angleDeg} | cf ${at("contact-f")} cr ${at("contact-r")} foot ${at("stand-foot-left")} | hubF ${JSON.stringify(state.bones["wheel-f"]).slice(0, 160)}`);
  }
}
