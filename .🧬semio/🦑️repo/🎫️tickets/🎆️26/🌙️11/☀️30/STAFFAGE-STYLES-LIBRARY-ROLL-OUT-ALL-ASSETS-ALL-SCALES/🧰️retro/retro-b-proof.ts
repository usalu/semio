/** 🔎 Retro-b proof: validates one retro rendition (`validateRendition`: bones, swatches, ranges, 2D envelope, kernel volume validators, 3D envelope) and draws one contact PNG per scale through the real pipeline: the drawing in elevation, front and plan (light-solid), the line and the dark view, two axonometric views of the styled body, and the silhouettes of the posed body over the drawing with their edge deviation.
 *
 * Run: <bun> retro-b-proof.ts --asset <slug> [--scale 50,100,200,500] [--pose <id> | --clip <id> --t <s>] [--height 420]
 * Writes `🗑️generated/retro/b/<slug>-<scale>[-<pose|clip>].png`. Pens and swatches the scale rules ask for are added to the style in memory while the registry lacks them.
 * @see ../🎚️retro-scale-rules.md
 */
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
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
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slug = flags.get("asset")!;
const scales = (flags.get("scale") ?? "50,100,200,500").split(",");
const rowH = Number(flags.get("height") ?? 420);
const out = join(HERE, "..", "🗑️generated", "retro", "b");
mkdirSync(out, { recursive: true });

