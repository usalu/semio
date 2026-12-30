/** 🖼️ The aquarell rendition of one asset drawn by the real depiction pipeline (style paint included): elevation and front in one row as wide as the sheet, the plan below at the same magnification and beside it both elevations small.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> h-look.ts <slug> [--scales 50,100,200,500] [--pose <id>] [--view light-solid|light-line|dark-solid|dark-line] [--width 2000]`
 * Writes `../🗑️generated/aquarell/<slug>[-<pose>]-<view>.png` (and the svg).
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { aquarell, assetOf, flagsOf, GENERATED, load, raster } from "./common.ts";

const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
const { flags, rest } = flagsOf(process.argv);
const slug = rest[0]!;
const view = flags.get("view") ?? "light-solid";
const { style } = await aquarell();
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
    const svg = writeSvg(depict(state, { ...textlessDepictionOptions("aquarell", view, denominator, viewpoint), marginMm: 1.5 }));
    const open = svg.slice(svg.indexOf("<svg"), svg.indexOf(">", svg.indexOf("<svg")) + 1);
    return { body: svg.slice(svg.indexOf(">", svg.indexOf("<svg")) + 1, svg.lastIndexOf("</svg>")), box: /viewBox="([^"]+)"/u.exec(open)![1]!.split(/[ ,]+/u).map(Number), spaces: [...open.matchAll(/xmlns:[a-z]+="[^"]+"/gu)].map((match) => match[0]).join(" ") };
  });
  return { denominator, cells, wide: cells.reduce((sum, cell) => sum + cell.box[2]!, 0), tall: Math.max(...cells.map((cell) => cell.box[3]!)) };
});
const parts: string[] = [];
let y = 10;
let spaces = "";
for (const row of rows) {
  const [side, front, plan] = row.cells as [Cell, Cell, Cell];
  const k = (width - 30) / (side.box[2]! + front.box[2]!);
  const tall = Math.max(side.box[3]!, front.box[3]!) * k;
  const place = (cell: Cell, x: number, top: number, scale: number): void => void parts.push(`<svg x="${x}" y="${top}" width="${cell.box[2]! * scale}" height="${cell.box[3]! * scale}" viewBox="${cell.box.join(" ")}">${cell.body}</svg>`);
  spaces = side.spaces;
  place(side, 10, y + tall - side.box[3]! * k, k);
  place(front, 20 + side.box[2]! * k, y + tall - front.box[3]! * k, k);
  y += tall + 14;
  place(plan, 10, y, k);
  const small = Math.min(4, (width - 40 - plan.box[2]! * k) / (side.box[2]! + front.box[2]!));
  place(side, 30 + plan.box[2]! * k, y, small);
  place(front, 40 + plan.box[2]! * k + side.box[2]! * small, y, small);
  y += plan.box[3]! * k + 14;
}
const paper = style.paper[view.startsWith("dark") ? "dark" : "light"];
const svg = `<svg xmlns="http://www.w3.org/2000/svg" ${spaces} width="${width}" height="${Math.ceil(y)}" viewBox="0 0 ${width} ${Math.ceil(y)}"><rect width="100%" height="100%" fill="${paper}"/>${parts.join("")}</svg>`;
const stem = join(GENERATED, `${slug}${pose === asset.presentation.defaultPose ? "" : `-${pose}`}-${view}${flags.has("scales") ? `-${scales.join("-")}` : ""}`);
writeFileSync(`${stem}.svg`, svg);
raster(svg, `${stem}.png`, width, Math.ceil(y), paper);
console.log(`${stem}.png`);
