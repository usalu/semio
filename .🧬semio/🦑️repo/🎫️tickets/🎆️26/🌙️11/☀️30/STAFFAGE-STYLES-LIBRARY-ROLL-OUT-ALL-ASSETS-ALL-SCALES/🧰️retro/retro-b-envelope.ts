/** 📏 Retro-b envelope table: per asset and scale the largest edge deviation of the retro drawing from the realistic one per view (default pose) and of the retro body from the realistic body per axis (rest), as `validateRendition` measures them, plus the issue count of `validateRendition` against the registry as it is on disk.
 *
 * Run: <bun> retro-b-envelope.ts <slug> [<slug> …]
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateRendition, boxDeviation } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { restBounds, boundsDeviation } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");

const slugs = process.argv.slice(2);
const root = DEFAULT_CATALOG_ROOT;
const style = (await loadStyles(root)).map((e: any) => e.style).find((s: any) => s.id === "retro");
const catalog = await loadCatalogFromFiles(root, undefined, new Set(slugs));
const pct = (v: number): string => (v * 100).toFixed(1);
for (const slug of slugs) {
  const loaded = catalog.loaded.find((l: any) => l.asset.id === slug);
  const asset = loaded.asset;
  const rendition = (await readRendition(loaded.categoryFolder, loaded.folder, "retro", root)).rendition;
  const issues = validateRendition(asset, style, rendition);
  console.log(`${slug}: validateRendition ${issues.length} issue(s)${issues.slice(0, 5).map((i: any) => `\n  ${i.code} ${i.path}`).join("")}`);
  for (const scale of Object.keys(rendition.representations)) {
    const denominator = Number(scale);
    const realistic = asset.representations[scale];
    const boxes = (geometry: unknown): Record<string, any> => {
      const derived = { ...asset, representations: { ...asset.representations, [scale]: { ...realistic, geometry } } };
      const state = evaluate(derived, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } });
      return Object.fromEntries(["elevation", "front", "plan"].map((view) => { const points = state.shapes[view].filter((e: any) => e.shape.role !== "ground").flatMap((e: any) => e.rings.flat()); const xs = points.map((p: any) => p.x), ys = points.map((p: any) => p.y); return [view, { x0: Math.min(...xs), x1: Math.max(...xs), y0: Math.min(...ys), y1: Math.max(...ys) }]; }));
    };
    const styled = boxes(rendition.representations[scale].geometry);
    const reference = boxes(realistic.geometry);
    const flat = ["elevation", "front", "plan"].map((view) => pct(boxDeviation(styled[view], reference[view])));
    const body = boundsDeviation(restBounds(asset, rendition.volumes[scale].body, denominator), restBounds(asset, asset.volumes[scale].body, denominator)).map(pct);
    const g = rendition.representations[scale].geometry;
    console.log(`  1:${scale} | ${g.elevation.length}/${g.front.length}/${g.plan.length} | ${rendition.volumes[scale].body.length} | 2D ${flat.join(" / ")} % | 3D ${body.join(" / ")} %`);
  }
}
