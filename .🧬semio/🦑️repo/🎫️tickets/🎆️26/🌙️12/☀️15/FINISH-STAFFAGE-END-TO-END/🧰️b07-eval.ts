/** 🩺️ Batch b07 quick evaluation (after 🧰️b06-eval.ts, plus the 2D/3D agreement of every styled drawing with its styled body as in 🧰️b08-measure.ts) of one or more assets at one scale: `validateAsset`, print suitability, the 2D/3D agreement rules of the realistic body and `validateRendition` of every style.
 * Run: `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- <this file> --asset a,b [--scale 500] [--styles goofy,retro] [--no-volumes 1]`. Nothing is written.
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { assetPathsFromFiles, DEFAULT_CATALOG_ROOT, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { validateAsset } = await load("🔨️modules/🗂️catalog/🟦️.ts");
const { DEFAULT_PRINT_PROFILE, measureSuitability } = await load("🔨️modules/🖨️representation/🟦️.ts");
const { measureVolumes, checkVolumes } = await load("🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts");
const { measureAsset } = await load("🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slugs = (flags.get("asset") ?? "").split(",").filter(Boolean);
const scale = Number(flags.get("scale") ?? 500);
const styleIds = (flags.get("styles") ?? "goofy,aquarell,manga,futuristic,retro").split(",").filter(Boolean);
const root = DEFAULT_CATALOG_ROOT;
const styles = await loadStyles(root);
const entries = await assetPathsFromFiles(root);
const RULES = ["volumes-availability", "volumes-silhouette", "volumes-views-disagree", "volumes-drawing-cut", "volumes-bounds"];
for (const slug of slugs) {
  const entry = entries.find((e: any) => e.folder === slug);
  if (entry === undefined) { console.log(`✗ ${slug}: unknown`); continue; }
  console.log(`=== ${slug} 1:${scale}`);
  const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
  try {
    const issues = validateAsset(asset);
    console.log(`validateAsset: ${issues.length} issue(s)`);
    for (const issue of issues.slice(0, 25)) console.log(`  ✗ ${issue.code} ${issue.path}: ${issue.message.en}`);
  } catch (error) { console.log(`  ✗ validateAsset threw ${(error as Error).message}`); }
  const rep = asset.representations[`${scale}`];
  if (rep?.status === "authored") {
    try {
      const s = measureSuitability(asset, rep, scale, DEFAULT_PRINT_PROFILE);
      console.log(`suitability: ${s.suitable ? "suitable" : "UNSUITABLE"} stroke ${s.minStrokeMm} gap ${s.minGapMm} feature ${s.minFeatureMm}`);
      for (const v of s.violations) console.log(`  ✗ ${v.check} ${v.shapes.join(",")} measured ${v.measuredMm.toFixed(4)} required ${v.requiredMm}${v.at ? ` at ${v.at.xMm.toFixed(2)},${v.at.yMm.toFixed(2)}` : ""}`);
    } catch (error) { console.log(`  ✗ suitability threw ${(error as Error).message}`); }
    console.log(`shapes: ${["elevation", "front", "plan"].map((v) => `${v} ${rep.geometry[v].length}`).join(", ")}`);
    if (!flags.has("no-volumes")) {
      try {
        const poses = flags.has("poses") ? asset.poses.filter((p: any) => !p.key).map((p: any) => p.id) : [asset.presentation.defaultPose];
        for (const pose of poses) {
          const ms = measureVolumes(asset, { scale, rules: RULES, pose });
          console.log(`  pose ${pose}: ` + ms.filter((m: any) => m.scale === scale && (!m.ok || /iou|IoU|hausdorff/iu.test(m.name)) && !m.name.startsWith("info:")).map((m: any) => `${m.ok ? "" : "✗"}${m.name}=${m.value.toFixed(4)}(${m.bound} ${Number(m.limit).toFixed(4)})`).join(" "));
          for (const f of checkVolumes(asset, { scale, rules: RULES, pose })) console.log(`  ✗ ${f.rule} ${f.code} ${f.path}: ${f.message.en.slice(0, 400)}`);
        }
      } catch (error) { console.log(`  ✗ volumes threw ${(error as Error).stack}`); }
    }
  } else console.log(`representation ${scale}: ${rep?.status}`);
  for (const id of styleIds) {
    const style = styles.find((l: any) => l.style.id === id)?.style;
    const document = await readRendition(entry.categoryFolder, entry.folder, id, root);
    if (style === undefined || document === null) { console.log(`  ✗ ${id}: no registry or document`); continue; }
    const r = document.rendition.representations[`${scale}`];
    try {
      const issues = validateRendition(asset, style, document.rendition).filter((i: any) => flags.has("all-scales") || /^(?:representations|volumes)\.(\d+)/u.exec(i.path)?.[1] === `${scale}` || !/^(?:representations|volumes)\./u.test(i.path));
      console.log(`style ${id}: ${r === undefined ? "no drawing" : ["elevation", "front", "plan"].map((v) => r.geometry[v].length).join("/")} shapes, ${issues.length} issue(s)`);
      for (const issue of issues.slice(0, 12)) console.log(`  ✗ ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 500)}`);
      const body = document.rendition.volumes?.[`${scale}`]?.body;
      if (r !== undefined && body !== undefined && !flags.has("no-volumes")) {
        const clone = structuredClone(asset);
        clone.volumes[`${scale}`] = { ...clone.volumes[`${scale}`], body, thermal: [], structure: [] };
        clone.representations[`${scale}`] = { status: "authored", denominator: scale, validRange: r.validRange, pens: style.pens[`${scale}`], hatches: style.hatches ?? [], geometry: r.geometry, decisions: {} };
        const poses = flags.has("poses") ? asset.poses.filter((p: any) => !p.key).map((p: any) => p.id) : [asset.presentation.defaultPose];
        for (const pose of poses) {
          try {
            const m = measureAsset(clone, scale, pose);
            console.log(`    ${pose}: ` + ["elevation", "front", "plan"].map((v) => `${v} IoU ${m.views[v].iou.toFixed(3)}${m.views[v].iou < 0.92 ? " LOW" : ""} H ${(m.views[v].hausdorffM * 1000).toFixed(0)}mm`).join(" | "));
          } catch (error) { console.log(`    ✗ ${pose} 2D/3D measure threw ${(error as Error).message.slice(0, 300)}`); }
        }
      }
    } catch (error) { console.log(`  ✗ ${id} threw ${(error as Error).message}`); }
  }
}
