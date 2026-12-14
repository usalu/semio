/** 🪡️ Where a filled shape prints thinner than the smallest feature of a print profile: `bun sliver.ts <id|file.json> <scale> [profile]` repeats the feature measurement of the representation module (`measureDrawn`: the visible part of every filled shape per pose and planar viewpoint) and prints every pose and view in which a shape is below the profile, with its width in paper millimetres, its own smallest side and the nearer shapes that cover it. Diagnosis only; run it through `run.sh` of lane A.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts — the rule it repeats */
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { PLANAR_VIEWPOINTS } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { prepare, sourceOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧩️shapes/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { featureWidthMm, printProfile, visibleFeatureWidthMm } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const [arg, scaleText, profileId] = process.argv.slice(2);
const asset = readDoc(arg!).doc.asset;
const scale = Number(scaleText);
const profile = (printProfile as any)(profileId ?? "office-laser");
const k = 1000 / scale;
let found = 0;
for (const pose of asset.poses.filter((p: any) => !p.key)) {
  const state = evaluateDrawing(asset, { kind: "pose", pose: pose.id }, { kind: "scale", scale: { denominator: scale } } as any);
  const source = sourceOf(state);
  for (const viewpoint of PLANAR_VIEWPOINTS) {
    const prepared = prepare(state, viewpoint, source, k) as any[];
    const boxMinOf = (p: any): number => Math.min(p.box.maxX - p.box.minX, p.box.maxY - p.box.minY);
    for (const p of prepared.filter((q) => q.closed && q.shape.filled && q.shape.role !== "ground")) {
      const covers = prepared.filter((q) => q.occluder !== null && q.order > p.order && q.box.minX <= p.box.maxX && p.box.minX <= q.box.maxX && q.box.minY <= p.box.maxY && p.box.minY <= q.box.maxY);
      const atLeast = profile.minFeatureMm - p.weightMm + 1e-9;
      let raw: number;
      let boxMin: number;
      if (covers.length === 0) { raw = featureWidthMm(p.rings, profile.minFeatureMm, atLeast); boxMin = boxMinOf(p); }
      else {
        const visible = visibleFeatureWidthMm(p.rings, covers.map((q) => ({ rings: q.occluder.rings, penMm: q.weightMm })), profile.minFeatureMm, atLeast);
        if (visible === null) continue;
        raw = visible.widthMm; boxMin = visible.boxMinMm;
      }
      const width = Math.max(raw, Math.min(boxMin, profile.minFeatureMm)) + p.weightMm;
      if (width >= profile.minFeatureMm - 1e-9) continue;
      found++;
      console.log(`${asset.id} 1:${scale} ${pose.id} ${viewpoint} ${p.shape.id}@${p.shape.bone}: ${width.toFixed(3)} mm < ${profile.minFeatureMm} (raw ${raw.toFixed(3)}, smallest side ${boxMin.toFixed(3)} of ${boxMinOf(p).toFixed(3)}, pen ${p.weightMm}); covered by ${covers.map((q) => q.shape.id).join(", ") || "nothing"}`);
    }
  }
}
console.log(`${asset.id} 1:${scale}: ${found} shapes below the feature of ${profile.id ?? profileId ?? "office-laser"}`);
