/** 🖼️ Renders the aquarell rendition of one asset with the real depiction pipeline (style paint included) into one square sheet of the three views, or of a single view for a close look.
 *
 * Usage: repo ./🧰️aquarell-render.ts <slug> <pose|-> <light-solid|dark-solid|light-line|dark-line> <out.svg> [elevation|front|plan]
 */
import { writeFileSync } from "node:fs";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { depict, textlessDepictionOptions } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { writeSvg } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { loadCatalogFromFiles, loadStyles, readRendition } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { validateRendition, validateStyle } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";

const [slug, pose, view, out, only] = process.argv.slice(2) as [string, string, string, string, string | undefined];
const style = (await loadStyles()).map((entry: { style: { id: string } }) => entry.style).find((entry) => entry.id === "aquarell") as never;
const catalog = await loadCatalogFromFiles(undefined, undefined, new Set([slug]));
const loaded = catalog.loaded.find((entry) => entry.asset.id === slug)!;
const document = (await readRendition(loaded.categoryFolder, loaded.folder, "aquarell" as never))!;
const issues = [...validateStyle(style, "aquarell"), ...validateRendition(loaded.asset, style, document.rendition)];
for (const issue of issues) console.log(`ISSUE ${issue.code} ${issue.path}: ${issue.message.en}`);
const state = evaluate(loaded.asset, { kind: "pose", pose: pose === "-" ? loaded.asset.presentation.defaultPose : pose }, { kind: "scale", scale: { denominator: 50 } }, { style, rendition: document.rendition } as never);
const cells = ((only ? [only] : ["elevation", "front", "plan"]) as ("elevation" | "front" | "plan")[]).map((viewpoint) => {
  const svg = writeSvg(depict(state, { ...textlessDepictionOptions("aquarell" as never, view as never, 50, viewpoint), marginMm: 3 }));
  const open = svg.slice(svg.indexOf("<svg"), svg.indexOf(">", svg.indexOf("<svg")) + 1);
  const box = /viewBox="([^"]+)"/u.exec(open)![1]!.split(/[ ,]+/u).map(Number);
  return { body: svg.slice(svg.indexOf(">", svg.indexOf("<svg")) + 1, svg.lastIndexOf("</svg>")), box, spaces: [...open.matchAll(/xmlns:[a-z]+="[^"]+"/gu)].map((match) => match[0]).join(" ") };
});
const gap = 4;
const total = cells.reduce((sum, cell) => sum + cell.box[2]!, 0) + gap * (cells.length - 1);
const tall = Math.max(...cells.map((cell) => cell.box[3]!));
const side = Math.max(total, tall);
let x = (side - total) / 2;
const parts = cells.map((cell) => {
  const part = `<svg x="${x}" y="${(side + tall) / 2 - cell.box[3]!}" width="${cell.box[2]}" height="${cell.box[3]}" viewBox="${cell.box.join(" ")}">${cell.body}</svg>`;
  x += cell.box[2]! + gap;
  return part;
});
const paper = (style as { paper: { light: string; dark: string } }).paper[view.startsWith("dark") ? "dark" : "light"];
writeFileSync(out, `<svg xmlns="http://www.w3.org/2000/svg" ${cells[0]!.spaces} width="1800" height="1800" viewBox="0 0 ${side} ${side}"><rect width="100%" height="100%" fill="${paper}"/>${parts.join("")}</svg>`);
console.log(`${slug} ${view} ${pose}: ${issues.length} issues`);
