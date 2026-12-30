/** 👀️ Print look of one house in retro: elevation, front and plan of one scale as the product draws them (`depict`, solid view), stacked in one PNG, with the issues and the envelopes of the scale.
 *
 * Run: `<bun> retro-h-look.ts <slug> <scale> <out.png> [views] [pose:<id> | clip:<id>@<seconds>]` (views as a comma list, default all three)
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const [slug, scale, out, only, moment] = process.argv.slice(2) as [string, string, string, string?, string?];
const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((entry: any) => entry.asset.id === slug);
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((entry: any) => entry.style).find((entry: any) => entry.id === "retro");
const { rendition } = await readRendition(loaded.categoryFolder, loaded.folder, "retro", DEFAULT_CATALOG_ROOT);
const issues = validateRendition(loaded.asset, style, rendition).filter((issue: any) => issue.path.split(".")[1] === scale || !/^(representations|volumes)\./u.test(issue.path));
console.log(`${slug} 1:${scale}: issues ${issues.length}`);
for (const issue of issues.slice(0, 20)) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 240)}`);
const clip = /^clip:(.+)@(.+)$/u.exec(moment ?? "");
const query = clip ? { kind: "clip", clip: clip[1], timeS: Number(clip[2]) } : { kind: "pose", pose: moment?.replace("pose:", "") ?? loaded.asset.presentation.defaultPose };
const state = evaluate(loaded.asset, query, { kind: "scale", scale: { denominator: Number(scale) } }, { style, rendition });
const rows: Buffer[] = [];
for (const view of (only && only !== "all" ? only : "elevation,front,plan").split(",")) {
  const scene = depict(state, { ...textlessDepictionOptions("retro", "light-solid", Number(scale), view), marginMm: 1.5 });
  const width = 1500, density = Math.min(600, (72 * width) / (scene.widthMm * (72 / 25.4)));
  rows.push(await sharp(Buffer.from(writeSvg(scene)), { density, limitInputPixels: false, unlimited: true }).resize(width, 1000, { fit: "inside" }).flatten({ background: "#ffffff" }).png().toBuffer());
}
const sizes = await Promise.all(rows.map((row) => sharp(row).metadata()));
let top = 0;
const parts = rows.map((input, i) => { const at = top; top += sizes[i]!.height! + 12; return { input, left: 0, top: at }; });
await sharp({ create: { width: 1500, height: top, channels: 3, background: "#888888" } }).composite(parts).png().toFile(out);
console.log(out);
