/** 🔭️ Batch b03 look: numbers and pictures a modeller needs to hand-draw one scale of one asset (realistic or a style).
 *
 * Run: `<bun> 🧰️b03-look.ts (--asset <slug> --scale <k> [--style <id>] | --jobs <slug>:<style>:<scale>[:<pose>],…) [--pose <id>] [--solids true] [--profile <regex>[,<regex>…]] [--step 0.05] [--frames <dir>] [--png <dir>]`
 * Prints the posed body solids with their world boxes, row profiles of the 3D silhouette per view (spans per height or per forward position), and, when the
 * drawing of the scale exists, per view the box of the 2D and of the 3D and their intersection over union on a 1 cm lattice; `--png` writes one overlay per view
 * (3D magenta, 2D in its tones or swatches, both dark). `--frames` writes the rest frame of every bone.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import sharp from "sharp";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { Slots, frameDataOf } = await load("🔨️modules/🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🔨️modules/🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts");
const { restFrames } = await load("🔨️modules/🦴️rig/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const root = DEFAULT_CATALOG_ROOT;
const jobs = flags.has("jobs") ? flags.get("jobs")!.split(",").map((j) => j.split(":")) : [[flags.get("asset")!, flags.get("style") ?? "realistic", flags.get("scale") ?? "500"]];
const STYLES = (await loadStyles(root)).map((e: any) => e.style);
const CATALOG = (await loadCatalogFromFiles(root, undefined, new Set(jobs.map((j) => j[0]!)))).loaded;
for (const [slug, styleId, scaleText, poseId] of jobs) try { await look(slug!, styleId!, Number(scaleText), poseId); } catch (error) { console.log(`!! ${slug} ${styleId} ${scaleText}: ${(error as Error).stack}`); }
async function look(slug: string, styleId: string, scale: number, poseId: string | undefined): Promise<void> {
const loaded = CATALOG.find((l: any) => l.asset.id === slug);
const asset = loaded.asset;
let style: any, rendition: any;
if (styleId !== "realistic") {
  style = STYLES.find((s: any) => s.id === styleId);
  rendition = (await readRendition(loaded.categoryFolder, loaded.folder, styleId, root)).rendition;
}
const body = styleId === "realistic" ? asset.volumes[`${scale}`].body : rendition.volumes[`${scale}`].body;
const clone = structuredClone(asset);
if (styleId !== "realistic") clone.volumes[`${scale}`] = { ...clone.volumes[`${scale}`], body: body.map(({ swatch: _s, ...solid }: any) => solid), thermal: [], structure: [] };
const drawing = styleId === "realistic" ? (asset.representations[`${scale}`]?.status === "authored" ? asset.representations[`${scale}`] : undefined) : rendition.representations?.[`${scale}`];
const realDrawn = asset.representations[`${scale}`]?.status === "authored";
const query = { kind: "pose", pose: poseId ?? flags.get("pose") ?? asset.presentation.defaultPose };
const selector = { kind: "scale", scale: { denominator: scale } } as const;
const state3 = evaluate(clone, query, realDrawn ? selector : undefined);
const slots = new Slots();
const mm = scale / 1000;
const surfaces = surfacesAt(clone, scale, "body");
const frame = frameDataOf({ asset: clone, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(clone.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfaces) } }, slots }, state3, {});
const soup = poseSoup(clone, frame, slots.map, scale, "body");
const world = (i: number): [number, number, number] => [soup.vertices[3 * i + 2]!, soup.vertices[3 * i + 1]!, soup.vertices[3 * i]!];
const r3 = (n: number): string => n.toFixed(3);

if (flags.has("frames")) {
  const frames = restFrames(asset.rig);
  mkdirSync(resolve(flags.get("frames")!), { recursive: true });
  writeFileSync(join(resolve(flags.get("frames")!), `${slug}.frames.json`), JSON.stringify({ bones: Object.fromEntries(asset.rig.bones.map((b: any) => [b.id, { parent: b.parent, lengthM: b.lengthM, o: frames[b.id].frame.o, u: frames[b.id].frame.u, v: frames[b.id].frame.v, w: frames[b.id].frame.w }])) }));
}

const byId = new Map<string, any>(body.map((s: any) => [s.id, s]));
const boxes = new Map<string, number[]>();
for (let t = 0; t < soup.part.length; t++) {
  const p = soup.parts[soup.part[t]!]!;
  if (p.kind !== "solid" || p.role === "ground") continue;
  let b = boxes.get(p.id);
  if (b === undefined) boxes.set(p.id, (b = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity]));
  for (let c = 0; c < 3; c++) { const v = world(soup.indices[3 * t + c]!); for (let a = 0; a < 3; a++) { b[a] = Math.min(b[a]!, v[a]!); b[a + 3] = Math.max(b[a + 3]!, v[a]!); } }
}
const all = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
for (const b of boxes.values()) for (let a = 0; a < 3; a++) { all[a] = Math.min(all[a]!, b[a]!); all[a + 3] = Math.max(all[a + 3]!, b[a + 3]!); }
console.log(`== ${slug} ${styleId} 1:${scale} ${query.pose}: ${body.length} solids, 3D box x ${r3(all[0]!)}..${r3(all[3]!)} y ${r3(all[1]!)}..${r3(all[4]!)} z ${r3(all[2]!)}..${r3(all[5]!)}`);
if (flags.get("solids") === "true") for (const [id, b] of boxes) { const s = byId.get(id.replace(/#\d+$/u, "")) ?? {}; console.log(`${id} [${s.bone} ${s.kind} ${s.swatch ?? s.material} t${s.tone}${s.weights ? " w:" + s.weights.map((w: any) => w.bone + "=" + w.weight).join("/") : ""}] x ${r3(b[0]!)}..${r3(b[3]!)} y ${r3(b[1]!)}..${r3(b[4]!)} z ${r3(b[2]!)}..${r3(b[5]!)}`); }

const AX = { elevation: [0, 1], front: [2, 1], plan: [0, 2] } as const;
type View = keyof typeof AX;
const CELL = 0.01;
type Grid = { x0: number; y0: number; w: number; h: number; a: Uint8Array };
function gridFor(lo: number[], hi: number[]): Grid { const x0 = lo[0]! - 0.05, y0 = lo[1]! - 0.05; const w = Math.ceil((hi[0]! - lo[0]! + 0.1) / CELL), h = Math.ceil((hi[1]! - lo[1]! + 0.1) / CELL); return { x0, y0, w, h, a: new Uint8Array(w * h) }; }
function fillPoly(g: Grid, rings: number[][][], bit: number): void {
  for (let j = 0; j < g.h; j++) {
    const y = g.y0 + (j + 0.5) * CELL;
    const xs: number[] = [];
    for (const r of rings) for (let i = 0; i < r.length; i++) { const p = r[i]!, q = r[(i + 1) % r.length]!; if ((p[1]! <= y) !== (q[1]! <= y)) xs.push(p[0]! + ((y - p[1]!) / (q[1]! - p[1]!)) * (q[0]! - p[0]!)); }
    xs.sort((a, b) => a - b);
    for (let k = 0; k + 1 < xs.length; k += 2) { const i0 = Math.max(0, Math.ceil((xs[k]! - g.x0) / CELL - 0.5)), i1 = Math.min(g.w - 1, Math.floor((xs[k + 1]! - g.x0) / CELL - 0.5)); for (let i = i0; i <= i1; i++) g.a[j * g.w + i]! |= bit, (g.a[j * g.w + i] = g.a[j * g.w + i]! | bit); }
  }
}
function strokeLine(g: Grid, ring: number[][], closed: boolean, width: number, bit: number): void {
  const n = closed ? ring.length : ring.length - 1; const hw = Math.max(width / 2, CELL / 2);
  for (let i = 0; i < n; i++) { const p = ring[i]!, q = ring[(i + 1) % ring.length]!; const dx = q[0]! - p[0]!, dy = q[1]! - p[1]!; const L = Math.hypot(dx, dy) || 1e-9; const nx = (-dy / L) * hw, ny = (dx / L) * hw; fillPoly(g, [[[p[0]! + nx, p[1]! + ny], [q[0]! + nx, q[1]! + ny], [q[0]! - nx, q[1]! - ny], [p[0]! - nx, p[1]! - ny]]], bit); }
}
const filters = (flags.get("profile") ?? "").split(",").filter((s) => s.length > 0).map((s) => new RegExp(s, "u"));
const step = Number(flags.get("step") ?? 0.05);
function spansOf(g: Grid, bit: number, alongRows: boolean, at: number): string {
  const out: string[] = [];
  if (alongRows) { const j = Math.floor((at - g.y0) / CELL); if (j < 0 || j >= g.h) return ""; let s = -1; for (let i = 0; i <= g.w; i++) { const on = i < g.w && (g.a[j * g.w + i]! & bit) !== 0; if (on && s < 0) s = i; if (!on && s >= 0) { out.push(`${(g.x0 + s * CELL).toFixed(2)}..${(g.x0 + i * CELL).toFixed(2)}`); s = -1; } } }
  else { const i = Math.floor((at - g.x0) / CELL); if (i < 0 || i >= g.w) return ""; let s = -1; for (let j = 0; j <= g.h; j++) { const on = j < g.h && (g.a[j * g.w + i]! & bit) !== 0; if (on && s < 0) s = j; if (!on && s >= 0) { out.push(`${(g.y0 + s * CELL).toFixed(2)}..${(g.y0 + j * CELL).toFixed(2)}`); s = -1; } } }
  return out.join(" ");
}
const state2 = drawing === undefined ? undefined : evaluate(asset, query, selector, styleId === "realistic" ? undefined : { style, rendition });
for (const view of ["elevation", "front", "plan"] as View[]) {
  const [px, py] = AX[view];
  const tris: { id: string; pts: number[][] }[] = [];
  const lo = [Infinity, Infinity], hi = [-Infinity, -Infinity];
  for (let t = 0; t < soup.part.length; t++) {
    const p = soup.parts[soup.part[t]!]!;
    if (p.kind !== "solid" || p.role === "ground") continue;
    const pts = [0, 1, 2].map((c) => world(soup.indices[3 * t + c]!)).map((v) => [v[px]!, v[py]!]);
    tris.push({ id: p.id, pts });
    for (const q of pts) { lo[0] = Math.min(lo[0]!, q[0]!); lo[1] = Math.min(lo[1]!, q[1]!); hi[0] = Math.max(hi[0]!, q[0]!); hi[1] = Math.max(hi[1]!, q[1]!); }
  }
  const lo3 = [...lo], hi3 = [...hi];
  const shapes = state2 === undefined ? [] : (state2.shapes[view] as any[]).filter((e) => e.shape.role !== "ground");
  const lo2 = [Infinity, Infinity], hi2 = [-Infinity, -Infinity];
  for (const e of shapes) for (const r of e.rings) for (const q of r) { lo2[0] = Math.min(lo2[0]!, q.x); lo2[1] = Math.min(lo2[1]!, q.y); hi2[0] = Math.max(hi2[0]!, q.x); hi2[1] = Math.max(hi2[1]!, q.y); lo[0] = Math.min(lo[0]!, q.x); lo[1] = Math.min(lo[1]!, q.y); hi[0] = Math.max(hi[0]!, q.x); hi[1] = Math.max(hi[1]!, q.y); }
  const g = gridFor(lo, hi);
  for (const t of tris) fillPoly(g, [t.pts], 1);
  filters.forEach((f, k) => { for (const t of tris) if (f.test(t.id)) fillPoly(g, [t.pts], 4 << k); });
  const ordered = [...shapes].sort((a, b) => a.shape.z - b.shape.z);
  const tone = new Float32Array(g.w * g.h).fill(-1);
  for (const e of ordered) {
    const rings = e.rings.map((r: any[]) => r.map((q) => [q.x, q.y]));
    const tmp: Grid = { ...g, a: new Uint8Array(g.w * g.h) };
    if (e.closed && e.shape.filled) fillPoly(tmp, rings, 1);
    else for (const r of rings) strokeLine(tmp, r, e.closed, ((e.weightMm ?? e.shape.penMm ?? 0.13) * scale) / 1000, 1);
    for (let i = 0; i < tmp.a.length; i++) if (tmp.a[i]) { g.a[i] = g.a[i]! | 2; tone[i] = e.shape.tone; }
  }
  let inter = 0, uni = 0;
  for (let i = 0; i < g.a.length; i++) { const v = g.a[i]! & 3; if (v === 3) inter++; if (v !== 0) uni++; }
  console.log(`-- ${view}: 3D ${r3(lo3[0]!)}..${r3(hi3[0]!)} × ${r3(lo3[1]!)}..${r3(hi3[1]!)}${shapes.length > 0 ? ` | 2D ${shapes.length} shapes ${r3(lo2[0]!)}..${r3(hi2[0]!)} × ${r3(lo2[1]!)}..${r3(hi2[1]!)} | IoU ${(inter / uni).toFixed(3)} | edge dev ${(100 * Math.max(Math.abs(lo2[0]! - lo3[0]!) / (hi3[0]! - lo3[0]!), Math.abs(hi2[0]! - hi3[0]!) / (hi3[0]! - lo3[0]!), Math.abs(lo2[1]! - lo3[1]!) / (hi3[1]! - lo3[1]!), Math.abs(hi2[1]! - hi3[1]!) / (hi3[1]! - lo3[1]!))).toFixed(1)} %` : ""}`);
  if (flags.has("profile")) {
    const bits = filters.length === 0 ? [[1, "all"] as const] : filters.map((f, k) => [4 << k, f.source] as const);
    for (const [bit, name] of bits) {
      console.log(`  profile ${name} (${view === "plan" ? "x: z spans" : "y: x spans"})`);
      if (view === "plan") { for (let x = Math.ceil(lo3[0]! / step) * step; x <= hi3[0]! + 1e-9; x += step) { const s = spansOf(g, bit, false, x + CELL / 2); if (s) console.log(`   ${x.toFixed(2)}: ${s}`); } }
      else for (let y = Math.floor(hi3[1]! / step) * step; y >= lo3[1]! - 1e-9; y -= step) { const s = spansOf(g, bit, true, y + CELL / 2); if (s) console.log(`   ${y.toFixed(2)}: ${s}`); }
    }
  }
  if (flags.has("png")) {
    const Z = 4; const W = g.w * Z, H = g.h * Z; const buf = Buffer.alloc(W * H * 3, 255);
    for (let j = 0; j < g.h; j++) for (let i = 0; i < g.w; i++) {
      const v = g.a[j * g.w + i]! & 3; if (v === 0) continue;
      const t = tone[j * g.w + i]!; const grey = Math.round(60 + 170 * (t < 0 ? 1 : t));
      const c = v === 1 ? [255, 60, 200] : v === 2 ? [40, 170, 255] : [grey, grey, grey];
      for (let b = 0; b < Z; b++) for (let a = 0; a < Z; a++) { const o = 3 * ((g.h - 1 - j) * Z * W + b * W + i * Z + a); buf[o] = c[0]!; buf[o + 1] = c[1]!; buf[o + 2] = c[2]!; }
    }
    mkdirSync(resolve(flags.get("png")!), { recursive: true });
    await sharp(buf, { raw: { width: W, height: H, channels: 3 } }).png().toFile(join(resolve(flags.get("png")!), `${slug}-${styleId}-s${scale}-${query.pose}-${view}.png`));
  }
}
}
