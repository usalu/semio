/** [DEBUG] One manga drawing: items, commands, SVG and PDF size, time, peak RSS. Usage: bun measure.ts <asset-dir-under-catalog> <asset-id> <denominator> <viewpoint> <out-prefix> */
import { readFileSync, writeFileSync } from "node:fs";
const CAT = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog";
const SRC = process.env.MODULES ?? "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules";
const [dir, id, den, viewpoint, out] = process.argv.slice(2) as [string, string, string, string, string];
const { evaluate } = await import(`${SRC}/🧮️evaluation/🟦️.ts`);
const { depict, defaultDepictionOptions } = await import(`${SRC}/🎨️depiction/🟦️.ts`);
const { writeSvg } = await import(`${SRC}/📤️export/🖼️svg/🟦️.ts`);
const { writePdf } = await import(`${SRC}/📤️export/📕️pdf/🟦️.ts`);
const asset = JSON.parse(readFileSync(`${CAT}/${dir}/${id}/🔣️.json`, "utf8")).asset;
const rendition = JSON.parse(readFileSync(`${CAT}/${dir}/${id}/🎭️styles/manga/🔣️.json`, "utf8")).rendition;
const style = JSON.parse(readFileSync(`${CAT}/🎭️styles/manga/🔣️.json`, "utf8")).style;
const t0 = performance.now();
const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(den) } }, { style, rendition });
const scene = depict(state, defaultDepictionOptions("manga", "light-solid", "en", Number(den), viewpoint));
const t1 = performance.now();
let items = 0, commands = 0;
for (const l of scene.layers) for (const i of l.items) { items++; if (i.kind === "path") commands += i.commands.length; }
const svg = writeSvg(scene, { compact: true });
const t2 = performance.now();
const pdf = writePdf([scene]);
const t3 = performance.now();
writeFileSync(`${out}.svg`, svg);
writeFileSync(`${out}.pdf`, pdf);
console.log(JSON.stringify({ asset: id, den, viewpoint, items, commands, svgBytes: svg.length, pdfBytes: pdf.length, depictS: +((t1 - t0) / 1000).toFixed(2), svgS: +((t2 - t1) / 1000).toFixed(2), pdfS: +((t3 - t2) / 1000).toFixed(2), peakRssMB: Math.round(process.resourceUsage().maxRSS / 1024) }));
