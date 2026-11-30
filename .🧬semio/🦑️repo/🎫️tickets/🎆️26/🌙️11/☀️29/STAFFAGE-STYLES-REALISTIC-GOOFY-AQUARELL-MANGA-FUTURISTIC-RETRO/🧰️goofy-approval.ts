/** 🎠 Goofy approval sheets through the real depiction: every approval asset in the goofy style at 1:50, the three views side by side in one HTML page per graphic view, into `🗑️generated/goofy/approval/` (own folder, so the shared approval renderer of the ticket is not disturbed).
 *
 * Run: repo ./🧰️goofy-approval.ts [pose-of-human] [pose-of-cat]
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

const ASSETS = ["standing-adult", "domestic-cat", "cafe-chair", "city-car", "street-lamp", "apple-tree"];
const poses: Record<string, string | undefined> = { "standing-adult": process.argv[2], "domestic-cat": process.argv[3] };
const out = join(HERE, "🗑️generated", "goofy", "approval");
mkdirSync(out, { recursive: true });
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((entry: any) => entry.style).find((entry: any) => entry.id === "goofy");
const catalog = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT);
for (const view of ["light-solid", "light-line", "dark-solid", "dark-line"]) {
  const cells: string[] = [];
  for (const id of ASSETS) {
    const loaded = catalog.loaded.find((entry: any) => entry.asset.id === id);
    const rendition = (await readRendition(loaded.categoryFolder, loaded.folder, "goofy", DEFAULT_CATALOG_ROOT)).rendition;
    const state = evaluate(loaded.asset, { kind: "pose", pose: poses[id] ?? loaded.asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: 50 } }, { style, rendition });
    cells.push(`<div>${["elevation", "front", "plan"].map((viewpoint) => writeSvg(depict(state, { ...textlessDepictionOptions("goofy", view, 50, viewpoint), marginMm: 3 }))).join("")}</div>`);
  }
  const name = `${view}${poses["standing-adult"] === undefined ? "" : "-posed"}.html`;
  writeFileSync(join(out, name), `<!doctype html><meta charset=utf-8><style>body{margin:0;background:${view.startsWith("dark") ? style.paper.dark : style.paper.light};zoom:2.2}div{display:flex;align-items:flex-end;gap:2mm;padding:2mm}svg{flex:none}</style>${cells.join("\n")}`);
  process.stdout.write(`${join(out, name)}\n`);
}
