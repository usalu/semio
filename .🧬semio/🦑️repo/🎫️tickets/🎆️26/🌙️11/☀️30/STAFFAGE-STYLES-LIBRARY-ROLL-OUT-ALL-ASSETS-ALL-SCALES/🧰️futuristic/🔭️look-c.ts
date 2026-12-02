/** 🔭️ Look of worker futuristic-c: one contact sheet of one rendition at one scale (the 2D drawing through the real depiction, the styled 3D body from two cameras, the 3D silhouettes over the 2D drawing) with every validator, the envelopes and the silhouette deviations.
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> 🔭️look-c.ts --asset <slug> --scale <50|100|200|500> [--style futuristic] [--pose <id> | --clip <id> --t <s>] [--px-per-mm n] [--view dark-solid]`; writes `🗑️generated/<style>/<slug>-<scale>-<pose>.png`.
 * Derived from the approval tool `🧰️styled-model-preview.ts` of the styles ticket.
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import sharp from "sharp";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(dirname(fileURLToPath(import.meta.url)));
const S = resolve(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));

const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { volumeIssues } = await load("🔨️modules/🗂️catalog/🧊️volume/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, depictResolved, resolveDepiction, textlessDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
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
const styleId = flags.get("style") ?? "futuristic";
const SCALE = Number(flags.get("scale") ?? 50);
const KEY = String(SCALE);
if (slug === undefined || styleId === undefined) {
  console.error("usage: styled-model-preview.ts --asset <slug> --style <style> [--pose <id> | --clip <id> --t <s>] [--px-per-mm 8] [--out <dir>]\nAufruf: styled-model-preview.ts --asset <Slug> --style <Stil> [--pose <id> | --clip <id> --t <s>] [--px-per-mm 8] [--out <Ordner>]");
  process.exit(2);
}
const pxPerMm = Number(flags.get("px-per-mm") ?? (8 * SCALE) / 50);
const out = flags.has("out") ? resolve(flags.get("out")!) : join(HERE, "🗑️generated", styleId);
mkdirSync(out, { recursive: true });

const root = DEFAULT_CATALOG_ROOT;
const loaded = (await loadCatalogFromFiles(root, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
if (loaded === undefined) throw new Error(`unknown asset "${slug}" / unbekanntes Asset "${slug}"`);
const style = (await loadStyles(root)).map((e: any) => e.style).find((s: any) => s.id === styleId);
if (style === undefined || style.rendition !== "file") throw new Error(`"${styleId}" is no file style / "${styleId}" ist kein Dateistil`);
const document = flags.has("rendition") ? JSON.parse(readFileSync(resolve(flags.get("rendition")!), "utf8")) : await readRendition(loaded.categoryFolder, loaded.folder, styleId, root);
if (document === null) throw new Error(`no rendition file of "${slug}" in "${styleId}" / keine Wiedergabedatei von "${slug}" in "${styleId}"`);
const rendition = document.rendition;
const volume = (rendition as any).volumes?.[KEY];
if (volume === undefined) throw new Error(`rendition has no volumes["50"] yet / die Wiedergabe hat noch kein volumes["50"]`);

const asset = loaded.asset;
const swatchOfSolid = new Map<string, string>(volume.body.map((s: any) => [s.id, s.swatch]));
const colourOf = (swatch: string): string => {
  const entry = style.swatches[swatch];
  if (entry === undefined) throw new Error(`unknown swatch "${swatch}" of "${styleId}" / unbekannte Farbfläche "${swatch}"`);
  return entry.light;
};
const clone = structuredClone(asset);
clone.representations[KEY].geometry = rendition.representations[KEY].geometry;
clone.volumes[KEY] = { ...clone.volumes[KEY], body: volume.body.map(({ swatch: _swatch, ...solid }: any) => solid), thermal: [], structure: [] };

const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
const selector = { kind: "scale", scale: { denominator: SCALE } } as const;
const styling = { style, rendition };
const stateOf = (a: any, q: any, s?: any): any => evaluate(a, q, selector, s);
const restOf = (a: any): any => { const c = structuredClone(a); c.poses.push({ ...structuredClone(c.poses[0]), id: "rest-preview", bones: {}, ground: undefined, contacts: undefined }); return stateOf(c, { kind: "pose", pose: "rest-preview" }); };

console.log(`== ${slug} / ${styleId} / ${query.kind === "pose" ? query.pose : `${query.clip}@${query.timeS}s`} ==`);
const issues = (volumeIssues(clone) as readonly { path: string; code: string; message: { en: string; de: string } }[]).filter((i) => !(i.code === "volume-empty" && /\.(thermal|structure)$/u.test(i.path)));
console.log(issues.length === 0 ? "volume validators: ok" : `volume validators: ${issues.length} issue(s)`);
for (const issue of issues) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en}`);
for (const solid of volume.body) if (style.swatches[solid.swatch] === undefined) console.log(`  style-swatch-unknown ${solid.id}: ${solid.swatch}`);
const verdict = (validateRendition(asset, style, rendition) as readonly { path: string; code: string; message: { en: string; de: string } }[]).filter(() => true);
console.log(verdict.length === 0 ? "validateRendition: ok" : `validateRendition: ${verdict.length} issue(s)`);
for (const issue of verdict.slice(0, 14)) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 260)}`);

type Soup = { vertices: Float64Array; indices: Uint32Array; part: Uint32Array; parts: { id: string; kind: string; role: string }[] };
function soupOf(a: any, state: any): Soup {
  const slots = new Slots();
  const mm = SCALE / 1000;
  const surfaces = surfacesAt(a, SCALE, "body");
  const frame = frameDataOf({ asset: a, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(a.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfaces) } }, slots }, state, {});
  return poseSoup(a, frame, slots.map, SCALE, "body");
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
const styled2d = stateOf(asset, query, styling);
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
const swatchOf2d = (view: View): Map<string, string> => new Map(rendition.representations[KEY].geometry[view].map((s: any) => [s.id, s.swatch]));

function silhouette(view: View): { svg: string; wPx: number; hPx: number; deviation: number } {
  const k = (1000 / SCALE) * pxPerMm;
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
  if (vsReal > style.envelope.tolerance) console.log(`bounds mesh=${sil.join(",")} drawing=${rb.join(",")}`);
  console.log(`silhouette ${view}: 3D vs 2D rendition edge deviation ${(vs2d * 100).toFixed(1)} % | 3D vs realistic 2D ${(vsReal * 100).toFixed(1)} %${vsReal > style.envelope.tolerance ? " ENVELOPE!" : ""}`);
  const label = `<text x="8" y="${(hPx - 6).toFixed(0)}" font-family="sans-serif" font-size="13" fill="#333">${esc(view)}: 3D vs 2D ${(vs2d * 100).toFixed(1)} % | 3D vs real ${(vsReal * 100).toFixed(1)} %</text>`;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${wPx.toFixed(0)}" height="${hPx.toFixed(0)}" viewBox="0 0 ${wPx.toFixed(0)} ${hPx.toFixed(0)}"><rect width="100%" height="100%" fill="${style.paper.light}"/>${fills}${mask}${lines}${label}</svg>`;
  return { svg, wPx, hPx, deviation: vs2d };
}

const CAMERAS = { "axo-front-right": [35, 20], "axo-back-left": [-145, 28] } as const;
await loadAxonometric();
const tonesOf = new Map<string, number>(clone.volumes[KEY].body.map((s: any) => [s.id, s.tone]));
function axonometric(name: keyof typeof CAMERAS): { svg: string; wPx: number; hPx: number } {
  const [azimuthDeg, elevationDeg] = CAMERAS[name];
  const options = { ...textlessDepictionOptions("realistic", "light-solid", SCALE, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg }, marginMm: 4 };
  const scene = depictResolved(state, options, resolveDepiction(asset, options));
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

const cells: { name: string; svg: string; w: number; h: number }[] = [];
const paintView = flags.get("view") ?? "dark-solid";
for (const viewpoint of ["elevation", "front", "plan"] as const) {
  const svg: string = writeSvg(depict(styled2d, { ...textlessDepictionOptions(styleId, paintView, SCALE, viewpoint), marginMm: 2 })).replace(/^<\?xml[^>]*>\s*/u, "");
  const box = /viewBox="([-\d. ]+)"/u.exec(svg)![1]!.split(" ").map(Number);
  cells.push({ name: `${paintView} ${viewpoint}`, svg, w: box[2]! * pxPerMm, h: box[3]! * pxPerMm });
}
for (const name of Object.keys(CAMERAS) as (keyof typeof CAMERAS)[]) {
  const a = axonometric(name);
  cells.push({ name, svg: a.svg.replace(/^<\?xml[^>]*>\s*/u, ""), w: a.wPx, h: a.hPx });
}
for (const view of ["elevation", "front", "plan"] as View[]) {
  const s = silhouette(view);
  cells.push({ name: `silhouette-${view}`, svg: s.svg, w: s.wPx, h: s.hPx });
}
const rowH = Number(flags.get("row") ?? 400);
const title = `${slug} / ${styleId} / 1:${SCALE} / ${query.kind === "pose" ? query.pose : `${query.clip}@${query.timeS}s`}`;
const rows = [cells.slice(0, 5), cells.slice(5)];
const cellWidth = (cell: { w: number; h: number }) => Math.round(Math.min(cell.w / cell.h, 10) * rowH);
const width = Math.max(...rows.map(row => row.reduce((total, cell) => total + cellWidth(cell) + 8, 16)));
const height = 2 * (rowH + 24) + 40;
let sheet = `<rect width="100%" height="100%" fill="white"/><text x="8" y="17" font-size="14">${esc(title)}</text>`;
for (const [index,row] of rows.entries()) {
  let x = 8;
  const y = 41 + index * (rowH + 24);
  for (const cell of row) {
    const w = cellWidth(cell);
    sheet += `<text x="${x}" y="${y - 4}" font-size="12">${esc(cell.name)}</text>`;
    sheet += cell.svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u,`<svg $1x="${x}" y="${y}" width="${w}" height="${rowH}"`);
    x += w + 8;
  }
}
const png = join(out, `${slug}-${SCALE}-${query.kind === "pose" ? query.pose : `${query.clip}-${query.timeS}`}.png`);
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" font-family="sans-serif">${sheet}</svg>`;
await sharp(Buffer.from(svg)).png().toFile(png);
void hex;
console.log(`written ${png}`);
