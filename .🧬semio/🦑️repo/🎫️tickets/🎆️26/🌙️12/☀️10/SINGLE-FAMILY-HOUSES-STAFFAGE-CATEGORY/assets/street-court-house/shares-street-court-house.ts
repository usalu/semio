/** 🫧 Prints per thermal solid of a region how its surface splits into air, cover and cavity, as the coverage rule measures it: `bun shares-street-court-house.ts <scale> <region,…>`. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { exposedShares, featureOf, outsideOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { rememberedReach, SEAM_FEATURES } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧮️measures/🟦️.ts";
import { worldSolids } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const d = Number(process.argv[2]);
const regions = (process.argv[3] ?? "").split(",");
const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
const body = worldSolids(asset, state.bones as never, d, "body");
const worlds = worldSolids(asset, state.bones as never, d, "thermal", body);
const feature = featureOf(d);
const probe = Math.max(1e-4, 0.02 * feature);
const air = outsideOf(worlds, feature, probe);
const list = asset.volumes[String(d)].thermal as readonly { id: string; region: string; layer?: string }[];
for (const region of regions) {
  const own = new Set(list.filter((s) => s.region === region).map((s) => s.id));
  const mine = worlds.filter((w) => own.has(w.id));
  const reached = rememberedReach((base, normal) => air.reach(base, normal, (solid) => mine.includes(solid)));
  const all = exposedShares(mine, mine, [], () => false, probe, SEAM_FEATURES * feature, reached);
  console.log(region, "all", all.air.toFixed(1), all.cover.toFixed(1), all.cavity.toFixed(1));
  for (const w of mine) {
    const one = exposedShares([w], mine, [], () => false, probe, SEAM_FEATURES * feature, rememberedReach((base, normal) => air.reach(base, normal, (solid) => mine.includes(solid))));
    if (one.air + one.cover + one.cavity > 0.5) console.log("  ", w.id, list.find((s) => s.id === w.id)?.layer ?? "", "air", one.air.toFixed(1), "cover", one.cover.toFixed(1), "cavity", one.cavity.toFixed(1));
  }
}
