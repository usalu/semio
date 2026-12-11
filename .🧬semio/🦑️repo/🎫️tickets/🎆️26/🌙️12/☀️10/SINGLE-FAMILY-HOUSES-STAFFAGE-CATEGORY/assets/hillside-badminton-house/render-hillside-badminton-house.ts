/** 🖼️ Renders the product's own 2D of the candidate document next to this file to contact sheets under `🗑️generated/2d`.
 * `HBH_LANG=de renders German into `2d-de`; `HBH_CROP=left,top,width,height (fractions) crops a panel; bun render-hillside-badminton-house.ts <scale> std [pose] [views]` — the three standard views, one row per view (default `light-line,light-solid`);
 * `bun render-hillside-badminton-house.ts <scale> <drawing ids|all> [view] [columns]` — the drawings of the set, `columns` per row (default 2, 1 = one file per drawing).
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts */
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import { defaultDepictionOptions, depict, depictDrawing } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { writeSvg } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";

const [scaleText, what, a3, a4] = process.argv.slice(2);
const scale = Number(scaleText);
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const out = join(import.meta.dir, "🗑️generated", process.env.HBH_LANG === "de" ? "2d-de" : "2d");
mkdirSync(out, { recursive: true });
const panel = async (make: () => string, label: string, w: number, h: number): Promise<Buffer> => {
  let svg: string;
  try {
    svg = make();
  } catch (error) {
    console.log(`FAILED ${label}: ${(error as Error).message}`);
    svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><text x="12" y="60" font-size="22" fill="#b00">${label} FAILED</text></svg>`;
  }
  const crop = process.env.HBH_CROP?.split(",").map(Number);
  if (crop !== undefined) {
    const box = /viewBox="([^"]+)"/.exec(svg)![1]!.split(/[ ,]+/).map(Number);
    const view = [box[0]! + crop[0]! * box[2]!, box[1]! + crop[1]! * box[3]!, crop[2]! * box[2]!, crop[3]! * box[3]!];
    const head = /<svg[^>]*>/.exec(svg)![0];
    svg = svg.replace(head, head.replace(/viewBox="[^"]+"/, `viewBox="${view.join(" ")}"`).replace(/ width="[^"]+"/, ` width="${w}"`).replace(/ height="[^"]+"/, ` height="${Math.round((w * view[3]!) / view[2]!)}"`));
    return sharp(Buffer.from(svg), { density: 72, limitInputPixels: false }).resize(w, h, { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).png().toBuffer();
  }
  return sharp(Buffer.from(svg), { density: 300, limitInputPixels: false }).resize(w, h, { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).png().toBuffer();
};
const sheet = async (panels: readonly Buffer[], columns: number, w: number, h: number, name: string): Promise<void> => {
  const rows = Math.ceil(panels.length / columns);
  const path = join(out, name);
  await sharp({ create: { width: columns * w, height: rows * h, channels: 3, background: "#ffffff" } }).composite(panels.map((input, i) => ({ input, left: (i % columns) * w, top: Math.floor(i / columns) * h }))).png().toFile(path);
  console.log(path);
};
const options = (view: string, viewpoint: string): Record<string, unknown> => {
  const o = defaultDepictionOptions("realistic" as never, view as never, (process.env.HBH_LANG ?? "en") as never, scale, viewpoint as never) as Record<string, unknown>;
  return { ...o, annotations: { ...(o.annotations as object), legend: false } };
};
if (what === "std") {
  const pose = a3 ?? asset.presentation.defaultPose;
  const views = (a4 ?? "light-line,light-solid").split(",");
  const selector = { kind: "scale", scale: { denominator: scale } };
  const state = evaluate(asset as never, { kind: "pose", pose } as never, selector as never);
  const panels: Buffer[] = [];
  for (const view of views) for (const viewpoint of ["elevation", "front", "plan"]) panels.push(await panel(() => writeSvg(depict(state, { ...options(view, viewpoint), representation: selector } as never, {})), `${viewpoint} ${view}`, 1000, 800));
  await sheet(panels, 3, 1000, 800, `s${scale}.std.${pose}.${views.join("+")}.png`);
} else {
  const ids = what === "all" ? (asset.representations[String(scale)].drawings as { id: string }[]).map((d) => d.id) : what!.split(",");
  const view = a3 ?? "light-line";
  const columns = Number(a4 ?? 2);
  const [w, h] = columns === 1 ? [1900, 1400] : [1500, 1100];
  const panels: Buffer[] = [];
  for (const id of ids) panels.push(await panel(() => writeSvg(depictDrawing(asset as never, scale, id, options(view, "elevation") as never)), id, w, h));
  if (columns === 1) for (const [i, id] of ids.entries()) await sheet([panels[i]!], 1, w, h, `s${scale}.${id}.${view}.png`);
  else for (let i = 0; i < ids.length; i += 4) await sheet(panels.slice(i, i + 4), 2, w, h, `s${scale}.${view}.${ids.slice(i, i + 4).join("+")}.png`);
}
