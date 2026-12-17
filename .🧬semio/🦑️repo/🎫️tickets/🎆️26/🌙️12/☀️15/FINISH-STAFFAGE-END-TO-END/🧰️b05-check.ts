/** 🩺️ Batch b05 helper: one process checks several assets at one scale: `validateAsset`, print suitability of the realistic drawing, silhouette of the realistic drawing against the realistic body, and per style `validateRendition` plus the silhouette of the styled drawing against the styled body.
 * Run: `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- <this file> --asset a,b [--scale 500] [--style goofy,manga] [--real-only true]`. Nothing is written. The official checks (catalog check, check-styles-all) remain the gate; this only saves queue time while iterating.
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateAsset } = await load("🔨️modules/🗂️catalog/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { DEFAULT_PRINT_PROFILE, measureSuitability } = await load("🔨️modules/🖨️representation/🟦️.ts");
const { measureAsset, extentOf, worldSolids } = await load("🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slugs = (flags.get("asset") ?? "").split(",").filter((s) => s !== "");
const scale = Number(flags.get("scale") ?? 500);
const onlyStyles = flags.get("style")?.split(",");
const realOnly = flags.get("real-only") === "true";
const root = DEFAULT_CATALOG_ROOT;
const styles = await loadStyles(root);
const catalog = await loadCatalogFromFiles(root, undefined, new Set(slugs));
const pct = (v: number): string => `${(v * 100).toFixed(1)}%`;
const boxOfShapes = (state: any, view: string): number[] => { const b = [Infinity, Infinity, -Infinity, -Infinity]; for (const e of state.shapes[view]) { if (e.shape.role === "ground") continue; for (const r of e.rings) for (const q of r) { b[0] = Math.min(b[0]!, q.x); b[1] = Math.min(b[1]!, q.y); b[2] = Math.max(b[2]!, q.x); b[3] = Math.max(b[3]!, q.y); } } return b; };
const fmt = (b: number[]): string => b.map((v) => v.toFixed(3)).join(" ");
let bad = 0;
for (const slug of slugs) {
  const loaded = catalog.loaded.find((l: any) => l.asset.id === slug);
  if (loaded === undefined) { console.log(`✗ ${slug}: unknown`); bad++; continue; }
  const asset = loaded.asset;
  console.log(`\n===== ${slug} 1:${scale}`);
  const rep = asset.representations[`${scale}`];
  if (rep?.status !== "authored") { console.log(`  realistic 1:${scale} is ${rep?.status}`); continue; }
  try {
    const issues = validateAsset(asset, {});
    const list = (Array.isArray(issues) ? issues : (issues.issues ?? [])) as any[];
    console.log(list.length === 0 ? "  validateAsset: ok" : `  validateAsset: ${list.length} issue(s)`);
    for (const i of list.slice(0, 25)) { console.log(`   ✗ ${i.code} ${i.path}: ${i.message?.en ?? i.message}`); }
    bad += list.length;
  } catch (e) { console.log(`  validateAsset threw: ${(e as Error).message}`); bad++; }
  try {
    const s = measureSuitability(asset, rep, scale, DEFAULT_PRINT_PROFILE);
    console.log(`  suitability: ${s.suitable ? "suitable" : "UNSUITABLE"} stroke ${s.minStrokeMm} gap ${s.minGapMm} feature ${Number(s.minFeatureMm).toFixed(3)}`);
    for (const v of s.violations) { console.log(`   ✗ ${v.check} ${v.shapes.join("+")}: ${v.measuredMm.toFixed(3)} < ${v.requiredMm}`); bad++; }
  } catch (e) { console.log(`  suitability threw: ${(e as Error).message}`); bad++; }
  for (const pose of asset.poses.filter((p: any) => !p.key).map((p: any) => p.id)) {
    try {
      const m = measureAsset(asset, scale, pose);
      const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: scale } });
      const ext = extentOf(worldSolids(asset, state.bones, scale).filter((w: any) => w.texture !== true));
      console.log(`  real ${pose}${pose === asset.presentation.defaultPose ? "*" : ""}: iou ${["elevation", "front", "plan"].map((v) => `${v} ${m.views[v].iou.toFixed(3)} (p95 ${(m.views[v].p95M * 1000).toFixed(0)}mm)`).join(", ")} | body min ${ext.min.map((v: number) => v.toFixed(3)).join(" ")} max ${ext.max.map((v: number) => v.toFixed(3)).join(" ")} | 2D box el ${fmt(boxOfShapes(state, "elevation"))} fr ${fmt(boxOfShapes(state, "front"))} pl ${fmt(boxOfShapes(state, "plan"))}`);
    } catch (e) { console.log(`  real silhouette ${pose} threw: ${(e as Error).message}`); bad++; }
  }
  if (realOnly) continue;
  for (const entry of styles) {
    const style = entry.style;
    if (style.id === "realistic" || style.rendition !== "file" || (onlyStyles !== undefined && !onlyStyles.includes(style.id))) continue;
    const document = await readRendition(loaded.categoryFolder, loaded.folder, style.id, root);
    if (document === null) { console.log(`  ${style.id}: no rendition`); continue; }
    const rendition = document.rendition;
    try {
      const issues = (validateRendition(asset, style, rendition) as any[]);
      const mine = issues.filter((i) => i.path.startsWith(`representations.${scale}`) || i.path.startsWith(`volumes.${scale}`) || i.path === "volumes" || i.path === "representations");
      console.log(`  ${style.id}: validateRendition ${issues.length === 0 ? "ok" : `${issues.length} issue(s), ${mine.length} at 1:${scale}`}`);
      for (const i of issues.slice(0, 12)) console.log(`   ✗ ${i.code} ${i.path}: ${i.message.en}`);
      bad += issues.length;
    } catch (e) { console.log(`  ${style.id}: validateRendition threw: ${(e as Error).message}`); bad++; }
    const drawing = rendition.representations?.[`${scale}`];
    const volume = rendition.volumes?.[`${scale}`];
    if (drawing === undefined || volume === undefined) { console.log(`  ${style.id}: no ${drawing === undefined ? "drawing" : "volume"} at 1:${scale}`); bad++; continue; }
    try {
      const clone = structuredClone(asset);
      clone.volumes[`${scale}`] = { ...clone.volumes[`${scale}`], body: volume.body.map(({ swatch: _s, ...solid }: any) => solid), thermal: [], structure: [] };
      for (const pose of [asset.presentation.defaultPose, ...asset.poses.filter((p: any) => !p.key && p.id !== asset.presentation.defaultPose).map((p: any) => p.id).slice(0, 1)]) {
        const state = evaluate(clone, { kind: "pose", pose }, { kind: "scale", scale: { denominator: scale } }, { style, rendition });
        const solids = worldSolids(clone, state.bones, scale).filter((w: any) => w.texture !== true);
        const ext = extentOf(solids);
        const axes: Record<string, [number, number]> = { elevation: [0, 1], front: [2, 1], plan: [0, 2] };
        const real = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: scale } });
        const parts: string[] = [];
        for (const view of ["elevation", "front", "plan"]) {
          const two = boxOfShapes(state, view), rb = boxOfShapes(real, view);
          const [ax, ay] = axes[view]!;
          const sil = [ext.min[ax], ext.min[ay], ext.max[ax], ext.max[ay]];
          const mag = (b: number[]): number[] => [Math.min(Math.abs(b[0]!), Math.abs(b[2]!)), b[1]!, Math.max(Math.abs(b[0]!), Math.abs(b[2]!)), b[3]!];
          const dev = (a: number[], b: number[]): number => { const w = b[2]! - b[0]!, h = b[3]! - b[1]!; return Math.max(Math.abs((a[2]! - a[0]!) - w) / w, Math.abs((a[3]! - a[1]!) - h) / h); };
          void mag;
          parts.push(`${view} n=${state.shapes[view].length} size3D-vs-2D ${pct(dev([sil[0], sil[1], sil[2], sil[3]], two))} 2D-vs-real ${pct(dev(two, rb))}${dev(two, rb) > style.envelope.tolerance ? " ENVELOPE!" : ""}`);
        }
        console.log(`  ${style.id} ${pose}: ${parts.join(" | ")}`);
      }
      const flat = structuredClone(clone);
      flat.representations[`${scale}`] = { ...asset.representations[`${scale}`], pens: style.pens[`${scale}`], hatches: [], geometry: Object.fromEntries(Object.entries(drawing.geometry).map(([v, list]: [string, any]) => [v, list.filter((s: any) => s.role !== "ground").map(({ swatch: _s, ...shape }: any) => shape)])) };
      const m = measureAsset(flat, scale, asset.presentation.defaultPose);
      const ious = ["elevation", "front", "plan"].map((v) => m.views[v].iou);
      console.log(`  ${style.id} 2D-vs-3D iou ${ious.map((v) => v.toFixed(3)).join(" ")} deviation ${pct(1 - Math.min(...ious))}${Math.min(...ious) < 0.95 ? " SILHOUETTE!" : ""}`);
      if (Math.min(...ious) < 0.95) bad++;
    } catch (e) { console.log(`  ${style.id}: silhouette threw: ${(e as Error).message}`); bad++; }
  }
}
console.log(`\nproblems ${bad}`);
process.exit(bad ? 1 : 0);
