/** 🖼️ The futuristic rendition of one asset drawn by the real depiction pipeline (style paint included): one row per scale with the three views, every row magnified to the same size so the generalisation can be compared, and a strip of the true paper sizes on the right.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> look.ts <slug> [--scales 50,100,200,500] [--pose <id>] [--view light-solid|light-line|dark-solid|dark-line] [--width 2000]`
 * Writes `../🗑️generated/futuristic/<slug>[-<pose>]-<view>.png` (and the svg).
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { futuristic, assetOf, flagsOf, GENERATED, load, raster } from "./common.ts";

const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
const { flags, rest } = flagsOf(process.argv);
const slug = rest[0]!;
const view = flags.get("view") ?? "light-solid";
const { style } = await futuristic();
const { asset, rendition } = await assetOf(slug);
const scales = (flags.get("scales")?.split(",") ?? ["50", "100", "200", "500"]).filter((scale) => rendition.representations[scale] !== undefined);
const pose = flags.get("pose") ?? asset.presentation.defaultPose;
const width = Number(flags.get("width") ?? 2000);
mkdirSync(GENERATED, { recursive: true });

type Cell = { body: string; box: number[]; spaces: string };
const rows = scales.map((scale) => {
  const denominator = Number(scale);
  const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } }, { style, rendition });
  const cells: Cell[] = (["elevation", "front", "plan"] as const).map((viewpoint) => {
    const svg = writeSvg(depict(state, { ...textlessDepictionOptions("futuristic", view, denominator, viewpoint), marginMm: 1.5 }));
    const open = svg.slice(svg.indexOf("<svg"), svg.indexOf(">", svg.indexOf("<svg")) + 1);
    return { body: svg.slice(svg.indexOf(">", svg.indexOf("<svg")) + 1, svg.lastIndexOf("</svg>")), box: /viewBox="([^"]+)"/u.exec(open)![1]!.split(/[ ,]+/u).map(Number), spaces: [...open.matchAll(/xmlns:[a-z]+="[^"]+"/gu)].map((match) => match[0]).join(" ") };
  });
  return { denominator, cells, wide: cells.reduce((sum, cell) => sum + cell.box[2]!, 0), tall: Math.max(...cells.map((cell) => cell.box[3]!)) };
});
const main = width * 0.72;
const true1 = 4;
const parts: string[] = [];
let y = 10;
let spaces = "";
for (const row of rows) {
  const k = (main - 40) / row.wide;
  let x = 10;
  parts.push(`<text x="6" y="${y + 12}" font-family="sans-serif" font-size="13" fill="#888">1:${row.denominator}</text>`);
  for (const cell of row.cells) {
    spaces = cell.spaces;
    parts.push(`<svg x="${x}" y="${y + (row.tall - cell.box[3]!) * k}" width="${cell.box[2]! * k}" height="${cell.box[3]! * k}" viewBox="${cell.box.join(" ")}">${cell.body}</svg>`);
    x += cell.box[2]! * k + 10;
  }
  let tx = main + 10;
  for (const cell of row.cells) {
    parts.push(`<svg x="${tx}" y="${y + 20 + (row.tall - cell.box[3]!) * true1}" width="${cell.box[2]! * true1}" height="${cell.box[3]! * true1}" viewBox="${cell.box.join(" ")}">${cell.body}</svg>`);
    tx += cell.box[2]! * true1 + 4;
  }
  y += Math.max(row.tall * k, row.tall * true1 + 20) + 14;
}
const paper = style.paper[view.startsWith("dark") ? "dark" : "light"];
const svg = `<svg xmlns="http://www.w3.org/2000/svg" ${spaces} width="${width}" height="${Math.ceil(y)}" viewBox="0 0 ${width} ${Math.ceil(y)}"><rect width="100%" height="100%" fill="${paper}"/>${parts.join("")}</svg>`;
const stem = join(GENERATED, `${slug}${pose === asset.presentation.defaultPose ? "" : `-${pose}`}-${view}${flags.has("scales") ? `-${scales.join("-")}` : ""}`);
writeFileSync(`${stem}.svg`, svg);
raster(svg, `${stem}.png`, width, Math.ceil(y), paper);
console.log(`${stem}.png`);
