/** 🖨️ Renders the product's own 2D drawings of the candidate document of this folder to PNG: `bun draw-stacked-box-house.ts <scale> views [view,…] [pose]` draws the three standard views per view (light-line, light-solid, thermal, forces, moments), `bun draw-stacked-box-house.ts <scale> set [id,…|all] [view]` draws the drawings of the architectural set, one PNG each, `grid` instead of `set` four drawings per PNG. `DRAW_LANGUAGE=de` letters in German; `CROP=<zoom>,<fx>,<fy>` with `set` writes a 2200 x 1500 window of the drawing enlarged `zoom` times about the fraction (fx, fy) of the sheet.
 * Output: `🗑️generated/stacked-box-house.s<scale>.<name>.png`.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "../../../../../../../../../node_modules/sharp";

import { defaultDepictionOptions, depict, depictDrawing } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { solveThermalAt } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌡️thermal/🟦️.ts";
import { writeSvg } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";

const [scaleText, what, list, extra] = process.argv.slice(2);
const scale = Number(scaleText);
const document = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8"));
const asset = document.asset ?? document;
const out = join(import.meta.dir, "🗑️generated");
mkdirSync(out, { recursive: true });
const selector = { kind: "scale", scale: { denominator: scale } };
const raster = (svg: string, width: number, height: number): Promise<Buffer> => sharp(Buffer.from(svg), { density: 300, limitInputPixels: false }).resize(width, height, { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).png().toBuffer();

if (what === "views") {
  const views = (list ?? "light-line,light-solid").split(",");
  const query = { kind: "pose", pose: extra ?? asset.presentation.defaultPose };
  for (const view of views) {
    const parts: { input: Buffer; left: number; top: number }[] = [];
    for (const [c, viewpoint] of ["elevation", "front", "plan"].entries()) {
      const state = evaluate(asset as never, query as never, selector as never);
      const options = defaultDepictionOptions("realistic", view as never, (process.env.DRAW_LANGUAGE ?? "en") as never, scale, viewpoint as never) as Record<string, any>;
      const analysis = view === "thermal" ? { thermal: solveThermalAt(state.asset, state.query, options.environmentTimeline ?? options.environment) } : view === "forces" || view === "moments" ? { structure: solveStructure(state) } : {};
      const svg = writeSvg(depict(state, { ...options, representation: selector, annotations: { ...options.annotations, legend: view !== "light-line" && view !== "light-solid" } } as never, analysis as never));
      parts.push({ input: await raster(svg, 1000, 900), left: c * 1000, top: 0 });
    }
    const path = join(out, `stacked-box-house.s${scale}.${view}${extra === undefined ? "" : `.${extra}`}.png`);
    await sharp({ create: { width: 3000, height: 900, channels: 3, background: "#ffffff" } }).composite(parts).png().toFile(path);
    console.log(path);
  }
} else {
  const drawings: { id: string }[] = asset.representations[String(scale)].drawings;
  const panels: Buffer[] = [];
  const ids = list === undefined || list === "all" ? drawings.map((d) => d.id) : list.split(",");
  for (const id of ids) {
    const { viewpoint: _viewpoint, scale: _scale, representation: _representation, ...options } = defaultDepictionOptions("realistic", (extra ?? "light-line") as never, (process.env.DRAW_LANGUAGE ?? "en") as never, scale) as Record<string, any>;
    const svg = writeSvg(depictDrawing(asset as never, scale, id as never, { ...options, annotations: { ...options.annotations, legend: false } } as never));
    if (process.env.SVG) writeFileSync(join(out, `stacked-box-house.s${scale}.${id}.svg`), svg);
    const path = join(out, `stacked-box-house.s${scale}.${id}${extra === undefined ? "" : `.${extra}`}.png`);
    if (what === "grid") panels.push(await raster(svg, 1500, 1050));
    else if (process.env.CROP) {
      const [zoom, fx, fy] = process.env.CROP.split(",").map(Number);
      const full = await raster(svg, 2200 * zoom, 1500 * zoom);
      const left = Math.round(Math.min(Math.max(fx * 2200 * zoom - 1100, 0), 2200 * (zoom - 1)));
      const top = Math.round(Math.min(Math.max(fy * 1500 * zoom - 750, 0), 1500 * (zoom - 1)));
      const crop = path.replace(/\.png$/, `.${process.env.DRAW_LANGUAGE ?? "en"}.crop-${fx}-${fy}.png`);
      await sharp(full, { limitInputPixels: false }).extract({ left, top, width: 2200, height: 1500 }).png().toFile(crop);
      console.log(crop);
    } else {
      writeFileSync(path, await raster(svg, 2200, 1500));
      console.log(path);
    }
  }
  for (let n = 0; n < panels.length; n += 4) {
    const path = join(out, `stacked-box-house.s${scale}.set-${n / 4 + 1}${extra === undefined ? "" : `.${extra}`}.png`);
    await sharp({ create: { width: 3000, height: 2100, channels: 3, background: "#ffffff" } }).composite(panels.slice(n, n + 4).map((input, k) => ({ input, left: (k % 2) * 1500, top: Math.floor(k / 2) * 1050 }))).png().toFile(path);
    console.log(path, ids.slice(n, n + 4).join(" | "));
  }
}
