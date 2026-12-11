/** 🔬️ Where a filled shape is thin on paper: thin.ts <id|file.json> <scale> <shape id> prints per pose that is no key pose and per planar viewpoint the feature width of what is visible of the shape (as `measureSuitability` measures it, pen included), its box on paper and the nearer filled shapes that cover it, so the view and pose of a `suitability-feature` finding are seen.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts — `measureDrawn`, which this repeats for one shape */
import { join } from "node:path";
import { S, readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

const { DEFAULT_PRINT_PROFILE, featureWidthMm, visibleFeatureWidthMm } = await import(join(S, "🔨️modules", "🖨️representation", "🟦️.ts"));
const { prepare, sourceOf } = await import(join(S, "🔨️modules", "🎨️depiction", "🧩️shapes", "🟦️.ts"));
const { evaluateDrawing } = await import(join(S, "🔨️modules", "🧮️evaluation", "🟦️.ts"));
const { PLANAR_VIEWPOINTS } = await import(join(S, "🧬️schema", "🟦️.ts"));
const [name, scale, id] = process.argv.slice(2) as [string, string, string];
const asset = readDoc(name).doc.asset;
const min = DEFAULT_PRINT_PROFILE.minFeatureMm as number;
for (const pose of asset.poses.filter((p: any) => !p.key)) {
  const state = evaluateDrawing(asset, { kind: "pose", pose: pose.id }, { kind: "scale", scale: { denominator: Number(scale) } });
  const source = sourceOf(state);
  for (const viewpoint of PLANAR_VIEWPOINTS) {
    const prepared = prepare(state, viewpoint, source, 1000 / Number(scale)) as any[];
    for (const p of prepared.filter((q) => q.shape.id === id && q.closed && q.shape.filled)) {
      const covers = prepared.filter((q) => q.occluder !== null && q.order > p.order && q.box.minX <= p.box.maxX && p.box.minX <= q.box.maxX && q.box.minY <= p.box.maxY && p.box.minY <= q.box.maxY);
      const box = `${(p.box.maxX - p.box.minX).toFixed(3)} x ${(p.box.maxY - p.box.minY).toFixed(3)}`;
      if (covers.length === 0) { console.log(`${pose.id} ${viewpoint}: ${(featureWidthMm(p.rings, min, -Infinity) + p.weightMm).toFixed(3)} mm uncovered, box ${box}, pen ${p.weightMm}`); continue; }
      const visible = visibleFeatureWidthMm(p.rings, covers.map((q) => ({ rings: q.occluder.rings, penMm: q.weightMm })), min, -Infinity);
      console.log(`${pose.id} ${viewpoint}: ${visible === null ? "covered" : `${(Math.max(visible.widthMm, Math.min(visible.boxMinMm, min)) + p.weightMm).toFixed(3)} mm (raw ${visible.widthMm.toFixed(3)}, visible box ${visible.boxMinMm.toFixed(3)})`}, box ${box}, pen ${p.weightMm}, under ${covers.map((q) => q.shape.id).join(", ")}`);
    }
  }
}
