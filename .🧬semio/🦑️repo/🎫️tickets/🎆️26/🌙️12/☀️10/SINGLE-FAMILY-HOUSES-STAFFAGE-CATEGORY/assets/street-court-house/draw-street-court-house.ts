/** 🖨️ Renders the product's own 2D drawings of the candidate document of this folder to PNG: `bun draw-street-court-house.ts <scale> views [view,…] [pose]` draws the three standard views per view (light-line, light-solid, thermal, forces, moments), `L=de bun draw-street-court-house.ts <scale> set [id,…|all] [view]` (language `L`, `en` or `de`) draws the drawings of the architectural set, one PNG each, `grid` instead of `set` four drawings per PNG; `SIZE=w,h` sets the pixels of one PNG, `ZOOM=x,y,w,h` (fractions of the sheet) enlarges a window of it, `TAG` is appended to the file name.
 * Output: `🗑️generated/street-court-house.s<scale>.<name>.png`.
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
const language = (process.env.L ?? "en") as "en" | "de";
const document = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8"));
const asset = document.asset ?? document;
const out = join(import.meta.dir, "🗑️generated");
mkdirSync(out, { recursive: true });
const selector = { kind: "scale", scale: { denominator: scale } };
const [W, H] = (process.env.SIZE ?? "2200,1500").split(",").map(Number) as [number, number];
const zoom = process.env.ZOOM?.split(",").map(Number) as [number, number, number, number] | undefined;
const window = async (svg: string): Promise<Buffer> => (zoom === undefined ? raster(svg, W, H) : sharp(await raster(svg, Math.round(W / zoom[2]), Math.round(H / zoom[3]))).extract({ left: Math.round((zoom[0] * W) / zoom[2]), top: Math.round((zoom[1] * H) / zoom[3]), width: W, height: H }).png().toBuffer());
const raster = (svg: string, width: number, height: number): Promise<Buffer> => sharp(Buffer.from(svg), { density: 300, limitInputPixels: false }).resize(width, height, { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).png().toBuffer();

if (what === "views") {
  const views = (list ?? "light-line,light-solid").split(",");
  const query = { kind: "pose", pose: extra ?? asset.presentation.defaultPose };
  for (const view of views) {
    const parts: { input: Buffer; left: number; top: number }[] = [];
    for (const [c, viewpoint] of ["elevation", "front", "plan"].entries()) {
      const state = evaluate(asset as never, query as never, selector as never);
      const options = defaultDepictionOptions("realistic", view as never, "en", scale, viewpoint as never) as Record<string, any>;
      const analysis = view === "thermal" ? { thermal: solveThermalAt(state.asset, state.query, options.environmentTimeline ?? options.environment) } : view === "forces" || view === "moments" ? { structure: solveStructure(state) } : {};
      const svg = writeSvg(depict(state, { ...options, representation: selector, annotations: { ...options.annotations, legend: view !== "light-line" && view !== "light-solid" } } as never, analysis as never));
      parts.push({ input: await raster(svg, 1000, 900), left: c * 1000, top: 0 });
    }
    const path = join(out, `street-court-house.s${scale}.${view}${extra === undefined ? "" : `.${extra}`}.png`);
    await sharp({ create: { width: 3000, height: 900, channels: 3, background: "#ffffff" } }).composite(parts).png().toFile(path);
    console.log(path);
  }
} else {
  const drawings: { id: string }[] = asset.representations[String(scale)].drawings;
  const panels: Buffer[] = [];
  const ids = list === undefined || list === "all" ? drawings.map((d) => d.id) : list.split(",");
  for (const id of ids) {
    const { viewpoint: _viewpoint, scale: _scale, representation: _representation, ...options } = defaultDepictionOptions("realistic", (extra ?? "light-line") as never, language, scale) as Record<string, any>;
    let svg = "";
    try {
      svg = writeSvg(depictDrawing(asset as never, scale, id as never, { ...options, annotations: { ...options.annotations, legend: false } } as never));
    } catch (error) {
      const violations = ((error as { resolution?: { suitability?: { violations?: { check: string; shapes: string[]; measuredMm: number; requiredMm: number }[] } } }).resolution?.suitability?.violations ?? []);
      console.log(id, "REFUSED", (error as Error).message, violations.slice(0, 12).map((v) => `${v.check} ${v.shapes.join("+")} ${v.measuredMm.toFixed(3)}<${v.requiredMm}`).join("; "), `(${violations.length})`);
      continue;
    }
    if (process.env.SVG) writeFileSync(join(out, `street-court-house.s${scale}.${id}.svg`), svg);
    const path = join(out, `street-court-house.s${scale}.${id}.${language}${extra === undefined ? "" : `.${extra}`}${process.env.TAG ?? ""}.png`);
    if (what === "grid") panels.push(await raster(svg, 1500, 1050));
    else {
      writeFileSync(path, await window(svg));
      console.log(path);
    }
  }
  for (let n = 0; n < panels.length; n += 4) {
    const path = join(out, `street-court-house.s${scale}.set-${n / 4 + 1}.${language}${extra === undefined ? "" : `.${extra}`}.png`);
    await sharp({ create: { width: 3000, height: 2100, channels: 3, background: "#ffffff" } }).composite(panels.slice(n, n + 4).map((input, k) => ({ input, left: (k % 2) * 1500, top: Math.floor(k / 2) * 1050 }))).png().toFile(path);
    console.log(path, ids.slice(n, n + 4).join(" | "));
  }
}
