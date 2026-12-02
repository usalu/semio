/** 🪞️ The realistic drawings of one asset as one picture (worker manga-b): elevation, front, plan and one axonometric view per scale in the default pose, magnified to the same size, to learn the pose and what each scale keeps.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> b-real.ts <category>/<slug> [scales] [pose]` (writes `../🗑️generated/manga/b-real/<slug>.png`).
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
const path = process.argv[2]!;
const slug = path.split("/")[1]!;
const scales = (process.argv[3] ?? "50,100,200,500").split(",");
const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", path, "🔣️.json"), "utf8")).asset;
const pose = process.argv[4] ?? asset.presentation.defaultPose;
await loadAxonometric();
const rows: string[] = [];
let width = 0;
for (const scale of scales) {
  const denominator = Number(scale);
  const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } });
  const cells: string[] = [];
  let w = 20;
  for (const viewpoint of ["elevation", "front", "plan", "axonometric"]) {
    const options = { ...textlessDepictionOptions("realistic", "light-solid", denominator, viewpoint), marginMm: 1.5, ...(viewpoint === "axonometric" ? { axonometric: { kind: "free", azimuthDeg: -35, elevationDeg: 20 } } : {}) };
    const scene = depict(state, options, {});
    const f = 0.2 * denominator;
    cells.push(writeSvg(scene).replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="${(scene.widthMm * f).toFixed(0)}" height="${(scene.heightMm * f).toFixed(0)}"`));
    w += scene.widthMm * f + 12;
  }
  width = Math.max(width, w);
  rows.push(`<div style="white-space:nowrap">1:${scale} ${cells.join(" ")}</div>`);
}
const out = join(HERE, "../🗑️generated/manga/b-real");
mkdirSync(out, { recursive: true });
const html = join(out, `${slug}.html`);
const png = join(out, `${slug}.png`);
writeFileSync(html, `<html><body style="margin:8px;background:#fff;font:11px sans-serif">${rows.join("")}</body></html>`);
const chrome = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium"].find((c) => c !== undefined && c !== "" && existsSync(c));
for (let attempt = 0; attempt < 4; attempt++) {
  const r = spawnSync(chrome!, ["--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1", `--screenshot=${png}`, `--window-size=${Math.ceil(width)},${scales.length * 400 + 20}`, `file://${html}`], { stdio: "ignore" });
  if (r.status === 0 && existsSync(png)) break;
}
console.log(png);
