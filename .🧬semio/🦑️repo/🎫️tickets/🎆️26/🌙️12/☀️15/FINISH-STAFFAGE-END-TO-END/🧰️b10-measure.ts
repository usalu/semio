/** 📏️ Measuring bench of batch b10: for one or more assets and scales the agreement of drawing and body (IoU, Hausdorff, boxes) of the realistic asset and of every style, print suitability, `validateAsset` and the rendition validators. Writes nothing.
 * Run: `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- <this file> --asset a,b --scale 500[,200] [--style all|goofy,…|none] [--solids 1]`
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { assetPathsFromFiles, DEFAULT_CATALOG_ROOT, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { validateAsset } = await load("🔨️modules/🗂️catalog/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { worldSolids, extentOf, measureAsset, drawnFor, strokesOf, strokeDrawings } = await load("🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts");
const { measureSuitability, DEFAULT_PRINT_PROFILE } = await load("🔨️modules/🖨️representation/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const wantSolids = flags.get("solids") === "1";
const root = DEFAULT_CATALOG_ROOT;
const paths = await assetPathsFromFiles(root);
const styles = await loadStyles(root);
const f = (n: number): string => n.toFixed(3);

function boxes(a: any, label: string, scale: number, pose: string): void {
  const key = `${scale}`;
  const authored = a.representations[key]?.status === "authored";
  const state = evaluate(a, { kind: "pose", pose }, authored ? { kind: "scale", scale: { denominator: scale } } : undefined);
  const solids = worldSolids(a, state.bones, scale);
  const all = extentOf(solids);
  console.log(`[${label}] body 1:${scale} pose ${pose} x ${f(all.min[0])}..${f(all.max[0])} y ${f(all.min[1])}..${f(all.max[1])} z ${f(all.min[2])}..${f(all.max[2])} (${solids.length} solids)`);
  if (wantSolids) for (const s of solids) { const e = extentOf([s]); console.log(`  ${s.id} [${s.bone}] x ${f(e.min[0])}..${f(e.max[0])} y ${f(e.min[1])}..${f(e.max[1])} z ${f(e.min[2])}..${f(e.max[2])}`); }
  if (!authored) return;
  if (wantSolids) for (const v of ["elevation", "front", "plan"] as const) {
    const drawn = drawnFor(a, state, v, scale);
    for (const d of drawn) console.log(`    ${v} drawn [${d.bone}] ${d.material} closed ${d.closed} filled ${d.filled} pen ${(d.penM * 1000).toFixed(0)} mm rings ${d.rings.length}`);
    for (const s of solids.filter((w: any) => w.slender === true)) {
      const quads = strokesOf(v, s, strokeDrawings(v, solids, drawn));
      const widths = quads.slice(0, 400).map((q: any) => Math.min(Math.hypot(q[1].x - q[0].x, q[1].y - q[0].y), Math.hypot(q[2].x - q[1].x, q[2].y - q[1].y)));
      if (quads.length === 1) console.log(`      ${quads[0].map((p: any) => `${f(p.x)},${f(p.y)}`).join(" ")}`);
      console.log(`    ${v} slender ${s.id} [${s.bone}] ${s.material}: ${quads.length} rings, short side ${(Math.min(...widths) * 1000).toFixed(0)}..${(Math.max(...widths) * 1000).toFixed(0)} mm`);
    }
  }
  const m = measureAsset(a, scale);
  for (const v of ["elevation", "front", "plan"] as const) {
    const w = m.views[v];
    const rings = state.shapes[v].filter((e: any) => e.shape.role !== "ground").flatMap((e: any) => e.rings).flat();
    const xs = rings.map((p: any) => p.x), ys = rings.map((p: any) => p.y);
    if (wantSolids) for (const e of state.shapes[v]) { const q = (e.rings as any[]).flat(); console.log(`    ${v} ${e.shape.id} [${e.shape.bone}] x ${f(Math.min(...q.map((p: any) => p.x)))}..${f(Math.max(...q.map((p: any) => p.x)))} y ${f(Math.min(...q.map((p: any) => p.y)))}..${f(Math.max(...q.map((p: any) => p.y)))}`); }
    console.log(`  ${v}: IoU ${w.iou.toFixed(3)}${w.iou < 0.95 ? " LOW" : ""} hausdorff ${(w.hausdorffM * 1000).toFixed(0)} mm | 2D box x ${f(Math.min(...xs))}..${f(Math.max(...xs))} y ${f(Math.min(...ys))}..${f(Math.max(...ys))} | shapes ${state.shapes[v].length}`);
  }
}

for (const slug of (flags.get("asset") ?? "").split(",").filter(Boolean)) {
  const entry = paths.find((e: any) => e.folder === slug);
  const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
  console.log(`\n######## ${slug}`);
  const issues = validateAsset(asset) as any[];
  console.log(issues.length === 0 ? "validateAsset: ok" : issues.map((i) => `  ✗ ${i.severity ?? ""} ${i.code} ${i.path}: ${i.message.en}`).join("\n"));
  for (const scale of (flags.get("scale") ?? "500").split(",").map(Number)) {
    const key = `${scale}`;
    const pose = flags.get("pose") ?? asset.presentation.defaultPose;
    try { boxes(asset, "realistic", scale, pose); } catch (error) { console.log(`  measure failed: ${(error as Error).message}`); }
    const rep = asset.representations[key];
    if (rep?.status === "authored") {
      const s = measureSuitability(asset, rep, scale, DEFAULT_PRINT_PROFILE);
      console.log(`  suitability: ${s.suitable ? "suitable" : "UNSUITABLE"} stroke ${s.minStrokeMm} gap ${s.minGapMm} feature ${s.minFeatureMm}`);
      for (const v of s.violations) console.log(`   ✗ ${v.check} ${v.shapes.join("+")} ${v.measuredMm.toFixed(3)} < ${v.requiredMm}`);
    }
    const want = flags.get("style") ?? "all";
    if (want === "none") continue;
    for (const id of want === "all" ? ["goofy", "aquarell", "manga", "futuristic", "retro"] : want.split(",")) {
      const style = styles.find((l: any) => l.style.id === id).style;
      const rendition = (await readRendition(entry.categoryFolder, entry.folder, id, root)).rendition;
      const body = rendition.volumes?.[key]?.body;
      if (body === undefined) { console.log(`[${id}] no volumes[${key}]`); continue; }
      const clone = structuredClone(asset);
      clone.volumes[key] = { ...clone.volumes[key], body, thermal: [], structure: [] };
      const drawn = rendition.representations?.[key];
      if (drawn !== undefined) clone.representations[key] = { status: "authored", denominator: scale, validRange: drawn.validRange, pens: style.pens[key], hatches: style.hatches ?? [], geometry: drawn.geometry, decisions: {} };
      else clone.representations[key] = { status: "unavailable" };
      console.log(`[${id}] tolerance ${style.envelope.tolerance} pens ${JSON.stringify(style.pens[key])} outlineMm ${rendition.volumes[key].outlineMm ?? "-"} swatches ${Object.keys(style.swatches).join(",")}`);
      try { boxes(clone, id, scale, pose); } catch (error) { console.log(`  measure failed: ${(error as Error).message}`); }
      const found = (validateRendition(asset, style, rendition) as any[]).filter((i) => i.path.startsWith(`volumes.${key}`) || i.path.startsWith(`representations.${key}`) || i.path === "volumes" || i.path === "representations");
      console.log(found.length === 0 ? `  validators 1:${scale}: ok` : found.map((i) => `  ✗ ${i.code} ${i.path}: ${i.message.en}`).join("\n"));
    }
  }
}
