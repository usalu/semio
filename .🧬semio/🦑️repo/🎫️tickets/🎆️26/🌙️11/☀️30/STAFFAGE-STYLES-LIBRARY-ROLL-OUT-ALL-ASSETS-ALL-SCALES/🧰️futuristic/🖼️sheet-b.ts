/** 🖼️ Draws one futuristic rendition through the real depiction (style paint included) as a sheet of its three views and checks it: `bun 🖼️sheet-b.ts <slug> <scale> [--pose id] [--views light-solid,dark-solid] [--zoom pxPerMm]`.
 * Writes `🗑️generated/futuristic/b/<slug>-<scale>-<pose>-<view>.{svg,png}`, prints every issue of `validateRendition` and the 2D envelope of the scale.
 */
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const args = process.argv.slice(2);
const option = (name: string, fallback: string) => (args.includes(`--${name}`) ? args[args.indexOf(`--${name}`) + 1]! : fallback);
const [slug, scaleText] = args;
const scale = Number(scaleText);
const views = option("views", "light-solid,dark-solid").split(",");
const out = join(HERE, "..", "🗑️generated", "futuristic", "b");
mkdirSync(out, { recursive: true });
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((entry: any) => entry.style).find((entry: any) => entry.id === "futuristic");
const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
const document = await readRendition(loaded.categoryFolder, loaded.folder, "futuristic", DEFAULT_CATALOG_ROOT);
const issues = validateRendition(loaded.asset, style, document.rendition) as { code: string; path: string; message: { en: string } }[];
console.log(issues.length === 0 ? "validateRendition: ok" : `validateRendition: ${issues.length} issue(s)`);
for (const issue of issues.slice(0, 30)) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 260)}`);
const pose = option("pose", loaded.asset.presentation.defaultPose);
const selector = { kind: "scale", scale: { denominator: scale } };
const extent = (state: any, viewpoint: string): number[] => {
  const b = [Infinity, Infinity, -Infinity, -Infinity];
  for (const e of state.shapes[viewpoint]) if (e.shape.role !== "ground") for (const r of e.rings) for (const q of r) { b[0] = Math.min(b[0]!, q.x); b[1] = Math.min(b[1]!, q.y); b[2] = Math.max(b[2]!, q.x); b[3] = Math.max(b[3]!, q.y); }
  return b;
};
const styled = evaluate(loaded.asset, { kind: "pose", pose }, selector, { style, rendition: document.rendition });
const real = evaluate(loaded.asset, { kind: "pose", pose }, selector);
for (const viewpoint of ["elevation", "front", "plan"]) {
  const a = extent(styled, viewpoint), b = extent(real, viewpoint);
  const w = b[2]! - b[0]!, h = b[3]! - b[1]!;
  const d = [(a[0]! - b[0]!) / w, (a[1]! - b[1]!) / h, (a[2]! - b[2]!) / w, (a[3]! - b[3]!) / h];
  console.log(`2D envelope 1:${scale} ${pose} ${viewpoint}: styled ${a.map((n) => n.toFixed(3)).join(" ")} | real ${b.map((n) => n.toFixed(3)).join(" ")} | dev x0 y0 x1 y1 ${d.map((n) => (n * 100).toFixed(1)).join(" ")} %${d.some((n) => Math.abs(n) > style.envelope.tolerance) ? " ENVELOPE!" : ""}`);
}
const chrome = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"].find((c) => c !== undefined && existsSync(c));
for (const view of views) {
  const cells: { svg: string; width: number; height: number }[] = [];
  for (const viewpoint of ["elevation", "front", "plan"] as const) {
    const svg: string = writeSvg(depict(styled, { ...textlessDepictionOptions("futuristic", view, scale, viewpoint), marginMm: 2 }));
    const box = /viewBox="([-\d. ]+)"/u.exec(svg)![1]!.split(" ").map(Number);
    cells.push({ svg, width: box[2]!, height: box[3]! });
  }
  const zoom = Number(option("zoom", "0"));
  const k = zoom > 0 ? zoom : Math.min(60, 1500 / cells.reduce((sum, cell) => sum + cell.width, 0));
  const height = Math.max(...cells.map((cell) => cell.height)) * k;
  let x = 0;
  const body = cells.map((cell) => {
    const inner = cell.svg.replace(/^<\?xml[^>]*>\s*/u, "").replace(/<svg /u, `<svg x="${x.toFixed(1)}" y="${(height - cell.height * k).toFixed(1)}" `).replace(/ width="[^"]*"/u, ` width="${(cell.width * k).toFixed(1)}"`).replace(/ height="[^"]*"/u, ` height="${(cell.height * k).toFixed(1)}"`);
    x += cell.width * k;
    return inner;
  }).join("");
  const paper = style.paper[view.startsWith("dark") ? "dark" : "light"];
  const stem = join(out, `${slug}-${scale}-${pose}-${view}`);
  writeFileSync(`${stem}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="${x.toFixed(0)}" height="${height.toFixed(0)}"><rect width="100%" height="100%" fill="${paper}"/>${body}</svg>`);
  if (chrome !== undefined) spawnSync(chrome, ["--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1", `--window-size=${Math.ceil(x)},${Math.ceil(height)}`, `--screenshot=${stem}.png`, `file://${stem}.svg`], { stdio: "ignore" });
  console.log(`${stem}.png`);
}
