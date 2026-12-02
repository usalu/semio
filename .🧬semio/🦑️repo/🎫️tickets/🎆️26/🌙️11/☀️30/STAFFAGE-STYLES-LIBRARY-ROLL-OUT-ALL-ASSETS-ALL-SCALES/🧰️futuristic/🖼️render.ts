/** 🖼️ Renders one futuristic rendition at one scale through the real depiction (style paint) as one sheet of elevation, front and plan per graphic view: `sh ./🧰️run.sh ./🖼️render.ts <slug> <scale> [--pose id] [--views dark-solid,light-solid] [--width px]` → `../🗑️generated/futuristic/<slug>-<scale>-<pose>-<view>.svg`. */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { completed } from "./🧰️pens.ts";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const args = process.argv.slice(2);
const option = (name: string, fallback: string) => (args.includes(`--${name}`) ? args[args.indexOf(`--${name}`) + 1]! : fallback);
const [slug, scaleText] = args;
const denominator = Number(scaleText);
const out = join(HERE, "..", "🗑️generated", "futuristic");
mkdirSync(out, { recursive: true });
const style = completed((await loadStyles(DEFAULT_CATALOG_ROOT)).map((entry: any) => entry.style).find((entry: any) => entry.id === "futuristic"));
const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
const document = await readRendition(loaded.categoryFolder, loaded.folder, "futuristic", DEFAULT_CATALOG_ROOT);
const pose = option("pose", loaded.asset.presentation.defaultPose);
for (const view of option("views", "dark-solid,light-solid").split(",")) {
  const cells: { svg: string; width: number; height: number }[] = [];
  for (const viewpoint of ["elevation", "front", "plan"] as const) {
    const state = evaluate(loaded.asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } }, { style, rendition: document.rendition });
    const svg: string = writeSvg(depict(state, { ...textlessDepictionOptions("futuristic", view, denominator, viewpoint), marginMm: 1.5 }));
    const box = /viewBox="([-\d. ]+)"/u.exec(svg)![1]!.split(" ").map(Number);
    cells.push({ svg, width: box[2]!, height: box[3]! });
  }
  const k = Number(option("width", "1500")) / cells.reduce((sum, cell) => sum + cell.width, 0);
  const height = Math.max(...cells.map((cell) => cell.height)) * k;
  let x = 0;
  const body = cells.map((cell) => {
    const inner = cell.svg.replace(/^<\?xml[^>]*>\s*/u, "").replace(/<svg /u, `<svg x="${x.toFixed(1)}" y="${(height - cell.height * k).toFixed(1)}" `).replace(/ width="[^"]*"/u, ` width="${(cell.width * k).toFixed(1)}"`).replace(/ height="[^"]*"/u, ` height="${(cell.height * k).toFixed(1)}"`);
    x += cell.width * k;
    return inner;
  }).join("");
  const sheet = join(out, `${slug}-${denominator}-${pose}-${view}.svg`);
  writeFileSync(sheet, `<svg xmlns="http://www.w3.org/2000/svg" width="${x.toFixed(0)}" height="${height.toFixed(0)}"><rect width="100%" height="100%" fill="${style.paper[view.startsWith("dark") ? "dark" : "light"]}"/>${body}</svg>`);
  process.stdout.write(`${sheet} ${k.toFixed(1)} px/mm\n`);
}
