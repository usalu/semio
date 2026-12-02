/** 👀️ The look of one asset in aquarell (or realistic, for study) at one scale through the real pipeline: the three 2D views with the style paint and two axonometric views of the styled body on one sheet, enlarged and at paper size, plus the checks (validateRendition, 2D boxes of the pose against the realistic ones, 3D box at rest, 3D silhouette against the 2D drawing).
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> 🧰️aquarell/c-look.ts --asset <slug> --scale <50|100|200|500> [--style realistic] [--pose <id> | --clip <id> --t <s>] [--view light-solid] [--tag <name>] [--only elevation,front,plan,axo] [--tall 620]` (worker c: `--only` keeps the named cells, so a single view fills the sheet)
 * Writes `🗑️generated/aquarell/b-<slug>-<scale>-<tag|pose>.png`.
 */
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { Slots, frameDataOf } = await load("🔨️modules/🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🔨️modules/🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts");
const { restBounds, boundsDeviation } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slug = flags.get("asset")!;
const scale = flags.get("scale") ?? "50";
const denominator = Number(scale);
const styleId = flags.get("style") ?? "aquarell";
const view = flags.get("view") ?? "light-solid";
const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
const asset = loaded.asset;
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((e: any) => e.style).find((s: any) => s.id === styleId);
const rendition = styleId === "realistic" ? undefined : (await readRendition(loaded.categoryFolder, loaded.folder, styleId, DEFAULT_CATALOG_ROOT)).rendition;
const styling = rendition === undefined ? undefined : { style, rendition };
const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
const tag = flags.get("tag") ?? (query.kind === "pose" ? query.pose : `${query.clip}-${query.timeS}`);
const selector = { kind: "scale", scale: { denominator } } as const;
const pct = (n: number): string => `${(n * 100).toFixed(1)}%`;
console.log(`== ${slug} ${styleId} 1:${scale} ${tag}`);

