/** 🖨️ Renders the product's own 2D of the candidate document of this folder to PNG under `🗑️generated/2d`: `bun render-courtyard-pool-house.ts <scale> views [view,…] [pose]` draws the three standard views per depiction view (light-line, light-solid, thermal, forces, moments); `bun render-courtyard-pool-house.ts <scale> set [id,…|all] [view]` one PNG per drawing of the architectural set; `grid` instead of `set` four drawings per PNG, `check` only reports the drawings the print profile refuses; the environment variable `DRAWING_LANGUAGE` (`en` or `de`) picks the language of the drawings.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts */
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "../../../../../../../../../node_modules/sharp";

import { defaultDepictionOptions, depict, depictDrawing } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { solveThermalAt } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌡️thermal/🟦️.ts";
import { writeSvg } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";

const [scaleText, what, list, extra] = process.argv.slice(2);
const language = process.env.DRAWING_LANGUAGE ?? "en";
const scale = Number(scaleText);
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const out = join(import.meta.dir, "🗑️generated", "2d");
mkdirSync(out, { recursive: true });
const selector = { kind: "scale", scale: { denominator: scale } };
const raster = (svg: string, width: number, height: number): Promise<Buffer> => sharp(Buffer.from(svg), { density: 300, limitInputPixels: false }).resize(width, height, { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).png().toBuffer();

if (what === "views") {
  const query = { kind: "pose", pose: extra ?? asset.presentation.defaultPose };
  for (const view of (list ?? "light-line,light-solid").split(",")) {
    const parts: { input: Buffer; left: number; top: number }[] = [];
    for (const [c, viewpoint] of ["elevation", "front", "plan"].entries()) {
      const state = evaluate(asset as never, query as never, selector as never);
      const options = defaultDepictionOptions("realistic" as never, view as never, "en", scale, viewpoint as never) as Record<string, any>;
      const analysis = view === "thermal" ? { thermal: solveThermalAt(state.asset, state.query, options.environmentTimeline ?? options.environment) } : view === "forces" || view === "moments" ? { structure: solveStructure(state) } : {};
      const svg = writeSvg(depict(state, { ...options, representation: selector, annotations: { ...options.annotations, legend: view !== "light-line" && view !== "light-solid" } } as never, analysis as never));
      parts.push({ input: await raster(svg, 1000, 900), left: c * 1000, top: 0 });
    }
    const path = join(out, `s${scale}.${view}${extra === undefined ? "" : `.${extra}`}.${language}.png`);
    await sharp({ create: { width: 3000, height: 900, channels: 3, background: "#ffffff" } }).composite(parts).png().toFile(path);
    console.log(path);
  }
} else {
  const drawings: { id: string }[] = asset.representations[String(scale)].drawings;
  const ids = list === undefined || list === "all" ? drawings.map((d) => d.id) : list.split(",");
  const panels: Buffer[] = [];
  for (const id of ids) {
    const { viewpoint: _viewpoint, scale: _scale, representation: _representation, ...options } = defaultDepictionOptions("realistic" as never, (extra ?? "light-line") as never, language as never, scale) as Record<string, any>;
    let svg: string;
    try {
      svg = writeSvg(depictDrawing(asset as never, scale, id as never, { ...options, annotations: { ...options.annotations, legend: false } } as never));
    } catch (error) {
      console.log(`UNSUITABLE ${id}: ${JSON.stringify((error as { resolution?: { suitability?: { violations?: unknown[] } } }).resolution?.suitability?.violations ?? String(error)).slice(0, 1500)}`);
      continue;
    }
    if (what === "check") continue;
    if (what === "grid") panels.push(await raster(svg, 1500, 1050));
    else {
      const path = join(out, `s${scale}.${id}${extra === undefined ? "" : `.${extra}`}.${language}.png`);
      await sharp(await raster(svg, 2300, 1560)).toFile(path);
      console.log(path);
    }
  }
  for (let n = 0; n < panels.length; n += 4) {
    const path = join(out, `s${scale}.set-${n / 4 + 1}${extra === undefined ? "" : `.${extra}`}.${language}.png`);
    await sharp({ create: { width: 3000, height: 2100, channels: 3, background: "#ffffff" } }).composite(panels.slice(n, n + 4).map((input, k) => ({ input, left: (k % 2) * 1500, top: Math.floor(k / 2) * 1050 }))).png().toFile(path);
    console.log(path, ids.slice(n, n + 4).join(" | "));
  }
}
