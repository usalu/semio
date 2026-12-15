/** 🔬️ Lists the print feature width of every filled shape of an asset file per pose and viewpoint at the given scales, with the same measurement as the suitability check, and the suitability verdict itself.
 * Usage: `feature.ts <asset json> <scales, e.g. 200,500> [list below mm, default 0.26]`; prints `scale pose viewpoint shape width raw boxMin pen covers` (the nearer filled shapes over it) sorted by width.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts — `measureSuitability`, whose feature loop this repeats */
import { readFileSync } from "node:fs";
import { PLANAR_VIEWPOINTS, type Asset, type AuthoredRepresentation } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { prepare, sourceOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧩️shapes/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, featureWidthMm, measureSuitability, visibleFeatureWidthMm } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const [file, scales, below = "0.26"] = process.argv.slice(2);
const { asset } = JSON.parse(readFileSync(file!, "utf8")) as { asset: Asset };
const profile = DEFAULT_PRINT_PROFILE;
for (const denominator of scales!.split(",").map(Number)) {
  const rows: { line: string; width: number }[] = [];
  for (const pose of asset.poses.filter((p) => !p.key)) {
    const state = evaluateDrawing(asset, { kind: "pose", pose: pose.id }, { kind: "scale", scale: { denominator } });
    const source = sourceOf(state);
    for (const viewpoint of PLANAR_VIEWPOINTS) {
      const prepared = prepare(state, viewpoint, source, 1000 / denominator);
      for (const p of prepared.filter((q) => q.closed && q.shape.filled && q.shape.role !== "ground")) {
        const covers = prepared.flatMap((q) => (q.occluder !== null && q.order > p.order && q.box.minX <= p.box.maxX && p.box.minX <= q.box.maxX && q.box.minY <= p.box.maxY && p.box.minY <= q.box.maxY ? [{ rings: q.occluder.rings, penMm: q.weightMm, id: q.shape.id }] : []));
        let raw = featureWidthMm(p.rings, profile.minFeatureMm);
        let boxMin = Math.min(p.box.maxX - p.box.minX, p.box.maxY - p.box.minY);
        const whole = boxMin;
        if (covers.length > 0) {
          const visible = visibleFeatureWidthMm(p.rings, covers, profile.minFeatureMm);
          if (visible === null) continue;
          raw = visible.widthMm;
          boxMin = visible.boxMinMm;
        }
        const width = Math.max(raw, Math.min(boxMin, profile.minFeatureMm)) + p.weightMm;
        if (width < Number(below)) rows.push({ width, line: `1:${denominator} ${pose.id} ${viewpoint} ${p.shape.id} width ${width.toFixed(3)} raw ${raw.toFixed(3)} box ${boxMin.toFixed(3)} of ${whole.toFixed(3)} pen ${p.weightMm} covers ${covers.map((c) => c.id).join(",")}` });
      }
    }
  }
  for (const row of rows.sort((a, b) => a.width - b.width)) console.log(row.line);
  const s = measureSuitability(asset, asset.representations[`${denominator}`] as AuthoredRepresentation, denominator, profile);
  console.log(`1:${denominator} ${s.suitable ? "suitable" : "UNSUITABLE"} stroke ${s.minStrokeMm} gap ${s.minGapMm.toFixed(3)} feature ${s.minFeatureMm.toFixed(3)} ${s.violations.map((v) => `${v.check} ${v.shapes.join("+")} ${v.measuredMm.toFixed(3)}`).join("; ")}`);
}
