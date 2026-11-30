/** 🧰️ Approval renderer of the staffage styles: for every asset that has at least one rendition file it draws elevation, front and plan at 1:50 in light-solid and light-line, in realistic and in every style that has a rendition,
 * into `🗑️generated/approval/<style>/<slug>-<view>.svg` (light-solid) and `<slug>-<view>-line.svg` (light-line), and writes the contact sheet `🗑️generated/approval/index.html` (rows = assets, columns = the six styles).
 *
 * Run from anywhere (the output lands beside this file):
 *   `repo tools exec bun -- <ticket folder>/🧰️render-approval.ts [--asset apple-tree,domestic-cat] [--style goofy,retro] [--catalog <dir>]`
 * The folder is shared by every modeller: only the files this run writes are overwritten, nothing is deleted. `--asset` and `--style` (comma lists) render just those; `index.html` is rebuilt from every file found on disk,
 * so the sheet always shows everyone's latest. Open it in a browser; a cell that could not be drawn in this run shows the reason in `<style>/<slug>.error.txt`.
 */
import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));

const { STYLE_IDS } = await load("🧬️schema/🟦️.ts");
const { DEFAULT_CATALOG_ROOT, availableStylesByAsset, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
const { python } = await load("🧪️tests/🧰️support/🐍️.ts");
const written: string[] = [];

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const root = flags.get("catalog") ? resolve(flags.get("catalog")!) : DEFAULT_CATALOG_ROOT;
const only = (flags.get("asset") ?? flags.get("assets"))?.split(",");
const onlyStyles = flags.get("style")?.split(",");
const out = join(HERE, "🗑️generated", "approval");
const VIEWPOINTS = ["elevation", "front", "plan"] as const;
const MODES = [["light-solid", ""], ["light-line", "-line"], ["dark-solid", "-dark"]] as const;

const styles = new Map<string, any>((await loadStyles(root)).map((entry: any) => [entry.style.id, entry.style]));
const wanted = new Set<string>([...(await availableStylesByAsset(root))].filter(([slug, found]: [string, string[]]) => found.length > 1 && (only === undefined || only.includes(slug))).map(([slug]: [string, string[]]) => slug));
const catalog = await loadCatalogFromFiles(root, undefined, wanted);

for (const loaded of catalog.loaded) {
  if (only !== undefined && !only.includes(loaded.asset.id)) continue;
  const renditions = new Map<string, any>();
  for (const id of STYLE_IDS) if (id !== "realistic") {
    const document = await readRendition(loaded.categoryFolder, loaded.folder, id, root);
    if (document !== null && styles.get(id) !== undefined) renditions.set(id, { style: styles.get(id), rendition: document.rendition });
  }
  if (renditions.size === 0) continue;
  for (const id of STYLE_IDS) {
    const styling = renditions.get(id);
    if ((id !== "realistic" && styling === undefined) || (onlyStyles !== undefined && !onlyStyles.includes(id))) continue;
    try {
      mkdirSync(join(out, id), { recursive: true });
      for (const [view, suffix] of MODES) for (const viewpoint of VIEWPOINTS) {
        const selector = { kind: "scale", scale: { denominator: 50 } } as const;
        const state = evaluate(loaded.asset, { kind: "pose", pose: loaded.asset.presentation.defaultPose }, selector, styling);
        const options = { ...textlessDepictionOptions(id, view, 50, viewpoint), marginMm: 3 };
        const name = `${loaded.asset.id}-${viewpoint}${suffix}.svg`;
        writeFileSync(join(out, id, name), writeSvg(depict(state, options)));
        written.push(join(out, id, name));
      }
    } catch (error) {
      writeFileSync(join(out, id, `${loaded.asset.id}.error.txt`), (error as Error).message);
    }
  }
}

if (written.length > 0 && flags.get("png") !== "none") {
  const list = join(tmpdir(), `approval-${process.pid}.json`);
  writeFileSync(list, JSON.stringify(written));
  python(join(HERE, "🧰️rasterize-approval.py"), "documents", [flags.get("px-per-mm") ?? "8", list]);
}
const MODE_FILES = VIEWPOINTS.flatMap((viewpoint) => MODES.map(([, suffix]) => `${viewpoint}${suffix}.svg`));
const found = new Map<string, Map<string, { files: string[] } | { error: string }>>();
for (const id of STYLE_IDS) {
  const folder = join(out, id);
  if (!existsSync(folder)) continue;
  const names = readdirSync(folder);
  for (const slug of new Set(names.map((name: string) => name.replace(/-(elevation|front|plan)(-line|-dark)?\.svg$/u, "").replace(/\.error\.txt$/u, "")))) {
    const files = MODE_FILES.map((file) => `${slug}-${file}`).filter((file) => names.includes(file));
    const cells = found.get(slug) ?? new Map();
    cells.set(id, files.length > 0 ? { files: files.map((file) => `${id}/${file}`) } : { error: names.includes(`${slug}.error.txt`) ? `see ${id}/${slug}.error.txt` : "" });
    found.set(slug, cells);
  }
}
const rows = [...found].sort(([a], [b]) => a.localeCompare(b)).map(([slug, cells]) => ({ slug, cells }));
const escape = (text: string): string => text.replace(/[&<>"]/gu, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]!);
const cell = (value: { files: string[] } | { error: string } | undefined): string =>
  value === undefined ? "<td class=none>–</td>"
  : "error" in value ? `<td class=err><pre>${escape(value.error)}</pre></td>`
  : `<td>${value.files.map((file) => `<a href="${file}" class="m ${file.endsWith("-line.svg") ? "line" : file.endsWith("-dark.svg") ? "dark" : "solid"}"><img src="${file.replace(/\.svg$/u, ".png")}" loading=lazy alt="${file}"></a>`).join("")}</td>`;
const html = `<!doctype html><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1"><title>Staffage styles approval</title>
<style>:root{color-scheme:light dark;--bg:#fff;--fg:#111}@media(prefers-color-scheme:dark){:root{--bg:#161616;--fg:#eee}}body{margin:16px;background:var(--bg);color:var(--fg);font:14px system-ui}table{border-collapse:collapse}th,td{border:1px solid #8884;padding:4px;vertical-align:top}td img{height:110px;margin:1px;background:#fff}td.err{max-width:200px;color:#c33}td.none{opacity:.4}a.m{display:none}body[data-mode=solid] a.solid,body[data-mode=line] a.line,body[data-mode=dark] a.dark{display:inline}body[data-mode=dark] td img{background:#14161c}</style>
<body data-mode=solid><h1>Staffage styles · 1:50 · elevation, front, plan</h1><p><label><input type=radio name=m checked onchange="document.body.dataset.mode='solid'"> light solid</label> <label><input type=radio name=m onchange="document.body.dataset.mode='line'"> light line</label> <label><input type=radio name=m onchange="document.body.dataset.mode='dark'"> dark solid</label></p>
<table><tr><th>asset</th>${STYLE_IDS.map((id: string) => `<th>${id}</th>`).join("")}</tr>
${rows.map((row) => `<tr><th>${escape(row.slug)}</th>${STYLE_IDS.map((id: string) => cell(row.cells.get(id))).join("")}</tr>`).join("\n")}</table>`;
mkdirSync(out, { recursive: true });
writeFileSync(join(out, "index.html"), html);
process.stdout.write(`${join(out, "index.html")}\n${rows.length} asset(s) on the sheet\n`);
