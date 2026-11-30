/** 🖼️ Renders the futuristic renditions through the real depiction (style paint included) into `🗑️generated/futuristic/depicted/<slug>-<pose>-<view>-<viewpoint>.svg` and one sheet per asset and view: `repo ./🧰️futuristic-render.ts [asset…] [--pose id] [--views dark-solid,light-solid,dark-line,light-line] [--zoom pxPerMm]`.
 * The shared approval renderer `🧰️render-approval.ts` clears a folder every style agent shares; this one only writes below the futuristic folder.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const args = process.argv.slice(2);
const option = (name: string, fallback: string) => (args.includes(`--${name}`) ? args[args.indexOf(`--${name}`) + 1]! : fallback);
const names = args.filter((a, i) => !a.startsWith("--") && !(i > 0 && args[i - 1]!.startsWith("--")));
const SLUGS = ["standing-adult", "apple-tree", "domestic-cat", "cafe-chair", "city-car", "street-lamp"].filter((slug) => names.length === 0 || names.some((n) => slug.includes(n)));
const views = option("views", "dark-solid,light-solid").split(",");
const zoom = Number(option("zoom", "0"));
const out = join(HERE, "🗑️generated", "futuristic", "depicted");
mkdirSync(out, { recursive: true });
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((entry: any) => entry.style).find((entry: any) => entry.id === "futuristic");
const catalog = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(SLUGS));
for (const loaded of catalog.loaded) {
  if (!SLUGS.includes(loaded.asset.id)) continue;
  const document = await readRendition(loaded.categoryFolder, loaded.folder, "futuristic", DEFAULT_CATALOG_ROOT);
  const pose = option("pose", loaded.asset.presentation.defaultPose);
  for (const view of views) {
    const cells: { svg: string; width: number; height: number }[] = [];
    for (const viewpoint of ["elevation", "front", "plan"] as const) {
      const state = evaluate(loaded.asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: 50 } }, { style, rendition: document.rendition });
      const svg: string = writeSvg(depict(state, { ...textlessDepictionOptions("futuristic", view, 50, viewpoint), marginMm: 3 }));
      writeFileSync(join(out, `${loaded.asset.id}-${pose}-${view}-${viewpoint}.svg`), svg);
      const box = /viewBox="([-\d. ]+)"/u.exec(svg)![1]!.split(" ").map(Number);
      cells.push({ svg, width: box[2]!, height: box[3]! });
    }
    const k = zoom > 0 ? zoom : Math.min(16, 1500 / cells.reduce((sum, cell) => sum + cell.width, 0));
    const height = Math.max(...cells.map((cell) => cell.height)) * k;
    let x = 0;
    const body = cells.map((cell) => {
      const inner = cell.svg.replace(/^<\?xml[^>]*>\s*/u, "").replace(/<svg /u, `<svg x="${x.toFixed(1)}" y="${(height - cell.height * k).toFixed(1)}" `).replace(/ width="[^"]*"/u, ` width="${(cell.width * k).toFixed(1)}"`).replace(/ height="[^"]*"/u, ` height="${(cell.height * k).toFixed(1)}"`);
      x += cell.width * k;
      return inner;
    }).join("");
    const paper = style.paper[view.startsWith("dark") ? "dark" : "light"];
    const sheet = join(out, "..", `depicted-${loaded.asset.id}-${pose}-${view}.svg`);
    writeFileSync(sheet, `<svg xmlns="http://www.w3.org/2000/svg" width="${x.toFixed(0)}" height="${height.toFixed(0)}"><rect width="100%" height="100%" fill="${paper}"/>${body}</svg>`);
    process.stdout.write(`${sheet}\n`);
  }
}
