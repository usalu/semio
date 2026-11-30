/** 🎞️ Retro proof sheets through the real pipeline (`evaluate` with the styling, `depict`, `writeSvg`): every listed pose of the six approval assets at 1:50 in light-solid, light-line and dark-solid, elevation, front and plan, into `🗑️generated/retro-real/<asset>--<pose>--<view>--<viewpoint>.svg`.
 *
 * Run: <bun> 🧰️retro-render.ts
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const POSES: Record<string, readonly string[]> = {
  "standing-adult": ["relaxed", "pointing", "arms-crossed", "hands-warming"],
  "apple-tree": ["summer-fruit-set", "gale-windfall"],
  "domestic-cat": ["standing-alert", "sitting-tail-wrapped", "walk-phase-2", "play-bow", "stretch-deep"],
  "cafe-chair": ["upright-empty", "tilted-on-two-legs"],
  "city-car": ["parked", "hatch-open", "bonnet-open"],
  "street-lamp": ["dusk-off", "lit-in-wind"],
};
const out = join(HERE, "🗑️generated", "retro-real");
mkdirSync(out, { recursive: true });
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((entry: any) => entry.style).find((entry: any) => entry.id === "retro");
const catalog = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(Object.keys(POSES)));
for (const loaded of catalog.loaded) {
  const poses = POSES[loaded.asset.id];
  if (poses === undefined) continue;
  const styling = { style, rendition: (await readRendition(loaded.categoryFolder, loaded.folder, "retro", DEFAULT_CATALOG_ROOT)).rendition };
  for (const pose of poses)
    for (const view of ["light-solid", "light-line", "dark-solid"])
      for (const viewpoint of ["elevation", "front", "plan"]) {
        const state = evaluate(loaded.asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: 50 } }, styling);
        writeFileSync(join(out, `${loaded.asset.id}--${pose}--${view}--${viewpoint}.svg`), writeSvg(depict(state, { ...textlessDepictionOptions("retro", view, 50, viewpoint), marginMm: 3 })));
      }
  console.log("rendered", loaded.asset.id);
}
