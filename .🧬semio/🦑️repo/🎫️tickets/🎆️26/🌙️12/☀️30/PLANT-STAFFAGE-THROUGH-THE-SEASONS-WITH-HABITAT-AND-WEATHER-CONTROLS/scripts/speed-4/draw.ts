/* one axonometric drawing as PNG with plain node, for plants light enough; BASE=<module tree> loads the mesh module from there; draw.ts <asset> <stage> <png> */
import { readFileSync } from "node:fs";
import { registerHooks, createRequire } from "node:module";
const R = "/Users/ueli/Documents/semio", S = `${R}/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules`;
const base = process.env.BASE;
if (base) registerHooks({ load: (url, context, next) => {
  const path = decodeURIComponent(url);
  const made = next(url, context);
  return path.endsWith("🧱️mesh/🟦️.ts") && path.includes("axonometric") ? { ...made, source: readFileSync(`${base}/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts`) } : made;
} });
const [id, stage, out] = process.argv.slice(2) as [string, string, string];
const { plantOf, seasonPath } = await import(`${S}/🍂️season/🩺️check/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🍂️season/🟦️.ts`);
const { evaluate } = await import(`${S}/🧮️evaluation/🟦️.ts`);
const { depict, defaultDepictionOptions, loadAxonometric } = await import(`${S}/🎨️depiction/🟦️.ts`);
const { svgMarkup } = await import(`${S}/📤️export/🖼️svg/🟦️.ts`);
await loadAxonometric();
const made = seasonedAsset(plantOf(id), JSON.parse(readFileSync(seasonPath(id), "utf8")).season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 });
const selector = { kind: "scale", scale: { denominator: 50 } } as const;
const scene = depict(evaluate(made, { kind: "pose", pose: made.presentation.defaultPose }, selector), { ...defaultDepictionOptions("realistic", "light-solid", "en", 50, "axonometric"), representation: selector, profile: { id: "proof", title: { en: "Proof", de: "Probe" }, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0 }, annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: false } });
let x0 = Infinity, x1 = -Infinity, y0 = Infinity, y1 = -Infinity;
for (const layer of scene.layers) if (layer.id !== "background") for (const item of layer.items) if (item.kind === "path") for (const c of item.commands) if (c.op !== "Z") { x0 = Math.min(x0, c.x); x1 = Math.max(x1, c.x); y0 = Math.min(y0, c.y); y1 = Math.max(y1, c.y); }
const zoom = 1400 / (x1 - x0);
if (process.env.PROBE) {
  const [px, py] = process.env.PROBE.split(",").map(Number) as [number, number];
  const hits: [number, string][] = [];
  for (const layer of scene.layers) for (const item of layer.items) if (item.kind === "path") {
    const inside = item.commands.filter((c: any) => c.op !== "Z" && Math.hypot((c.x - x0) * zoom - px, (c.y - y0) * zoom - py) < 14).length;
    if (inside > 0) hits.push([inside, `${item.id} ${item.stroke ? `stroke ${item.stroke.color} ${item.stroke.widthMm}` : ""} ${item.fill ? `fill ${item.fill.color}` : ""}`]);
  }
  console.log(hits.sort((a, b) => b[0] - a[0]).slice(0, 12).map((h) => h.join(" ")).join("\n"));
}
const svg = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" width="1400" height="${Math.round((y1 - y0) * zoom)}" viewBox="${x0} ${y0} ${x1 - x0} ${y1 - y0}">${svgMarkup(scene)}</svg>`;
const sharp = createRequire(`${S}/🍂️season/🖨️preview/🟦️.ts`)("sharp");
await sharp(Buffer.from(svg), { limitInputPixels: false, unlimited: true }).flatten({ background: "#f7f3e3" }).png().toFile(out);
console.log("max rss MB", Math.round(process.resourceUsage().maxRSS / 1024));
