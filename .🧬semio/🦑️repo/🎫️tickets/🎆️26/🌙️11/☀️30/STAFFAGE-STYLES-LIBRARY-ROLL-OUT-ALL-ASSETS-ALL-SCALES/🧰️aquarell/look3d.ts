/** 🔭️ The styled 3D body of one aquarell rendition at one scale (`rendition.volumes[<scale>].body`): the shared preview of the approval ticket (`🧰️styled-model-preview.ts`) with a `--scale` flag and the proposed pens patched in.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> look3d.ts --asset <slug> --scale 100 [--pose <id> | --clip <id> --t <s>] [--px-per-mm 8]`
 * Writes `../🗑️generated/aquarell/3d/<slug>-<scale>-contact.png` (four axonometric cameras and the three silhouettes of the posed solids over the 2D drawing of the same scale) and prints the kernel volume validators, the 3D envelope against the realistic body of the same scale and the silhouette deviation per view.
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));

const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { volumeIssues } = await load("🔨️modules/🗂️catalog/🧊️volume/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { BANDS, shaded } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🟦️.ts");
const { toneColour } = await load("🔨️modules/🎨️depiction/🖍️palette/🟦️.ts");
const { Slots, frameDataOf } = await load("🔨️modules/🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🔨️modules/🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slug = flags.get("asset");
const styleId = "aquarell";
const SCALE = flags.get("scale") ?? "100";
const DEN = Number(SCALE);
if (slug === undefined) {
  console.error("usage: styled-model-preview.ts --asset <slug> --style <style> [--pose <id> | --clip <id> --t <s>] [--px-per-mm 8] [--out <dir>]\nAufruf: styled-model-preview.ts --asset <Slug> --style <Stil> [--pose <id> | --clip <id> --t <s>] [--px-per-mm 8] [--out <Ordner>]");
  process.exit(2);
}
const pxPerMm = Number(flags.get("px-per-mm") ?? 8) * DEN / 50;
const out = join(flags.get("out") !== undefined ? resolve(flags.get("out")!) : join(HERE, "..", "🗑️generated", "aquarell"), "3d");
mkdirSync(out, { recursive: true });

const root = DEFAULT_CATALOG_ROOT;
const loaded = (await loadCatalogFromFiles(root, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
if (loaded === undefined) throw new Error(`unknown asset "${slug}" / unbekanntes Asset "${slug}"`);
const style = structuredClone((await loadStyles(root)).map((e: any) => e.style).find((s: any) => s.id === styleId));
for (const [scale, pens] of Object.entries({ "100": { body: 0.18, detail: 0.13, texture: 0.1, glazing: 0.1, ground: 0.13 }, "200": { body: 0.15, detail: 0.1, texture: 0.1, glazing: 0.1, ground: 0.13 }, "500": { body: 0.13, detail: 0.1, texture: 0.1, glazing: 0.1, ground: 0.1 } })) style.pens[scale] ??= pens;
if (style === undefined || style.rendition !== "file") throw new Error(`"${styleId}" is no file style / "${styleId}" ist kein Dateistil`);
const document = flags.has("rendition") ? JSON.parse(readFileSync(resolve(flags.get("rendition")!), "utf8")) : await readRendition(loaded.categoryFolder, loaded.folder, styleId, root);
if (document === null) throw new Error(`no rendition file of "${slug}" in "${styleId}" / keine Wiedergabedatei von "${slug}" in "${styleId}"`);
const rendition = document.rendition;
const volume = (rendition as any).volumes?.[SCALE];
if (volume === undefined) throw new Error(`rendition has no volumes of this scale yet / die Wiedergabe hat noch kein Volumen dieses Massstabs`);

const asset = loaded.asset;
const swatchOfSolid = new Map<string, string>(volume.body.map((s: any) => [s.id, s.swatch]));
const colourOf = (swatch: string): string => {
  const entry = style.swatches[swatch];
  if (entry === undefined) throw new Error(`unknown swatch "${swatch}" of "${styleId}" / unbekannte Farbfläche "${swatch}"`);
  return entry.light;
};
const clone = structuredClone(asset);
clone.representations[SCALE].geometry = rendition.representations[SCALE].geometry; // the realistic drawing may hold `body` shapes that name realistic solids, which the styled body does not have
clone.volumes[SCALE] = { ...clone.volumes[SCALE], body: volume.body.map(({ swatch: _swatch, ...solid }: any) => solid), thermal: [], structure: [] };

const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
const selector = { kind: "scale", scale: { denominator: DEN } } as const;
const styling = { style, rendition };
const stateOf = (a: any, q: any, s?: any): any => evaluate(a, q, selector, s);
const restOf = (a: any): any => { const c = structuredClone(a); c.poses.push({ ...structuredClone(c.poses[0]), id: "rest-preview", bones: {}, ground: undefined, contacts: undefined }); return stateOf(c, { kind: "pose", pose: "rest-preview" }); };

console.log(`== ${slug} / ${styleId} / ${query.kind === "pose" ? query.pose : `${query.clip}@${query.timeS}s`} ==`);
const issues = (volumeIssues(clone) as readonly { path: string; code: string; message: { en: string; de: string } }[]).filter((i) => !(i.code === "volume-empty" && /\.(thermal|structure)$/u.test(i.path)));
console.log(issues.length === 0 ? "volume validators: ok" : `volume validators: ${issues.length} issue(s)`);
for (const issue of issues) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en}`);
for (const solid of volume.body) if (style.swatches[solid.swatch] === undefined) console.log(`  style-swatch-unknown ${solid.id}: ${solid.swatch}`);
const verdict = (validateRendition(asset, style, rendition) as readonly { path: string; code: string; message: { en: string; de: string } }[]).filter((i) => i.path.startsWith(`volumes.${SCALE}`));
console.log(verdict.length === 0 ? "style validators (volumes): ok" : `style validators (volumes): ${verdict.length} issue(s)`);
for (const issue of verdict) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en}`);

type Soup = { vertices: Float64Array; indices: Uint32Array; part: Uint32Array; parts: { id: string; kind: string; role: string }[] };
function soupOf(a: any, state: any): Soup {
  const slots = new Slots();
  const mm = DEN / 1000;
  const surfaces = surfacesAt(a, DEN, "body");
  const frame = frameDataOf({ asset: a, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(a.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfaces) } }, slots }, state, {});
  return poseSoup(a, frame, slots.map, DEN, "body");
}
type Box = [number, number, number, number, number, number];
const world = (s: Soup, i: number): [number, number, number] => [s.vertices[3 * i + 2]!, s.vertices[3 * i + 1]!, s.vertices[3 * i]!];
function boxOf(s: Soup): Box {
  const b: Box = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
  for (let t = 0; t < s.part.length; t++) {
    const p = s.parts[s.part[t]!]!;
    if (p.kind !== "solid" || p.role === "ground") continue;
    for (let c = 0; c < 3; c++) {
      const v = world(s, s.indices[3 * t + c]!);
      for (let a = 0; a < 3; a++) { b[a] = Math.min(b[a]!, v[a]!); b[a + 3] = Math.max(b[a + 3]!, v[a]!); }
    }
  }
  return b;
}
function envelope(label: string, styled: Box, real: Box): void {
  const names = ["x (ahead)", "y (up)", "z (left)"];
  const parts = names.map((n, a) => {
    const rl = real[a + 3]! - real[a]!;
    const d = Math.max(Math.abs(styled[a]! - real[a]!), Math.abs(styled[a + 3]! - real[a + 3]!)) / rl;
    return `${n} ${styled[a]!.toFixed(3)}..${styled[a + 3]!.toFixed(3)} (real ${real[a]!.toFixed(3)}..${real[a + 3]!.toFixed(3)}) dev ${(d * 100).toFixed(1)} %${d > style.envelope.tolerance ? " ENVELOPE!" : ""}`;
  });
  console.log(`3D envelope ${label}: ${parts.join(" | ")}`);
}

const state = stateOf(clone, query);
const realState = stateOf(asset, query);
const styled2d = stateOf(clone, query, styling);
const styledSoup = soupOf(clone, state);
envelope("pose", boxOf(styledSoup), boxOf(soupOf(asset, realState)));
const restClone = restOf(clone);
envelope("rest", boxOf(soupOf(clone, restClone)), boxOf(soupOf(asset, restOf(asset))));

const esc = (s: string): string => s.replace(/&/gu, "&amp;").replace(/</gu, "&lt;");
const hex = (c: string): number[] => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
const pixels = (svg: string, w: number, h: number): { w: number; h: number } => ({ w: Math.ceil(w), h: Math.ceil(h) });
void pixels;

const AXES = { elevation: { px: 0, py: 1 }, front: { px: 2, py: 1 }, plan: { px: 0, py: 2 } } as const;
type View = keyof typeof AXES;
const swatchOf2d = (view: View): Map<string, string> => new Map(rendition.representations[SCALE].geometry[view].map((s: any) => [s.id, s.swatch]));

function silhouette(view: View): { svg: string; wPx: number; hPx: number; deviation: number } {
  const k = (1000 / DEN) * pxPerMm;
  const { px, py } = AXES[view];
  const shapes = (styled2d.shapes[view] as any[]).filter((e) => e.shape.role !== "ground");
  const tris: number[][] = [];
  let lo = [Infinity, Infinity], hi = [-Infinity, -Infinity];
  for (let t = 0; t < styledSoup.part.length; t++) {
    const p = styledSoup.parts[styledSoup.part[t]!]!;
    if (p.kind !== "solid" || p.role === "ground") continue;
    const pts = [0, 1, 2].map((c) => world(styledSoup, styledSoup.indices[3 * t + c]!)).map((v) => [v[px]! * k, -v[py]! * k]);
    const area = (pts[1]![0]! - pts[0]![0]!) * (pts[2]![1]! - pts[0]![1]!) - (pts[2]![0]! - pts[0]![0]!) * (pts[1]![1]! - pts[0]![1]!);
    if (Math.abs(area) < 1e-9) continue;
    if (area < 0) pts.reverse();
    tris.push(pts.flat());
    for (const q of pts) { lo = [Math.min(lo[0]!, q[0]!), Math.min(lo[1]!, q[1]!)]; hi = [Math.max(hi[0]!, q[0]!), Math.max(hi[1]!, q[1]!)]; }
  }
  let blo = [...lo], bhi = [...hi];
  const own = [Infinity, Infinity, -Infinity, -Infinity];
  for (const e of shapes) for (const ring of e.rings) for (const q of ring) {
    const x = q.x * k, y = -q.y * k;
    own[0] = Math.min(own[0]!, x); own[1] = Math.min(own[1]!, y); own[2] = Math.max(own[2]!, x); own[3] = Math.max(own[3]!, y);
  }
  blo = [Math.min(blo[0]!, own[0]!), Math.min(blo[1]!, own[1]!)];
  bhi = [Math.max(bhi[0]!, own[2]!), Math.max(bhi[1]!, own[3]!)];
  const pad = 14;
  const ox = pad - blo[0]!, oy = pad - blo[1]!;
  const wPx = bhi[0]! - blo[0]! + 2 * pad, hPx = bhi[1]! - blo[1]! + 2 * pad + 18;
  const swatches = swatchOf2d(view);
  const d = (rings: readonly { x: number; y: number }[][], closed: boolean): string => rings.map((r) => "M" + r.map((q) => `${(ox + q.x * k).toFixed(1)} ${(oy - q.y * k).toFixed(1)}`).join("L") + (closed ? "Z" : "")).join("");
  const ordered = [...shapes].sort((a, b) => a.shape.z - b.shape.z);
  const fills = ordered.map((e) => `<path d="${d(e.rings, e.closed && e.shape.filled)}" fill="${e.shape.filled ? colourOf(swatches.get(e.shape.id) ?? Object.keys(style.swatches)[0]) : "none"}" fill-rule="evenodd"/>`).join("");
  const lines = ordered.map((e) => `<path d="${d(e.rings, e.closed && e.shape.filled)}" fill="none" stroke="${style.ink.light}" stroke-width="1" stroke-linejoin="round"/>`).join("");
  const mask = `<path d="${tris.map((t) => `M${(ox + t[0]!).toFixed(1)} ${(oy + t[1]!).toFixed(1)}L${(ox + t[2]!).toFixed(1)} ${(oy + t[3]!).toFixed(1)}L${(ox + t[4]!).toFixed(1)} ${(oy + t[5]!).toFixed(1)}Z`).join("")}" fill="#ff00aa" fill-rule="nonzero" opacity="0.4"/>`;
  const real = (realState.shapes[view] as any[]).filter((e) => e.shape.role !== "ground");
  const ext = (list: any[]): number[] => { const b = [Infinity, Infinity, -Infinity, -Infinity]; for (const e of list) for (const r of e.rings) for (const q of r) { b[0] = Math.min(b[0]!, q.x); b[1] = Math.min(b[1]!, q.y); b[2] = Math.max(b[2]!, q.x); b[3] = Math.max(b[3]!, q.y); } return b; };
  const sil = [(lo[0]! / k), -(hi[1]! / k), (hi[0]! / k), -(lo[1]! / k)];
  const two = ext(shapes), rb = ext(real);
  const dev = (a: number[], b: number[]): number => Math.max(Math.abs(a[0]! - b[0]!) / (b[2]! - b[0]!), Math.abs(a[2]! - b[2]!) / (b[2]! - b[0]!), Math.abs(a[1]! - b[1]!) / (b[3]! - b[1]!), Math.abs(a[3]! - b[3]!) / (b[3]! - b[1]!));
  const vs2d = dev(sil, two), vsReal = dev(sil, rb);
  // Like with like for assets with terrain (terrain is `body` in the 2D drawing, `ground` in the model): once with terrain and water on both sides, once with them left out on both sides (`--terrain` id prefixes of the rendition's terrain shapes).
  const all = [Infinity, Infinity, -Infinity, -Infinity];
  for (let t = 0; t < styledSoup.part.length; t++) {
    if (styledSoup.parts[styledSoup.part[t]!]!.kind !== "solid") continue;
    for (let c = 0; c < 3; c++) { const v = world(styledSoup, styledSoup.indices[3 * t + c]!); all[0] = Math.min(all[0]!, v[px]!); all[1] = Math.min(all[1]!, v[py]!); all[2] = Math.max(all[2]!, v[px]!); all[3] = Math.max(all[3]!, v[py]!); }
  }
  const prefixes = (flags.get("terrain") ?? "").split(",").filter(Boolean);
  const proper = shapes.filter((e) => !prefixes.some((prefix) => String(e.shape.id).startsWith(prefix)));
  console.log(`like with like ${view}: site (terrain on both sides) 3D vs 2D rendition ${(dev(all, two) * 100).toFixed(1)} % | 3D vs realistic 2D ${(dev(all, rb) * 100).toFixed(1)} %` + (prefixes.length > 0 && proper.length > 0 ? ` | house (terrain on neither side) 3D vs 2D rendition ${(dev(sil, ext(proper)) * 100).toFixed(1)} %` : ""));
  console.log(`silhouette ${view}: 3D vs 2D rendition edge deviation ${(vs2d * 100).toFixed(1)} % | 3D vs realistic 2D ${(vsReal * 100).toFixed(1)} %${vsReal > style.envelope.tolerance ? " ENVELOPE!" : ""}`);
  const label = `<text x="8" y="${(hPx - 6).toFixed(0)}" font-family="sans-serif" font-size="13" fill="#333">${esc(view)}: 3D vs 2D ${(vs2d * 100).toFixed(1)} % | 3D vs real ${(vsReal * 100).toFixed(1)} %</text>`;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${wPx.toFixed(0)}" height="${hPx.toFixed(0)}" viewBox="0 0 ${wPx.toFixed(0)} ${hPx.toFixed(0)}"><rect width="100%" height="100%" fill="${style.paper.light}"/>${fills}${mask}${lines}${label}</svg>`;
  return { svg, wPx, hPx, deviation: vs2d };
}

const CAMERAS = { "axo-front-left": [-35, 20], "axo-front-right": [35, 20], "axo-back-left": [-145, 20], "axo-top": [35, 70] } as const;
await loadAxonometric();
const tonesOf = new Map<string, number>(clone.volumes[SCALE].body.map((s: any) => [s.id, s.tone]));
function axonometric(name: keyof typeof CAMERAS): { svg: string; wPx: number; hPx: number } {
  const [azimuthDeg, elevationDeg] = CAMERAS[name];
  const options = { ...textlessDepictionOptions("realistic", "light-solid", DEN, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg }, marginMm: 4 };
  const scene = depict(state, options, {});
  const painted = (fill: { color: string }, solidId: string): string => {
    const tone = tonesOf.get(solidId);
    const swatch = swatchOfSolid.get(solidId);
    if (tone === undefined || swatch === undefined) return fill.color;
    const base = toneColour("light", tone);
    for (let band = 0; band < BANDS; band++) if (shaded(base, band) === fill.color) return shaded(colourOf(swatch), band);
    return colourOf(swatch);
  };
  const recoloured = {
    ...scene,
    background: style.paper.light,
    layers: scene.layers.map((layer: any) => ({
      ...layer,
      items: layer.items.map((item: any) => {
        if (item.kind !== "path") return item;
        const m = /^shape:(.+?)(?::band-\d)?$/u.exec(item.id);
        if (m !== null && item.fill !== undefined) {
          const color = painted(item.fill, m[1]!);
          return { ...item, fill: { ...item.fill, color }, ...(item.stroke === undefined ? {} : { stroke: { ...item.stroke, color } }) };
        }
        return item.stroke === undefined ? item : { ...item, stroke: { ...item.stroke, color: style.ink.light } };
      }),
    })),
  };
  return { svg: writeSvg(recoloured), wPx: scene.widthMm * pxPerMm, hPx: scene.heightMm * pxPerMm };
}

const CHROME_CANDIDATES = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe", "C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe"].filter((c): c is string => c !== undefined && c !== "");
const chrome = CHROME_CANDIDATES.find((c) => existsSync(c));
if (chrome === undefined) throw new Error("no Chrome found, set CHROME / kein Chrome gefunden, CHROME setzen");
function raster(html: string, png: string, w: number, h: number): void {
  const file = png.replace(/\.png$/u, ".html");
  writeFileSync(file, html);
  const r = spawnSync(chrome!, ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--screenshot=${png}`, `--window-size=${Math.ceil(w)},${Math.ceil(h)}`, pathToUrl(file)], { stdio: "ignore" });
  if (r.status !== 0 || !existsSync(png)) throw new Error(`rasterising ${png} failed / Rastern von ${png} fehlgeschlagen`);
}
const pathToUrl = (p: string): string => `file://${p.startsWith("/") ? "" : "/"}${p.split("\\").join("/")}`;
const page = (svg: string, w: number, h: number): string => `<html><body style="margin:0;background:#fff"><div style="width:${Math.ceil(w)}px;height:${Math.ceil(h)}px">${svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="${Math.ceil(w)}" height="${Math.ceil(h)}"`)}</div></body></html>`;

const cells: { name: string; svg: string; w: number; h: number }[] = [];
for (const name of Object.keys(CAMERAS) as (keyof typeof CAMERAS)[]) {
  const a = axonometric(name);
  const svg = a.svg;
  writeFileSync(join(out, `${slug}-${SCALE}-${name}.svg`), svg);
  raster(page(svg, a.wPx, a.hPx), join(out, `${slug}-${SCALE}-${name}.png`), a.wPx, a.hPx);
  cells.push({ name, svg, w: a.wPx, h: a.hPx });
}
for (const view of ["elevation", "front", "plan"] as View[]) {
  const s = silhouette(view);
  writeFileSync(join(out, `${slug}-${SCALE}-silhouette-${view}.svg`), s.svg);
  raster(page(s.svg, s.wPx, s.hPx), join(out, `${slug}-${SCALE}-silhouette-${view}.png`), s.wPx, s.hPx);
  cells.push({ name: `silhouette-${view}`, svg: s.svg, w: s.wPx, h: s.hPx });
}
const rowH = 340;
const cell = (c: { name: string; svg: string; w: number; h: number }): string => `<div style="display:inline-block;margin:4px;vertical-align:top"><div style="font:12px sans-serif">${esc(c.name)}</div><div style="height:${rowH}px;width:${Math.round((c.w / c.h) * rowH)}px">${c.svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="100%" height="100%"`)}</div></div>`;
const contactHtml = `<html><body style="margin:8px;background:#fff"><div style="font:bold 14px sans-serif">${esc(`${slug} / ${styleId} / ${query.kind === "pose" ? query.pose : `${query.clip}@${query.timeS}s`}`)}</div><div style="white-space:nowrap">${cells.slice(0, 4).map(cell).join("")}</div><div style="white-space:nowrap">${cells.slice(4).map(cell).join("")}</div></body></html>`;
const width = Math.max(...[cells.slice(0, 4), cells.slice(4)].map((row) => row.reduce((n, c) => n + Math.round((c.w / c.h) * rowH) + 8, 16)));
raster(contactHtml, join(out, `${slug}-${SCALE}-contact.png`), width, 2 * (rowH + 24) + 40);
void hex;
console.log(`written to ${out}/${slug}-${SCALE}-*.png`);
