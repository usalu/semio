/** 🏡 Retro proof of one house at one scale per process: `proof.ts` with the silhouette taken like with like, because a house draws its terrain and water as `body` in 2D and models them as `ground` in 3D. Everything is vector (cells of 250 x 400 px, silhouette overlay 420 px on the longest side), nothing is rastered per metre.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> proof.ts --asset <slug> [--scale 100,200,500] [--pose <id> | --clip <id> --t <s>] [--tag <name>] [--no-png 1] [--html 1]` (`--html 1` writes the page only; rasterise it in a second, separate process so the engine and the browser never share one grant)
 * Writes `../🗑️generated/retro/<tag>/<slug>[-<pose|clip>].png`. Pens and flat swatches the registry does not have yet are added in memory exactly as `../🎚️retro-scale-rules.md` requests them (printed as `registry: patched …`).
 */
import { appendFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateRendition, boxDeviation } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { Slots, frameDataOf } = await load("🔨️modules/🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🔨️modules/🧊️volume/🎨️looks/🟦️.ts");
const { restBounds, boundsDeviation } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");
const { longestArrowMm } = await load("🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slug = flags.get("asset");
if (slug === undefined) {
  console.error("usage: proof.ts --asset <slug> [--scale 100,200,500] [--pose <id> | --clip <id> --t <s>] [--tag <name>]\nAufruf: proof.ts --asset <Slug> [--scale 100,200,500] [--pose <id> | --clip <id> --t <s>] [--tag <Name>]");
  process.exit(2);
}
const PENS: Record<string, unknown> = {
  "100": { body: 0.22, detail: 0.16, texture: 0.1, glazing: 0.1, ground: 0.3 },
  "200": { body: 0.18, detail: 0.13, texture: 0.09, glazing: 0.09, ground: 0.25 },
  "500": { body: 0.13, detail: 0.1, texture: 0.07, glazing: 0.07, ground: 0.18 },
};
const FLAT: Record<string, unknown> = {
  "teal-flat": { title: { en: "Teal, solid", de: "Petrol, Vollton" }, light: "#1c8582", dark: "#2e9f9a", treated: false },
  "burnt-orange-flat": { title: { en: "Burnt orange, solid", de: "Gebranntorange, Vollton" }, light: "#cb5422", dark: "#dd6a36", treated: false },
};
const root = DEFAULT_CATALOG_ROOT;
const loaded = (await loadCatalogFromFiles(root, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
if (loaded === undefined) throw new Error(`unknown asset "${slug}" / unbekanntes Asset "${slug}"`);
const registry = (await loadStyles(root)).map((e: any) => e.style).find((s: any) => s.id === "retro");
const patched: string[] = [];
const style = structuredClone(registry);
for (const [scale, pens] of Object.entries(PENS)) if (style.pens[scale] === undefined) { style.pens[scale] = pens; patched.push(`pens ${scale}`); }
for (const [id, swatch] of Object.entries(FLAT)) if (style.swatches[id] === undefined) { style.swatches[id] = swatch; patched.push(id); }
console.log(patched.length === 0 ? "registry: complete" : `registry: patched in memory (${patched.join(", ")})`);
const document = await readRendition(loaded.categoryFolder, loaded.folder, "retro", root);
if (document === null) throw new Error(`no retro rendition of "${slug}" / keine Retro-Wiedergabe von "${slug}"`);
const rendition = document.rendition;
const asset = loaded.asset;
const scales = (flags.get("scale") ?? [...new Set([...Object.keys(rendition.representations), ...Object.keys(rendition.volumes ?? {})])].join(",")).split(",").filter((s) => rendition.representations[s] !== undefined || rendition.volumes?.[s] !== undefined);
const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
const moment = query.kind === "pose" ? query.pose : `${query.clip}@${query.timeS}s`;
const styling = { style, rendition };
const all = validateRendition(asset, style, rendition) as readonly { path: string; code: string; message: { en: string } }[];
await loadAxonometric();

type Soup = { vertices: Float64Array; indices: Uint32Array; part: Uint32Array; parts: { id: string; kind: string; role: string }[] };
const AXES = { elevation: { px: 0, py: 1 }, front: { px: 2, py: 1 }, plan: { px: 0, py: 2 } } as const;
type View = keyof typeof AXES;
const esc = (s: string): string => s.replace(/&/gu, "&amp;").replace(/</gu, "&lt;");
const fit = (svg: string): string => svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="100%" height="100%"`);
const H = Number(flags.get("height") ?? 250);
const W = Number(flags.get("cell-width") ?? 400);
const cell = (name: string, svg: string, w: number, h: number, zoom?: number): string => {
  const k = zoom ?? Math.min(H / h, W / w);
  return `<div style="display:inline-block;margin:3px;vertical-align:top"><div style="font:11px sans-serif;width:${Math.max(40, Math.round(w * k))}px;overflow:hidden;white-space:nowrap">${esc(name)}</div><div style="height:${Math.max(8, Math.round(h * k))}px;width:${Math.max(8, Math.round(w * k))}px;outline:1px solid #ddd">${fit(svg)}</div></div>`;
};
const blocks: string[] = [];
const raw: Record<string, { svg: string; w: number; h: number }> = {};
let failed = 0;

for (const scale of scales) {
  const denominator = Number(scale);
  const selector = { kind: "scale", scale: { denominator } } as const;
  const issues = all.filter((i) => i.path.split(".")[1] === scale || !/^(representations|volumes)\./u.test(i.path));
  const drawn = rendition.representations[scale] !== undefined;
  const geometry = drawn ? rendition.representations[scale].geometry : { elevation: [], front: [], plan: [] };
  const body = rendition.volumes?.[scale]?.body ?? [];
  console.log(`== ${slug} 1:${scale} ${moment}: shapes ${geometry.elevation.length}/${geometry.front.length}/${geometry.plan.length}, solids ${body.length}, issues ${issues.length}`);
  for (const issue of issues.slice(0, 14)) console.log(`  ✗ ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 260)}`);
  if (issues.length > 0) failed += 1;
  if (issues.some((i) => /bone-unknown|range-invalid|view-empty|swatch-unknown/u.test(i.code))) continue;
  if (!drawn) {
    const bounds = restBounds(asset, body, denominator);
    const deviation = boundsDeviation(bounds, restBounds(asset, asset.volumes[scale].body, denominator)) as number[];
    console.log(`  no 2D drawing at this scale (the asset draws none): validators only. 3D envelope (rest): left ${(deviation[0]! * 100).toFixed(1)} % | up ${(deviation[1]! * 100).toFixed(1)} % | ahead ${(deviation[2]! * 100).toFixed(1)} %`);
    continue;
  }
  const state = evaluate(asset, query, selector, styling);
  const real = evaluate(asset, query, selector);
  const box = (list: any[]): { x0: number; x1: number; y0: number; y1: number } => {
    const points = list.filter((e) => e.shape.role !== "ground").flatMap((e) => e.rings.flat());
    return { x0: Math.min(...points.map((p: any) => p.x)), x1: Math.max(...points.map((p: any) => p.x)), y0: Math.min(...points.map((p: any) => p.y)), y1: Math.max(...points.map((p: any) => p.y)) };
  };
  const flat = (["elevation", "front", "plan"] as View[]).map((view) => `${view} ${(boxDeviation(box(state.shapes[view]), box(real.shapes[view])) * 100).toFixed(1)} %`);
  console.log(`  2D envelope (this pose): ${flat.join(" | ")}`);
  const cells: string[] = [];
  const second: string[] = [];
  for (const mode of ["light-solid", "light-line"])
    for (const viewpoint of ["elevation", "front", "plan"]) {
      const scene = depict(state, { ...textlessDepictionOptions("retro", mode, denominator, viewpoint), marginMm: 1.5 });
      const svg = writeSvg(scene);
      cells.push(cell(`${viewpoint} ${mode.slice(6)}`, svg, scene.widthMm, scene.heightMm));
      if (mode === "light-solid") raw[viewpoint] = { svg, w: scene.widthMm, h: scene.heightMm };
      if (mode === "light-solid" && viewpoint === "elevation") second.push(cell("print x3", svg, scene.widthMm, scene.heightMm, Math.min(3.78 * 3, H / scene.heightMm)));
      if (flags.get("memory") !== undefined) console.log(`  memory after ${viewpoint} ${mode}: rss ${(process.memoryUsage().rss / 1048576).toFixed(0)} MB, svg ${(svg.length / 1048576).toFixed(1)} MB`);
    }
  if (body.length > 0 && !issues.some((i) => i.path.startsWith(`volumes.${scale}.body[`))) {
    const bounds = restBounds(asset, body, denominator);
    const reference = restBounds(asset, asset.volumes[scale].body, denominator);
    const deviation = boundsDeviation(bounds, reference) as number[];
    console.log(`  3D envelope (rest): left ${(deviation[0]! * 100).toFixed(1)} % | up ${(deviation[1]! * 100).toFixed(1)} % | ahead ${(deviation[2]! * 100).toFixed(1)} %  styled ${JSON.stringify(bounds.min.map((v: number) => +v.toFixed(3)))}..${JSON.stringify(bounds.max.map((v: number) => +v.toFixed(3)))} real ${JSON.stringify(reference.min.map((v: number) => +v.toFixed(3)))}..${JSON.stringify(reference.max.map((v: number) => +v.toFixed(3)))}`);
    for (const [name, azimuthDeg, elevationDeg] of [["axo front-left", -35, 20], ["axo back-right top", 140, 40]] as const) {
      const scene = depict(state, { ...textlessDepictionOptions("retro", "light-solid", denominator, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg }, marginMm: 2 }, {});
      const svg = writeSvg(scene);
      second.push(cell(name, svg, scene.widthMm, scene.heightMm));
      raw[raw.axonometric === undefined ? "axonometric" : "axonometric-back"] = { svg, w: scene.widthMm, h: scene.heightMm };
    }
    const clone = structuredClone(asset);
    clone.volumes[scale] = { ...clone.volumes[scale], body: body.map(({ swatch: _swatch, ...solid }: any) => solid), thermal: [], structure: [] };
    const slots = new Slots();
    const mm = denominator / 1000;
    const frame = frameDataOf({ asset: clone, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(clone.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfacesAt(clone, denominator, "body")) } }, slots }, state, {});
    const soup: Soup = poseSoup(clone, frame, slots.map, denominator, "body");
    const world = (i: number): [number, number, number] => [soup.vertices[3 * i + 2]!, soup.vertices[3 * i + 1]!, soup.vertices[3 * i]!];
    const longest = Math.max(asset.dimensions.heightM, asset.dimensions.widthM, asset.dimensions.depthM);
    const k = 420 / longest;
    const worst: string[] = [];
    const site: string[] = [];
    const groundIds = new Set<string>(body.filter((solid: any) => solid.role === "ground").map((solid: any) => solid.id));
    for (const view of ["elevation", "front", "plan"] as View[]) {
      const { px, py } = AXES[view];
      const drawnShapes = (state.shapes[view] as any[]).filter((e) => e.shape.role !== "ground");
      const shapes = drawnShapes.filter((e) => !groundIds.has(e.shape.id) && e.shape.role !== "texture");
      const triangles: number[][] = [];
      const lo = [Infinity, Infinity], hi = [-Infinity, -Infinity];
      const siteLo = [Infinity, Infinity], siteHi = [-Infinity, -Infinity];
      for (let t = 0; t < soup.part.length; t++) {
        const part = soup.parts[soup.part[t]!]!;
        if (part.kind !== "solid") continue;
        const points = [0, 1, 2].map((c) => world(soup.indices[3 * t + c]!)).map((v) => [v[px]!, v[py]!]);
        for (const q of points) for (const a of [0, 1]) { siteLo[a] = Math.min(siteLo[a]!, q[a]!); siteHi[a] = Math.max(siteHi[a]!, q[a]!); }
        if (part.role === "ground") continue;
        const area = (points[1]![0]! - points[0]![0]!) * (points[2]![1]! - points[0]![1]!) - (points[2]![0]! - points[0]![0]!) * (points[1]![1]! - points[0]![1]!);
        if (Math.abs(area) < 1e-12) continue;
        if (area < 0) points.reverse();
        triangles.push(points.flat());
        for (const q of points) for (const a of [0, 1]) { lo[a] = Math.min(lo[a]!, q[a]!); hi[a] = Math.max(hi[a]!, q[a]!); }
      }
      const two = box(shapes);
      const deviationOf = boxDeviation({ x0: lo[0]!, x1: hi[0]!, y0: lo[1]!, y1: hi[1]! }, two) as number;
      worst.push(`${view} ${(deviationOf * 100).toFixed(1)} %${deviationOf > 0.05 ? " !" : ""}`);
      const drawn = (state.shapes[view] as any[]).filter((e) => e.shape.role !== "texture").flatMap((e) => e.rings.flat());
      const siteOf = boxDeviation({ x0: siteLo[0]!, x1: siteHi[0]!, y0: siteLo[1]!, y1: siteHi[1]! }, { x0: Math.min(...drawn.map((q: any) => q.x)), x1: Math.max(...drawn.map((q: any) => q.x)), y0: Math.min(...drawn.map((q: any) => q.y)), y1: Math.max(...drawn.map((q: any) => q.y)) }) as number;
      site.push(`${view} ${(siteOf * 100).toFixed(1)} %${siteOf > 0.05 ? " !" : ""}`);
      const x0 = Math.min(lo[0]!, two.x0), x1 = Math.max(hi[0]!, two.x1), y0 = Math.min(lo[1]!, two.y0), y1 = Math.max(hi[1]!, two.y1);
      const pad = 8, w = (x1 - x0) * k + 2 * pad, h = (y1 - y0) * k + 2 * pad;
      const at = (x: number, y: number): string => `${(pad + (x - x0) * k).toFixed(1)} ${(pad + (y1 - y) * k).toFixed(1)}`;
      const swatches = new Map<string, string>(geometry[view].map((s: any) => [s.id, s.swatch]));
      const path = (e: any): string => e.rings.map((ring: any[]) => "M" + ring.map((q) => at(q.x, q.y)).join("L") + (e.closed ? "Z" : "")).join("");
      const ordered = [...drawnShapes].sort((a, b) => a.shape.z - b.shape.z);
      const fills = ordered.map((e) => `<path d="${path(e)}" fill="${e.closed && e.shape.filled ? style.swatches[swatches.get(e.shape.id)!].light : "none"}" fill-rule="evenodd" stroke="${style.ink.light}" stroke-width="0.6"/>`).join("");
      const mask = `<path d="${triangles.map((t) => `M${at(t[0]!, t[1]!)}L${at(t[2]!, t[3]!)}L${at(t[4]!, t[5]!)}Z`).join("")}" fill="#ff00aa" fill-rule="nonzero" opacity="0.42"/>`;
      second.push(cell(`3D on 2D ${view} ${(deviationOf * 100).toFixed(1)} %`, `<svg xmlns="http://www.w3.org/2000/svg" width="${w.toFixed(0)}" height="${h.toFixed(0)}" viewBox="0 0 ${w.toFixed(0)} ${h.toFixed(0)}"><rect width="100%" height="100%" fill="${style.paper.light}"/>${fills}${mask}</svg>`, w, h));
    }
    console.log(`  silhouette site (terrain and water on both sides, limit 5 %): ${site.join(" | ")}`);
    console.log(`  silhouette 3D against 2D, like with like (terrain and water, which are ground in 3D, and flat print marks left out on both sides; ${groundIds.size} parts): ${worst.join(" | ")}`);
  }
  blocks.push(`<div style="font:bold 13px sans-serif;margin-top:6px">${esc(`${slug} retro 1:${scale} ${moment}: shapes ${geometry.elevation.length}/${geometry.front.length}/${geometry.plan.length}, solids ${body.length}, issues ${issues.length}`)}</div><div style="white-space:nowrap">${cells.join("")}</div><div style="white-space:nowrap">${second.join("")}</div>`);
}

if (!flags.has("no-png") && blocks.length > 0 && !(flags.has("html") && (flags.has("pose") || flags.has("clip")) && !flags.has("picture"))) {
  const out = join(HERE, "..", "🗑️generated", "retro", flags.get("tag") ?? "retro-a");
  mkdirSync(out, { recursive: true });
  const stem = join(out, `${slug}${flags.has("pose") || flags.has("clip") ? `-${moment.replace(/[^a-z0-9-]/giu, "-")}` : ""}`);
  const chrome = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"].find((c) => c !== undefined && c !== "" && existsSync(c));
  if (chrome === undefined) throw new Error("no Chrome found, set CHROME / kein Chrome gefunden, CHROME setzen");
  const tall = blocks.length * (2 * (H + 22) + 26) + 16;
  if (flags.has("html") && !flags.has("pose") && !flags.has("clip")) {
    writeFileSync(`${stem}.cells.json`, "{");
    Object.keys(raw).forEach((key, i) => { appendFileSync(`${stem}.cells.json`, `${i === 0 ? "" : ","}${JSON.stringify(key)}:${JSON.stringify(raw[key])}`); delete raw[key]; });
    appendFileSync(`${stem}.cells.json`, "}");
  }
  writeFileSync(`${stem}.html`, `<html><body style="margin:6px;background:#fff">`);
  while (blocks.length > 0) appendFileSync(`${stem}.html`, blocks.shift()!);
  appendFileSync(`${stem}.html`, "</body></html>");
  const width = Number(flags.get("width") ?? 1900);
  if (flags.has("html")) {
    console.log(`page ${stem}.html ${width} ${tall}`);
    process.exit(failed === 0 ? 0 : 1);
  }
  spawnSync(chrome, ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--screenshot=${stem}.png`, `--window-size=${width},${tall}`, `file://${stem}.html`], { stdio: "ignore" });
  rmSync(`${stem}.html`);
  console.log(existsSync(`${stem}.png`) ? `written ${stem}.png` : "rasterising failed / Rastern fehlgeschlagen");
}
process.exit(failed === 0 ? 0 : 1);
