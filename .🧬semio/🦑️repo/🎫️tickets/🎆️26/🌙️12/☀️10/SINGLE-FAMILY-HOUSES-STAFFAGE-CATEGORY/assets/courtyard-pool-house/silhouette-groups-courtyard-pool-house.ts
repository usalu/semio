/** 🔦️ Finds which parts carry the silhouette distance of one view: `bun silhouette-groups-courtyard-pool-house.ts <file> <scale> <view> <id prefix>…` measures the view once whole and once without the solids and shapes of each prefix. */
import { readFileSync } from "node:fs";
import { featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { measureView, worldSolids } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const [file, scaleText, view, ...prefixes] = process.argv.slice(2);
const scale = Number(scaleText);
for (const prefix of [undefined, ...prefixes]) {
  const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
  if (prefix !== undefined) {
    const keep = (s: { id: string }): boolean => !s.id.startsWith(prefix);
    asset.volumes[scaleText!].body = asset.volumes[scaleText!].body.filter(keep);
    for (const v of Object.keys(asset.representations[scaleText!].geometry)) asset.representations[scaleText!].geometry[v] = asset.representations[scaleText!].geometry[v].filter(keep);
  }
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose } as never, { kind: "scale", scale: { denominator: scale } } as never);
  const solids = worldSolids(asset, state.bones as never, scale).filter((w) => w.texture !== true);
  const m = measureView(asset, state, solids, view as never, scale, undefined, featureOf(scale as never));
  console.log(prefix ?? "(whole)", m.hausdorffM.toFixed(4), m.iou.toFixed(4));
}
