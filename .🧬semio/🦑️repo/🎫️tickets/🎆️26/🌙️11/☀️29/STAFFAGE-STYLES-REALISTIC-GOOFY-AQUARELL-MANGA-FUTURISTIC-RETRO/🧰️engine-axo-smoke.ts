import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const L = (p: string): Promise<any> => import(join(S, p));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await L("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await L("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, defaultDepictionOptions, loadAxonometric } = await L("🔨️modules/🎨️depiction/🟦️.ts");
const { modelOf } = await L("🔨️modules/🧊️volume/🟦️.ts");
await loadAxonometric();
const styles = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((e: any) => e.style);
const cat = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(["cafe-chair"]));
const l = cat.loaded[0];
for (const id of ["manga", "futuristic", "retro", "goofy", "aquarell"]) {
  const style = styles.find((s: any) => s.id === id);
  const rendition = (await readRendition(l.categoryFolder, l.folder, id, DEFAULT_CATALOG_ROOT)).rendition;
  const styling = { style, rendition };
  const state = evaluate(l.asset, { kind: "pose", pose: l.asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: 50 } }, styling);
  for (const view of ["light-solid", "dark-line"]) { const s = depict(state, defaultDepictionOptions(id, view, "en", 50, "axonometric")); console.log(id, view, "ok", s.layers.reduce((n: number, x: any) => n + x.items.length, 0)); }
  const m = await modelOf(l.asset, { style: id, styling, scale: 50, view: "light-solid", poses: [], clips: [] });
  console.log(id, "model solids", m.solids.length);
}
