/** 📦️ Dump of batch b08: for every named asset the rest frames and the posed world meshes of the body solids at one scale, of the realistic asset and of its five renditions, as JSON for the Python measuring bench (🧰️b08_kit.py). A measurement only: nothing of it is written into the catalog.
 * Run: `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- <this file> --assets a,b,c [--scale 500] --out <dir>`
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { assetPathsFromFiles, DEFAULT_CATALOG_ROOT, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { worldSolids } = await load("🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const scale = Number(flags.get("scale") ?? 500);
const key = `${scale}`;
const out = resolve(flags.get("out")!);
mkdirSync(out, { recursive: true });
const root = DEFAULT_CATALOG_ROOT;
const entries = await assetPathsFromFiles(root);
const styles = await loadStyles(root);
const r5 = (n: number): number => Math.round(n * 1e5) / 1e5;
for (const slug of flags.get("assets")!.split(",")) {
  const entry = entries.find((e: any) => e.folder === slug);
  const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
  const meshes = (a: any): any[] => {
    const authored = a.representations[key]?.status === "authored";
    const state = evaluate(a, { kind: "pose", pose: a.presentation.defaultPose }, authored ? { kind: "scale", scale: { denominator: scale } } : undefined);
    return worldSolids(a, state.bones, scale).map((s: any) => { const src = a.volumes[key].body.find((b: any) => b.id === s.id); return { id: s.id, bone: s.bone, kind: src?.kind, swatch: src?.swatch, role: src?.role, material: src?.material, tone: src?.tone, texture: s.texture === true, positions: Array.from(s.positions as Float64Array, r5), indices: Array.from(s.indices as Uint32Array) }; });
  };
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, undefined);
  const doc: any = { asset: slug, scale, pose: asset.presentation.defaultPose, frames: Object.fromEntries(Object.entries(state.bones as Record<string, any>).map(([id, b]) => [id, b.frame])), bodies: { realistic: meshes(asset) }, styles: {} };
  for (const id of ["goofy", "aquarell", "manga", "futuristic", "retro"]) {
    const style = styles.find((l: any) => l.style.id === id).style;
    const rendition = (await readRendition(entry.categoryFolder, entry.folder, id, root)).rendition;
    const clone = structuredClone(asset);
    clone.volumes[key] = { ...clone.volumes[key], body: rendition.volumes[key].body, thermal: [], structure: [] };
    clone.representations[key] = { status: "unavailable" };
    doc.bodies[id] = meshes(clone);
    doc.styles[id] = { tolerance: style.envelope.tolerance, pens: style.pens[key], outlineMm: rendition.volumes[key].outlineMm ?? null, swatches: Object.fromEntries(Object.entries(style.swatches as Record<string, any>).map(([k, v]) => [k, v.light])), paint: style.paint };
  }
  writeFileSync(join(out, `${slug}.json`), JSON.stringify(doc));
  console.log(`${slug}: ${Object.entries(doc.bodies).map(([k, v]: any) => `${k} ${v.length}`).join(", ")}`);
}