const root = DEFAULT_CATALOG_ROOT;
const loaded = (await loadCatalogFromFiles(root, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
const asset = loaded.asset;
const style = structuredClone((await loadStyles(root)).map((e: any) => e.style).find((s: any) => s.id === "retro"));
const PENS: Record<string, unknown> = { "100": { body: 0.22, detail: 0.16, texture: 0.1, glazing: 0.1, ground: 0.3 }, "200": { body: 0.18, detail: 0.13, texture: 0.09, glazing: 0.09, ground: 0.25 }, "500": { body: 0.13, detail: 0.1, texture: 0.07, glazing: 0.07, ground: 0.18 } };
for (const [scale, pens] of Object.entries(PENS)) style.pens[scale] ??= pens;
const patched: string[] = [];
for (const [flat, twin] of [["teal-flat", "teal"], ["burnt-orange-flat", "burnt-orange"]] as const) if (style.swatches[flat] === undefined) { style.swatches[flat] = { ...style.swatches[twin], treated: false }; patched.push(flat); }
if (patched.length > 0) console.log(`registry lacks ${patched.join(", ")}: added in memory`);
const rendition = (await readRendition(loaded.categoryFolder, loaded.folder, "retro", root)).rendition;
const styling = { style, rendition };
const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
const tag = flags.has("clip") ? `-${flags.get("clip")}-${flags.get("t") ?? 0}` : flags.has("pose") ? `-${flags.get("pose")}` : "";

const issues = validateRendition(asset, style, rendition) as readonly { path: string; code: string; message: { en: string } }[];
console.log(`== ${slug} / retro: ${issues.length} issue(s)`);
for (const issue of issues.slice(0, 40)) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 220)}`);

type Soup = { vertices: Float64Array; indices: Uint32Array; part: Uint32Array; parts: { id: string; kind: string; role: string }[] };
const world = (s: Soup, i: number): [number, number, number] => [s.vertices[3 * i + 2]!, s.vertices[3 * i + 1]!, s.vertices[3 * i]!];
const AXES = { elevation: { px: 0, py: 1 }, front: { px: 2, py: 1 }, plan: { px: 0, py: 2 } } as const;
type View = keyof typeof AXES;
await loadAxonometric();
const chrome = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"].find((c) => c !== undefined && c !== "" && existsSync(c));
const esc = (s: string): string => s.replace(/&/gu, "&amp;").replace(/</gu, "&lt;");

for (const scale of scales) {
  const denominator = Number(scale);
  if (rendition.representations[scale] === undefined) { console.log(`1:${scale}: not drawn`); continue; }
  const selector = { kind: "scale", scale: { denominator } } as const;
  const state = evaluate(asset, query, selector, styling);
  const cells: { name: string; svg: string; w: number; h: number }[] = [];
  const draw = (name: string, view: string, viewpoint: string, extra: object = {}): void => {
    try {
      const scene = depict(state, { ...textlessDepictionOptions("retro", view, denominator, viewpoint), marginMm: 2, ...extra }, {});
      cells.push({ name, svg: writeSvg(scene), w: scene.widthMm, h: scene.heightMm });
    } catch (error) { console.log(`  1:${scale} ${name}: ERROR ${(error as Error).message.slice(0, 300)}`); }
  };
  for (const viewpoint of ["elevation", "front", "plan"]) draw(viewpoint, "light-solid", viewpoint);
  draw("line", "light-line", "elevation");
  draw("dark", "dark-solid", "front");
  draw("axo front-left", "light-solid", "axonometric", { axonometric: { kind: "free", azimuthDeg: -35, elevationDeg: 20 } });
  draw("axo back-right", "light-solid", "axonometric", { axonometric: { kind: "free", azimuthDeg: 145, elevationDeg: 25 } });

  const clone = structuredClone(asset);
  clone.volumes[scale] = { ...clone.volumes[scale], body: rendition.volumes[scale].body.map(({ swatch: _swatch, ...solid }: any) => solid), thermal: [], structure: [] };
  const posed = evaluate(clone, query, selector);
  const slots = new Slots();
  const mm = denominator / 1000;
  const frame = frameDataOf({ asset: clone, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(clone.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfacesAt(clone, denominator, "body")) } }, slots }, posed, {});
  const soup: Soup = poseSoup(clone, frame, slots.map, denominator, "body");
  const deviations: string[] = [];
  for (const view of ["elevation", "front", "plan"] as View[]) {
    const { px, py } = AXES[view];
    const k = 1200 / Math.max(asset.dimensions.heightM, 1);
    const tris: string[] = [];
    const sil = [Infinity, Infinity, -Infinity, -Infinity];
    for (let t = 0; t < soup.part.length; t++) {
      const part = soup.parts[soup.part[t]!]!;
      if (part.kind !== "solid" || part.role === "ground") continue;
      const pts = [0, 1, 2].map((c) => world(soup, soup.indices[3 * t + c]!)).map((v) => [v[px]!, v[py]!]);
      const area = (pts[1]![0]! - pts[0]![0]!) * (pts[2]![1]! - pts[0]![1]!) - (pts[2]![0]! - pts[0]![0]!) * (pts[1]![1]! - pts[0]![1]!);
      if (Math.abs(area) < 1e-12) continue;
      if (area < 0) pts.reverse();
      tris.push(pts.map((q) => `${(q[0]! * k).toFixed(1)} ${(-q[1]! * k).toFixed(1)}`).join("L"));
      for (const q of pts) { sil[0] = Math.min(sil[0]!, q[0]!); sil[1] = Math.min(sil[1]!, q[1]!); sil[2] = Math.max(sil[2]!, q[0]!); sil[3] = Math.max(sil[3]!, q[1]!); }
    }
    const shapes = (state.shapes[view] as any[]).filter((e) => e.shape.role !== "ground");
    const own = [Infinity, Infinity, -Infinity, -Infinity];
    for (const e of shapes) for (const ring of e.rings) for (const q of ring) { own[0] = Math.min(own[0]!, q.x); own[1] = Math.min(own[1]!, q.y); own[2] = Math.max(own[2]!, q.x); own[3] = Math.max(own[3]!, q.y); }
    const dev = Math.max(Math.abs(sil[0]! - own[0]!) / (own[2]! - own[0]!), Math.abs(sil[2]! - own[2]!) / (own[2]! - own[0]!), Math.abs(sil[1]! - own[1]!) / (own[3]! - own[1]!), Math.abs(sil[3]! - own[3]!) / (own[3]! - own[1]!));
    deviations.push(`${view} ${(dev * 100).toFixed(1)} %`);
    const x0 = Math.min(sil[0]!, own[0]!) * k - 10, y0 = -Math.max(sil[3]!, own[3]!) * k - 10, w = (Math.max(sil[2]!, own[2]!) - Math.min(sil[0]!, own[0]!)) * k + 20, h = (Math.max(sil[3]!, own[3]!) - Math.min(sil[1]!, own[1]!)) * k + 20;
    const d = (rings: readonly { x: number; y: number }[][], closed: boolean): string => rings.map((r) => "M" + r.map((q) => `${(q.x * k).toFixed(1)} ${(-q.y * k).toFixed(1)}`).join("L") + (closed ? "Z" : "")).join("");
    const ordered = [...shapes].sort((a, b) => a.shape.z - b.shape.z);
    const lines = ordered.map((e) => `<path d="${d(e.rings, e.closed && e.shape.filled)}" fill="${e.shape.filled ? style.swatches[e.shape.swatch]?.light ?? "#ccc" : "none"}" fill-opacity="0.55" stroke="#2d1e15" stroke-width="1.5"/>`).join("");
    cells.push({ name: `3D over 2D ${view} ${(dev * 100).toFixed(1)} %`, svg: `<svg xmlns="http://www.w3.org/2000/svg" width="${w.toFixed(0)}" height="${h.toFixed(0)}" viewBox="${x0.toFixed(0)} ${y0.toFixed(0)} ${w.toFixed(0)} ${h.toFixed(0)}"><rect x="${x0.toFixed(0)}" y="${y0.toFixed(0)}" width="100%" height="100%" fill="#fbf4e2"/>${lines}<path d="${tris.map((t) => `M${t}Z`).join("")}" fill="#ff00aa" fill-rule="nonzero" opacity="0.35"/></svg>`, w, h });
  }
  const g = rendition.representations[scale].geometry;
  console.log(`1:${scale}: shapes ${g.elevation.length}/${g.front.length}/${g.plan.length}, solids ${rendition.volumes[scale].body.length}, silhouette 3D vs 2D ${deviations.join(", ")}`);
  if (chrome === undefined) continue;
  const cell = (c: { name: string; svg: string; w: number; h: number }): string => `<div style="display:inline-block;margin:4px;vertical-align:top"><div style="font:12px sans-serif">${esc(c.name)}</div><div style="height:${rowH}px;width:${Math.round((c.w / c.h) * rowH)}px">${c.svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="100%" height="100%"`)}</div></div>`;
  const rows = [cells.slice(0, 5), cells.slice(5)];
  const html = `<html><body style="margin:8px;background:#888"><div style="font:bold 14px sans-serif">${esc(`${slug} / retro / 1:${scale}${tag}`)}</div>${rows.map((row) => `<div style="white-space:nowrap">${row.map(cell).join("")}</div>`).join("")}</body></html>`;
  const width = Math.max(...rows.map((row) => row.reduce((n, c) => n + Math.round((c.w / c.h) * rowH) + 8, 20)));
  const file = join(out, `${slug}-${scale}${tag}.html`);
  const png = join(out, `${slug}-${scale}${tag}.png`);
  writeFileSync(file, html);
  const r = spawnSync(chrome, ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--screenshot=${png}`, `--window-size=${width},${2 * (rowH + 26) + 40}`, `file://${file}`], { stdio: "ignore" });
  rmSync(file);
  console.log(r.status === 0 && existsSync(png) ? `  ${png}` : `  rasterising ${png} failed`);
}
