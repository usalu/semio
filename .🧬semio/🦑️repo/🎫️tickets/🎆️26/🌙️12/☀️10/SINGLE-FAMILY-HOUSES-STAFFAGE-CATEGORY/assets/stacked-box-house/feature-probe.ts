/** 🔬️ Names the view, the pose and the covering shape behind a feature violation of one shape: `bun feature-probe.ts <band> <denominator> <shape> [cover,cover…]`; every view and pose is measured with the shape removed from the other views, then with each named cover removed.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const [band, denominator, shape, covers] = [process.argv[2]!, Number(process.argv[3]), process.argv[4]!, (process.argv[5] ?? "").split(",").filter(Boolean)];
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const probe = (label: string, keep: string, pose: string, without: string | null): void => {
  const copy = structuredClone(asset);
  const geometry = copy.representations[band].geometry;
  for (const view of Object.keys(geometry)) geometry[view] = geometry[view].filter((s: { id: string }) => (view === keep || s.id !== shape) && s.id !== without);
  const result = measureSuitability(copy, copy.representations[band], denominator, DEFAULT_PRINT_PROFILE, [pose]);
  console.log(label, JSON.stringify(result.violations.filter((v) => v.shapes.includes(shape)).map((v) => v.measuredMm)));
};
for (const view of Object.keys(asset.representations[band].geometry)) for (const pose of asset.poses) {
  probe(`${view} ${pose.id}`, view, pose.id, null);
  for (const cover of covers) probe(`${view} ${pose.id} without ${cover}`, view, pose.id, cover);
}
