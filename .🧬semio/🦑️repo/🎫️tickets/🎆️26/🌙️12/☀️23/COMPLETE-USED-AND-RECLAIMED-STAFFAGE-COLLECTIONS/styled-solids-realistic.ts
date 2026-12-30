/** 🧾️ Hashes the axonometric SVG of realistic assets (all presets, all scales, four graphic views, two cameras) so a change of the depiction can be compared before and after. Run: `<bun> styled-solids-realistic.ts <out.json>`. */
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const S = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { depict, defaultDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
await loadAxonometric();
const slugs = ["reclaimed-washbasin", "used-washbasin-vanity", "apple-tree", "agave", "used-zither", "reclaimed-fire-door"];
const out: Record<string, string> = {};
for (const slug of slugs) {
  const asset = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug).asset;
  for (const scale of [50, 100, 200, 500]) for (const view of ["light-solid", "light-line"]) for (const azimuthDeg of [-35, 145]) {
    const key = `${slug}|${scale}|${view}|${azimuthDeg}`;
    try {
      const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } });
      const svg = writeSvg(depict(state, { ...defaultDepictionOptions("realistic", view, "en", scale, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg: 25 } }));
      out[key] = createHash("sha256").update(svg).digest("hex");
    } catch (error) {
      out[key] = `refused ${(error as Error).name}`;
    }
  }
}
writeFileSync(process.argv[2]!, JSON.stringify(out, null, 1));
console.log(Object.keys(out).length, "renderings,", Object.values(out).filter((v) => v.startsWith("refused")).length, "refused");
