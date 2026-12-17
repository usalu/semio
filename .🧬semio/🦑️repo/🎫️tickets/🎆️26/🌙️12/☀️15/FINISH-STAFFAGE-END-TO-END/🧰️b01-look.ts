/** 🔭️ Look sheet of the b01 modeller: the evaluated 2D drawing of one asset at one scale, realistic and the five styles (rows), side elevation, front elevation and plan (columns), magnified.
 * Flat swatch colours and the contour at its paper width; no paint effects. A quick look while drawing; the official preview is `T2/🧰️styled-model-preview.ts`.
 *
 * Run: `repo capacity run --memory=600 --cpu=1 -- repo tools exec --light bun -- 🧰️b01-look.ts <out dir> <category/slug> <scale> [<pose>] [<category/slug> <scale> <pose> …]` (pose `-` = default)
 */
import { readFileSync, writeFileSync, existsSync, mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import sharp from "sharp";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "../../../../../../..");
const S = join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const args = process.argv.slice(2);
const out = args.shift()!;
mkdirSync(out, { recursive: true });
const STYLES = ["realistic", "goofy", "aquarell", "manga", "futuristic", "retro"];
for (let a = 0; a + 1 < args.length; a += 3) {
  const slug = args[a]!, scale = args[a + 1]!, poseArg = args[a + 2] ?? "-";
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", slug, "🔣️.json"), "utf8")).asset;
  const pose = poseArg === "-" ? asset.presentation.defaultPose : poseArg;
  const selector = { kind: "scale", scale: { denominator: Number(scale) } };
  const pxPerM = Math.min(4000, 260 / Math.max(asset.dimensions.widthM, asset.dimensions.heightM));
  const cellW = 330, cellH = 250;
  let svg = "";
  STYLES.forEach((styleId, row) => {
    let state: any, style: any = undefined, rendition: any = undefined;
    try {
      if (styleId === "realistic") state = evaluate(asset, { kind: "pose", pose }, selector);
      else {
        style = JSON.parse(readFileSync(join(S, "🗂️catalog/🎭️styles", styleId, "🔣️.json"), "utf8")).style;
        rendition = JSON.parse(readFileSync(join(S, "🗂️catalog", slug, "🎭️styles", styleId, "🔣️.json"), "utf8")).rendition;
        state = evaluate(asset, { kind: "pose", pose }, selector, { style, rendition });
      }
    } catch (error) { console.log(slug, scale, styleId, "evaluate failed:", String(error).slice(0, 300)); return; }
    const pens = styleId === "realistic" ? asset.representations[scale].pens : style.pens[scale];
    const outline = style?.paint?.outline ?? { factor: 1 };
    ["elevation", "front", "plan"].forEach((view, col) => {
      const shapes = [...state.shapes[view]].map((s: any, i: number) => ({ s, i })).sort((p: any, q: any) => (p.s.shape.role === "ground" ? -1 : 0) - (q.s.shape.role === "ground" ? -1 : 0) || p.s.shape.z - q.s.shape.z || p.i - q.i).map((e: any) => e.s);
      const pts = shapes.filter((s: any) => s.shape.role !== "ground").flatMap((s: any) => s.rings.flat());
      if (pts.length === 0) return;
      const cx = (Math.min(...pts.map((p: any) => p.x)) + Math.max(...pts.map((p: any) => p.x))) / 2, cy = (Math.min(...pts.map((p: any) => p.y)) + Math.max(...pts.map((p: any) => p.y))) / 2;
      const X = (p: any): string => `${(col * cellW + cellW / 2 + (p.x - cx) * pxPerM).toFixed(1)},${(row * cellH + cellH / 2 - (p.y - cy) * pxPerM).toFixed(1)}`;
      for (const s of shapes) {
        const sh = s.shape;
        const grey = Math.round(sh.tone * 255);
        const fill = sh.filled === false ? "none" : sh.swatch !== undefined ? (style.swatches[sh.swatch]?.light ?? "#f0f") : `rgb(${grey},${grey},${grey})`;
        const pen = sh.penMm ?? pens[sh.role];
        const lined = pen !== null && pen !== undefined && (outline.roles === undefined || outline.roles.includes(sh.role) || sh.filled === false);
        const widthPx = lined ? Math.max(0.3, ((pen * (outline.factor ?? 1)) / 1000) * Number(scale) * pxPerM) : 0;
        const d = s.rings.map((ring: any[]) => `M${ring.map(X).join("L")}${sh.filled === false ? "" : "Z"}`).join("");
        svg += `<path d="${d}" fill="${fill}" fill-rule="evenodd" stroke="${lined ? (style?.ink?.light ?? "#111") : "none"}" stroke-width="${widthPx.toFixed(2)}" stroke-linejoin="round"/>`;
      }
      svg += `<text x="${col * cellW + 6}" y="${row * cellH + 14}" font-size="11" font-family="sans-serif" fill="#555">${styleId} ${view} ${shapes.length}</text>`;
    });
  });
  const width = 3 * cellW, height = STYLES.length * cellH;
  const doc = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}"><rect width="100%" height="100%" fill="#fbfaf6"/>${svg}</svg>`;
  const file = join(out, `${slug.split("/").pop()}-${scale}-${pose}.png`);
  await sharp(Buffer.from(doc)).png().toFile(file);
  console.log("wrote", file);
}
