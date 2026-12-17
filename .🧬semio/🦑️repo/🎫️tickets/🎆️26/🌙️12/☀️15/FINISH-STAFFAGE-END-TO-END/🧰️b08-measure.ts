/** 📏️ Measuring bench of batch b08: prints the rest frames, the world box of every body solid at one scale and, where a drawing exists, the agreement of drawing and body (IoU, Hausdorff, boxes), print suitability and the rendition validators. Writes nothing.
 * Run: `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- <this file> --asset <slug> [--style <style>|all] [--scale 500] [--solids 1]`
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { assetPathsFromFiles, DEFAULT_CATALOG_ROOT, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { worldSolids, extentOf, measureAsset } = await load("🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts");
const { measureSuitability, DEFAULT_PRINT_PROFILE } = await load("🔨️modules/🖨️representation/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slug = flags.get("asset")!;
const scale = Number(flags.get("scale") ?? 500);
const wantSolids = flags.get("solids") !== "0";
const root = DEFAULT_CATALOG_ROOT;
const entry = (await assetPathsFromFiles(root)).find((e: any) => e.folder === slug);
const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
const f = (n: number): string => n.toFixed(3);
const key = `${scale}`;

function boxes(a: any, label: string): void {
  const authored = a.representations[key]?.status === "authored";
  const state = evaluate(a, { kind: "pose", pose: a.presentation.defaultPose }, authored ? { kind: "scale", scale: { denominator: scale } } : undefined);
  const solids = worldSolids(a, state.bones, scale);
  const all = extentOf(solids);
  console.log(`[${label}] body 1:${scale} x ${f(all.min[0])}..${f(all.max[0])} y ${f(all.min[1])}..${f(all.max[1])} z ${f(all.min[2])}..${f(all.max[2])} (${solids.length} solids)`);
  if (wantSolids) for (const s of solids) { const e = extentOf([s]); const src = a.volumes[key].body.find((b: any) => b.id === s.id); console.log(`  ${s.id} [${s.bone}] ${src?.kind ?? ""} ${src?.swatch ?? ""} x ${f(e.min[0])}..${f(e.max[0])} y ${f(e.min[1])}..${f(e.max[1])} z ${f(e.min[2])}..${f(e.max[2])}`); }
  if (!authored) return;
  const m = measureAsset(a, scale);
  for (const v of ["elevation", "front", "plan"] as const) {
    const w = m.views[v];
    const rings = state.shapes[v].filter((e: any) => e.shape.role !== "ground").flatMap((e: any) => e.rings).flat();
    const xs = rings.map((p: any) => p.x), ys = rings.map((p: any) => p.y);
    console.log(`  ${v}: IoU ${w.iou.toFixed(3)}${w.iou < 0.92 ? " LOW" : ""} hausdorff ${(w.hausdorffM * 1000).toFixed(0)} mm | 2D box x ${f(Math.min(...xs))}..${f(Math.max(...xs))} y ${f(Math.min(...ys))}..${f(Math.max(...ys))} | shapes ${state.shapes[v].length}`);
  }
}

if (!flags.has("style")) {
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, undefined);
  for (const [id, b] of Object.entries(state.bones as Record<string, any>)) console.log(`bone ${id}: ${JSON.stringify(b.frame, (_k, v) => (typeof v === "number" ? Number(v.toFixed(4)) : v))}`);
  console.log(`dimensions ${JSON.stringify(asset.dimensions)} pose ${asset.presentation.defaultPose} ${JSON.stringify(asset.poses.find((p: any) => p.id === asset.presentation.defaultPose)?.bones)}`);
  boxes(asset, "realistic");
  const rep = asset.representations[key];
  if (rep?.status === "authored") {
    const s = measureSuitability(asset, rep, scale, DEFAULT_PRINT_PROFILE);
    console.log(`  suitability: ${s.suitable ? "suitable" : "UNSUITABLE"} stroke ${s.minStrokeMm} gap ${s.minGapMm} feature ${s.minFeatureMm}`);
    for (const v of s.violations) console.log(`   ✗ ${v.check} ${v.shapes.join("+")} ${v.measuredMm.toFixed(3)} < ${v.requiredMm}`);
  }
} else {
  const styles = await loadStyles(root);
  const ids = flags.get("style") === "all" ? ["goofy", "aquarell", "manga", "futuristic", "retro"] : flags.get("style")!.split(",");
  for (const id of ids) {
    const style = styles.find((l: any) => l.style.id === id).style;
    const document = await readRendition(entry.categoryFolder, entry.folder, id, root);
    const rendition = document.rendition;
    const clone = structuredClone(asset);
    const body = rendition.volumes?.[key]?.body;
    if (body === undefined) { console.log(`[${id}] no volumes[${key}]`); continue; }
    clone.volumes[key] = { ...clone.volumes[key], body, thermal: [], structure: [] };
    const drawn = rendition.representations?.[key];
    if (drawn !== undefined) clone.representations[key] = { status: "authored", denominator: scale, validRange: drawn.validRange, pens: style.pens[key], hatches: style.hatches ?? [], geometry: drawn.geometry, decisions: {} };
    else clone.representations[key] = { status: "unavailable" };
    console.log(`[${id}] tolerance ${style.envelope.tolerance} pens ${JSON.stringify(style.pens[key])} outlineMm ${rendition.volumes[key].outlineMm ?? "-"}`);
    try { boxes(clone, id); } catch (error) { console.log(`  measure failed: ${(error as Error).message}`); }
    const issues = (validateRendition(asset, style, rendition) as any[]).filter((i) => i.path.startsWith(`volumes.${key}`) || i.path.startsWith(`representations.${key}`) || i.path === "volumes" || i.path === "representations");
    console.log(issues.length === 0 ? `  validators 1:${scale}: ok` : issues.map((i) => `  ✗ ${i.code} ${i.path}: ${i.message.en}`).join("\n"));
  }
}