type Box = number[];
const boxOf = (state: any, viewpoint: string): Box => {
  const pts = state.shapes[viewpoint].filter((s: any) => s.shape.role !== "ground").flatMap((s: any) => s.rings.flat());
  return [Math.min(...pts.map((p: any) => p.x)), Math.min(...pts.map((p: any) => p.y)), Math.max(...pts.map((p: any) => p.x)), Math.max(...pts.map((p: any) => p.y))];
};
const edges = (a: Box, b: Box): string => {
  const w = b[2]! - b[0]!, h = b[3]! - b[1]!;
  const d = [(a[0]! - b[0]!) / w, (a[2]! - b[2]!) / w, (a[1]! - b[1]!) / h, (a[3]! - b[3]!) / h];
  return `x0 ${pct(d[0]!)} x1 ${pct(d[1]!)} y0 ${pct(d[2]!)} y1 ${pct(d[3]!)}${d.some((e) => Math.abs(e) > 0.08) ? "  ENVELOPE!" : ""}   [${a.map((n) => n.toFixed(3)).join(" ")}] real [${b.map((n) => n.toFixed(3)).join(" ")}]`;
};
const drawnViews = asset.representations[scale]?.status === "authored" ? ["elevation", "front", "plan"] : [];
const previewAsset = drawnViews.length ? asset : structuredClone(asset);
const previewStyle = drawnViews.length || !styling ? styling : structuredClone(styling);
if (!drawnViews.length) {
  const empty = { ...asset.representations[asset.presentation.defaultScale], status: "authored", denominator, validRange: { minDenominator: denominator, maxDenominator: denominator }, geometry: { elevation: [], front: [], plan: [] } };
  previewAsset.representations[scale] = empty;
  if (previewStyle) previewStyle.rendition.representations[scale] = empty;
}
const state = evaluate(previewAsset, query, selector, previewStyle);
const real = evaluate(previewAsset, query, selector);
if (rendition !== undefined) {
  const issues = validateRendition(asset, style, rendition) as { path: string; code: string; message: { en: string } }[];
  console.log(issues.length === 0 ? "validateRendition: ok" : `validateRendition: ${issues.length} issue(s)`);
  for (const issue of issues.slice(0, 25)) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 220)}`);
  for (const viewpoint of drawnViews) console.log(`2D ${viewpoint.padEnd(9)} ${rendition.representations[scale].geometry[viewpoint].length} shapes  ${edges(boxOf(state, viewpoint), boxOf(real, viewpoint))}`);
  const body = rendition.volumes[scale].body;
  const a = restBounds(asset, body, denominator), b = restBounds(asset, asset.volumes[scale].body, denominator);
  const dev = boundsDeviation(a, b) as number[];
  console.log(`3D rest ${body.length} solids  lateral ${pct(dev[0]!)} up ${pct(dev[1]!)} ahead ${pct(dev[2]!)}${dev.some((e) => e > 0.08) ? "  ENVELOPE!" : ""}   min [${a.min.map((n: number) => n.toFixed(3)).join(" ")}] max [${a.max.map((n: number) => n.toFixed(3)).join(" ")}] real min [${b.min.map((n: number) => n.toFixed(3)).join(" ")}] max [${b.max.map((n: number) => n.toFixed(3)).join(" ")}]`);
  const clone = structuredClone(previewAsset);
  clone.representations[scale] = previewStyle.rendition.representations[scale];
  clone.volumes[scale] = { ...clone.volumes[scale], body: body.map(({ swatch: _s, ...solid }: any) => solid), thermal: [], structure: [] };
  const posed = evaluate(clone, query, selector);
  const slots = new Slots();
  const mm = denominator / 1000;
  const frame = frameDataOf({ asset: clone, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(clone.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfacesAt(clone, denominator, "body")) } }, slots }, posed, {});
  const soup = poseSoup(clone, frame, slots.map, denominator, "body");
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (let t = 0; t < soup.part.length; t++) {
    const part = soup.parts[soup.part[t]!]!;
    if (part.kind !== "solid" || part.role === "ground") continue;
    for (let c = 0; c < 3; c++) {
      const i = soup.indices[3 * t + c]!;
      const p = [soup.vertices[3 * i + 2]!, soup.vertices[3 * i + 1]!, soup.vertices[3 * i]!];
      for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k]!, p[k]!); hi[k] = Math.max(hi[k]!, p[k]!); }
    }
  }
  const sil: Record<string, Box> = { elevation: [lo[0]!, lo[1]!, hi[0]!, hi[1]!], front: [lo[2]!, lo[1]!, hi[2]!, hi[1]!], plan: [lo[0]!, lo[2]!, hi[0]!, hi[2]!] };
  for (const viewpoint of drawnViews) {
    const two = boxOf(state, viewpoint), three = sil[viewpoint]!;
    const w = two[2]! - two[0]!, h = two[3]! - two[1]!;
    const d = Math.max(Math.abs(three[0]! - two[0]!) / w, Math.abs(three[2]! - two[2]!) / w, Math.abs(three[1]! - two[1]!) / h, Math.abs(three[3]! - two[3]!) / h);
    console.log(`silhouette ${viewpoint.padEnd(9)} 3D vs 2D ${pct(d)}${d > 0.05 ? "  MISMATCH!" : ""}`);
  }
}
if (flags.has("metrics")) process.exit(0);
await loadAxonometric();
const cells: { name: string; svg: string; w: number; h: number }[] = [];
const sized = (svg: string): { w: number; h: number } => { const m = /viewBox="([^"]+)"/u.exec(svg)![1]!.split(/[ ,]+/u).map(Number); return { w: m[2]!, h: m[3]! }; };
const only = flags.get("only")?.split(",");
for (const viewpoint of drawnViews.filter((v) => only === undefined || only.includes(v))) {
  const svg = writeSvg(depict(state, { ...textlessDepictionOptions(styleId, view, denominator, viewpoint), marginMm: 2 }));
  cells.push({ name: viewpoint, svg, ...sized(svg) });
}
for (const [name, azimuthDeg, elevationDeg] of ([["axo front-left", -35, 20], ["axo back-right", 145, 25]] as const).filter(() => only === undefined || only.includes("axo"))) {
  try {
    const svg = writeSvg(depict(state, { ...textlessDepictionOptions(styleId, view, denominator, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg }, marginMm: 2 }, {}));
    cells.push({ name, svg, ...sized(svg) });
  } catch (error) { throw new Error(`axonometric ${name} failed`, { cause: error }); }
}
const paper = view.startsWith("dark") ? style.paper?.dark ?? "#222" : style.paper?.light ?? "#fff";
const tall = Number(flags.get("tall") ?? 620);
const fit = (svg: string, w: number, h: number): string => svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="${w}" height="${h}"`);
const pxPerMm = 8;
const row = (zoom: (c: { w: number; h: number }) => number): string => `<div style="white-space:nowrap">${cells.map((c) => `<div style="display:inline-block;vertical-align:bottom;margin:6px"><div style="font:11px sans-serif;color:#888">${c.name}</div>${fit(c.svg, Math.round(c.w * zoom(c)), Math.round(c.h * zoom(c)))}</div>`).join("")}</div>`;
const maxH = Math.max(...cells.map((c) => c.h));
const big = tall / maxH;
const html = `<html><body style="margin:8px;background:${paper}"><div style="font:bold 13px sans-serif;color:#888">${slug} / ${styleId} / 1:${scale} / ${tag} / ${view}</div>${row(() => big)}${big > pxPerMm * 1.3 ? row(() => pxPerMm) : ""}</body></html>`;
const width = Math.ceil(cells.reduce((n, c) => n + c.w * big + 14, 30));
const height = Math.ceil(tall + 60 + (big > pxPerMm * 1.3 ? maxH * pxPerMm + 40 : 0));
const out = join(HERE, "../🗑️generated/aquarell");
mkdirSync(out, { recursive: true });
const file = join(out, `c-${slug}-${scale}-${tag}${only === undefined ? "" : `-${only.join("-")}`}${styleId === "aquarell" ? "" : `-${styleId}`}${view === "light-solid" ? "" : `-${view}`}.html`);
writeFileSync(file, html);
const png = file.replace(/\.html$/u, ".png");
const chrome = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium"].find((c) => c !== undefined && existsSync(c))!;
spawnSync(chrome, ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--screenshot=${png}`, `--window-size=${Math.min(width, 2400)},${height}`, `file://${file}`], { stdio: "ignore" });
console.log(existsSync(png) ? png : "rasterising failed");
