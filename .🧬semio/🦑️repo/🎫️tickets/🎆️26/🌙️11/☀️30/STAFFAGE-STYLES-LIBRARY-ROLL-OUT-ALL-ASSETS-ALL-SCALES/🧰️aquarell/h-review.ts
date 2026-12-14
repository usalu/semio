/** 🪟 The review sheet of one house for the coordinator: the 1:50 elevation, front and plan drawn by the real depiction pipeline, the 1:50 axonometric of the styled body (the picture `look3d.ts` wrote before), and the elevations of 1:200 and 1:500, 1600 px wide.
 *
 * Run after `h-job.sh`: `repo capacity run --memory=1000 --cpu=1 -- <bun> h-review.ts <slug>`; writes `<houses ticket>/🗑️generated/review/aquarell/<slug>.png`.
 */
import { existsSync, mkdirSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { aquarell, assetOf, GENERATED, HERE, load, raster } from "./common.ts";

const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
const slug = process.argv[2]!;
const out = resolve(HERE, "../../../../🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/🗑️generated/review/aquarell");
const { style } = await aquarell();
const { asset, rendition } = await assetOf(slug);
const WIDTH = 1600, paper = style.paper.light;
let spaces = "";
function cell(denominator: number, viewpoint: "elevation" | "front" | "plan"): { body: string; box: number[] } {
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } }, { style, rendition });
  const svg = writeSvg(depict(state, { ...textlessDepictionOptions("aquarell", "light-solid", denominator, viewpoint), marginMm: 1.5 }));
  const open = svg.slice(svg.indexOf("<svg"), svg.indexOf(">", svg.indexOf("<svg")) + 1);
  spaces = [...open.matchAll(/xmlns:[a-z]+="[^"]+"/gu)].map((match) => match[0]).join(" ");
  return { body: svg.slice(svg.indexOf(">", svg.indexOf("<svg")) + 1, svg.lastIndexOf("</svg>")), box: /viewBox="([^"]+)"/u.exec(open)![1]!.split(/[ ,]+/u).map(Number) };
}
const parts: string[] = [];
const label = (x: number, y: number, words: string): void => void parts.push(`<text x="${x}" y="${y}" font-family="sans-serif" font-size="13" fill="#777">${words}</text>`);
const place = (c: { body: string; box: number[] }, x: number, y: number, k: number): void => void parts.push(`<svg x="${x}" y="${y}" width="${c.box[2]! * k}" height="${c.box[3]! * k}" viewBox="${c.box.join(" ")}">${c.body}</svg>`);
const fifty = (["elevation", "front", "plan"] as const).map((viewpoint) => cell(50, viewpoint));
const k = (WIDTH - 40) / fifty.reduce((sum, c) => sum + c.box[2]!, 0);
const tall = Math.max(...fifty.map((c) => c.box[3]! * k));
let x = 10;
label(10, 16, `${slug} / aquarell / 1:50 elevation, front, plan`);
for (const c of fifty) { place(c, x, 24 + tall - c.box[3]! * k, k); x += c.box[2]! * k + 10; }
const top = 24 + tall + 26, axo = join(GENERATED, "3d", `${slug}-50-axo-front-right.png`), half = 760, low = 420;
label(10, top - 6, "1:50 axonometric of the styled body");
if (!existsSync(axo)) throw new Error(`run h-job.sh first: ${axo} is missing / zuerst h-job.sh ausführen`);
parts.push(`<image x="10" y="${top}" width="${half}" height="${low}" preserveAspectRatio="xMidYMid meet" href="file://${axo}"/>`);
x = half + 30;
for (const denominator of [200, 500]) {
  const c = cell(denominator, "elevation"), wide = (WIDTH - half - 50) / 2, kk = Math.min(wide / c.box[2]!, (low - 10) / c.box[3]!);
  label(x, top - 6, `1:${denominator} elevation`);
  place(c, x, top + low - c.box[3]! * kk, kk);
  x += wide + 10;
}
const height = Math.ceil(top + low + 12);
mkdirSync(out, { recursive: true });
raster(`<svg xmlns="http://www.w3.org/2000/svg" ${spaces} width="${WIDTH}" height="${height}" viewBox="0 0 ${WIDTH} ${height}"><rect width="100%" height="100%" fill="${paper}"/>${parts.join("")}</svg>`, join(out, `${slug}.png`), WIDTH, height, paper);
rmSync(join(out, `${slug}.html`), { force: true });
console.log(join(out, `${slug}.png`));
