/** 🎞️ Tiles of chosen moments of one plant on one sheet, drawn one at a time like the central proof: `progress.ts <asset> <out.png> <tile>…`, a tile being `stage[@progress][:viewpoint][:scale][:style][:snow|drought|frost]`. Env `PW` is the tile width in pixels, `BOX=x0,y0,x1,y1` a window in metres from the origin of the drawing (x to the right, y up).
 *
 * @see ../render/proof.ts — the central proof this follows
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const load = (path: string): Promise<any> => import(join(S, path));
const [id, out, ...asked] = process.argv.slice(2) as [string, string, ...string[]];
const { plantOf, seasonPath } = await load("🔨️modules/🍂️season/🩺️check/🟦️.ts");
const { seasonedAsset, seasonedRendition } = await load("🔨️modules/🍂️season/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, defaultDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { svgMarkup } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
const json = (path: string): any => JSON.parse(readFileSync(path, "utf8"));
const asset = plantOf(id);
const season = json(seasonPath(id)).season;
await loadAxonometric();
const W = Number(process.env.PW ?? 620);
const zone = process.env.BOX?.split(",").map(Number);
const H = zone === undefined ? Math.round(Math.min(900, Math.max(380, (W * asset.dimensions.heightM) / asset.dimensions.widthM))) : Math.round((W * (zone[3]! - zone[1]!)) / (zone[2]! - zone[0]!));
const VIEWS = ["elevation", "front", "plan", "axonometric"];
const STYLES = ["aquarell", "manga", "goofy", "retro", "futuristic"];
const layers = [];
const columns = Math.min(5, asked.length);
for (const [i, text] of asked.entries()) {
  const [head, ...flags] = text.split(":");
  const [stage, at = "0.5"] = head!.split("@");
  const viewpoint = flags.find((f) => VIEWS.includes(f)) ?? "elevation";
  const style = flags.find((f) => STYLES.includes(f));
  const scale = Number(flags.find((f) => /^\d+$/u.test(f)) ?? 50);
  const state = { stage, progress: Number(at), snow: flags.includes("snow") ? 1 : 0, drought: flags.includes("drought") ? 1 : 0, frost: flags.includes("frost") ? 1 : 0 };
  let picture: Buffer;
  try {
    const made = seasonedAsset(asset, season, state);
    const styling = style === undefined ? undefined : { style: json(join(S, "🗂️catalog/🎭️styles", style, "🔣️.json")).style, rendition: seasonedRendition(json(join(S, "🗂️catalog/🌳️vegetation", id, "🎭️styles", style, "🔣️.json")).rendition, asset, season, state) };
    const selector = { kind: "scale", scale: { denominator: scale } } as const;
    const evaluated = evaluate(made, { kind: "pose", pose: made.presentation.defaultPose }, selector, styling);
    const scene = depict(evaluated, { ...defaultDepictionOptions(style ?? "realistic", "light-solid", "en", scale, viewpoint), representation: selector, profile: { id: "proof", title: { en: "Proof", de: "Probe" }, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0 }, annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: true } });
    const { xMm, yMm } = scene.metadata.origin;
    const half = ((asset.dimensions.widthM * 1000) / scale) * 0.62;
    const tall = ((asset.dimensions.heightM * 1000) / scale) * 1.12;
    const mm = 1000 / scale;
    const box = zone !== undefined ? [xMm + zone[0]! * mm, yMm - zone[3]! * mm, (zone[2]! - zone[0]!) * mm, (zone[3]! - zone[1]!) * mm] : viewpoint === "elevation" || viewpoint === "front" ? [xMm - half, yMm - tall, 2 * half, tall * 1.06] : [xMm - half * 1.3, yMm - half * 1.3, half * 2.6, half * 2.6];
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" width="${W}" height="${(W * box[3]!) / box[2]!}" viewBox="${box.join(" ")}">${svgMarkup(scene)}</svg>`;
    picture = await sharp(Buffer.from(svg), { limitInputPixels: false, unlimited: true } as object).resize({ width: W, height: H, fit: "contain", background: "#f7f3e3" }).png().toBuffer();
  } catch (error) {
    console.log(`REFUSED ${text}: ${(error as Error).message.slice(0, 300)}`);
    picture = await sharp({ create: { width: W, height: H, channels: 3, background: "#ffd9d9" } }).png().toBuffer();
  }
  (globalThis as any).Bun?.gc(true);
  const caption = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="30"><rect width="100%" height="100%" fill="#ffffff"/><text x="${W / 2}" y="21" font-size="18" font-family="Helvetica" text-anchor="middle" fill="#001117">${text.replace(/&/gu, "&amp;").replace(/</gu, "&lt;")}</text></svg>`);
  layers.push({ input: picture, left: (i % columns) * (W + 6), top: Math.floor(i / columns) * (H + 36) }, { input: caption, left: (i % columns) * (W + 6), top: Math.floor(i / columns) * (H + 36) + H });
}
await sharp({ create: { width: columns * (W + 6), height: Math.ceil(asked.length / columns) * (H + 36), channels: 3, background: "#ffffff" } }).composite(layers).png({ palette: true }).toFile(out);
console.log(out);
