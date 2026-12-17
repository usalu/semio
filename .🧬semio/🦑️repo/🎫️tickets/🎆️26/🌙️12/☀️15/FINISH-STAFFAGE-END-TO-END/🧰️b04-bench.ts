/** 🧰️ Bench of batch b04: one run measures many assets, so the capacity queue is entered once.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- <this file> --asset a,b [--scales 500,200] [--dump <dir>] [--png <dir>] [--styles goofy,…|none] [--poses 1] [--ranges 1]`
 * `--dump <dir>` writes `<dir>/<slug>.json`: the rest and default-pose frame of every bone and, per scale, the posed triangles of every realistic body solid and the posed box of every styled solid (a ruler to draw by; nothing is written to the catalog).
 * Without `--dump` it evaluates: `validateAsset`, print suitability (nominal and, with `--ranges`, the ends of the valid range), the agreement of drawing and body per view (IoU, Hausdorff), the volume rules of that scale and `validateRendition` of every style with the agreement of the styled drawing and the styled body. `--png` writes one overlay per asset, style and scale (body magenta, drawing in its tones or swatches).
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { assetPathsFromFiles, DEFAULT_CATALOG_ROOT, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { validateAsset, validateRanges } = await load("🔨️modules/🗂️catalog/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { worldSolids, extentOf, measureAsset } = await load("🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts");
const { measureSuitability, DEFAULT_PRINT_PROFILE } = await load("🔨️modules/🖨️representation/🟦️.ts");
const { checkVolumes } = await load("🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slugs = (flags.get("asset") ?? "").split(",").filter(Boolean);
const scales = (flags.get("scales") ?? "500").split(",").map(Number);
const styleIds = flags.get("styles") === "none" ? [] : (flags.get("styles") ?? "goofy,aquarell,manga,futuristic,retro").split(",").filter(Boolean);
const root = DEFAULT_CATALOG_ROOT;
const entries = await assetPathsFromFiles(root);
const styles = await loadStyles(root);
const r5 = (n: number): number => Math.round(n * 1e5) / 1e5 + 0;
const f3 = (n: number): string => n.toFixed(3);
const VIEWS = ["elevation", "front", "plan"] as const;
const AX = { elevation: [0, 1, 1], front: [2, 1, 1], plan: [0, 2, 1] } as const;
const RULES = ["volumes-availability", "volumes-silhouette", "volumes-views-disagree", "volumes-drawing-cut", "volumes-bounds"];

const withRest = (a: any): any => { const c = structuredClone(a); c.poses.push({ ...structuredClone(c.poses[0]), id: "rest-ruler", bones: {}, key: undefined }); return c; };
const selectorOf = (a: any, scale: number): any => (a.representations[`${scale}`]?.status === "authored" ? { kind: "scale", scale: { denominator: scale } } : undefined);
const framesOf = (state: any): any => Object.fromEntries(Object.entries(state.bones as Record<string, any>).map(([id, b]) => [id, JSON.parse(JSON.stringify(b.frame, (_k, v) => (typeof v === "number" ? r5(v) : v)))]));

async function dump(slug: string, dir: string): Promise<void> {
  const entry = entries.find((e: any) => e.folder === slug);
  const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
  const c = withRest(asset);
  const out: any = { asset: slug, category: entry.categoryFolder, dimensions: asset.dimensions, defaultPose: asset.presentation.defaultPose, rest: framesOf(evaluate(c, { kind: "pose", pose: "rest-ruler" }, undefined)), pose: framesOf(evaluate(c, { kind: "pose", pose: asset.presentation.defaultPose }, undefined)), real: {}, styles: {} };
  for (const scale of scales) {
    const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selectorOf(asset, scale));
    const solids = worldSolids(asset, state.bones, scale);
    out.real[scale] = solids.map((w: any) => ({ id: w.id, bone: w.bone, slender: w.slender === true, texture: w.texture === true, p: Array.from(w.positions as Float64Array, r5), i: Array.from(w.indices as Uint32Array) }));
    for (const id of styleIds) {
      const document = await readRendition(entry.categoryFolder, entry.folder, id, root);
      const body = document?.rendition.volumes?.[`${scale}`]?.body;
      if (body === undefined) continue;
      const clone = structuredClone(asset);
      clone.volumes[`${scale}`] = { ...clone.volumes[`${scale}`], status: "authored", denominator: scale, body: body.map(({ swatch: _s, ...solid }: any) => solid), thermal: [], structure: [] };
      const st = evaluate(clone, { kind: "pose", pose: asset.presentation.defaultPose }, selectorOf(clone, scale));
      (out.styles[id] ??= {})[scale] = worldSolids(clone, st.bones, scale).map((w: any) => { const e = extentOf([w]); return { id: w.id, bone: w.bone, box: [...e.min, ...e.max].map(r5) }; });
    }
  }
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, `${slug}.json`), JSON.stringify(out));
  console.log(`dumped ${slug}: bones ${Object.keys(out.rest).length}, real ${scales.map((s) => out.real[s].length).join("/")}`);
}

type Grid = { x0: number; y0: number; w: number; h: number; cell: number; a: Uint8Array };
function fillPoly(g: Grid, rings: number[][][], bit: number): void {
  for (let j = 0; j < g.h; j++) {
    const y = g.y0 + (j + 0.5) * g.cell;
    const xs: number[] = [];
    for (const r of rings) for (let i = 0; i < r.length; i++) { const p = r[i]!, q = r[(i + 1) % r.length]!; if ((p[1]! <= y) !== (q[1]! <= y)) xs.push(p[0]! + ((y - p[1]!) / (q[1]! - p[1]!)) * (q[0]! - p[0]!)); }
    xs.sort((a, b) => a - b);
    for (let k = 0; k + 1 < xs.length; k += 2) { const i0 = Math.max(0, Math.ceil((xs[k]! - g.x0) / g.cell - 0.5)), i1 = Math.min(g.w - 1, Math.floor((xs[k + 1]! - g.x0) / g.cell - 0.5)); for (let i = i0; i <= i1; i++) g.a[j * g.w + i] = g.a[j * g.w + i]! | bit; }
  }
}
function strokeLine(g: Grid, ring: number[][], closed: boolean, width: number, bit: number): void {
  const n = closed ? ring.length : ring.length - 1; const hw = Math.max(width / 2, g.cell / 2);
  for (let i = 0; i < n; i++) { const p = ring[i]!, q = ring[(i + 1) % ring.length]!; const dx = q[0]! - p[0]!, dy = q[1]! - p[1]!; const L = Math.hypot(dx, dy) || 1e-9; const nx = (-dy / L) * hw, ny = (dx / L) * hw; fillPoly(g, [[[p[0]! + nx, p[1]! + ny], [q[0]! + nx, q[1]! + ny], [q[0]! - nx, q[1]! - ny], [p[0]! - nx, p[1]! - ny]]], bit); }
}
const hex = (c: string): number[] => [1, 3, 5].map((k) => parseInt(c.slice(k, k + 2), 16));

/** 🖼️ One PNG: the three views side by side, the body magenta, the drawing in its tones (realistic) or light swatches (styled), painted in the order of `z`. */
async function overlay(file: string, solids: any[], state: any, scale: number, style: any): Promise<string> {
  const sharp = (await import("sharp")).default;
  const panels: { w: number; h: number; buf: Buffer }[] = [];
  const notes: string[] = [];
  for (const view of VIEWS) {
    const [px, py] = AX[view];
    const tris: number[][][] = [];
    const lo = [Infinity, Infinity], hi = [-Infinity, -Infinity];
    const grow = (x: number, y: number): void => { lo[0] = Math.min(lo[0]!, x); lo[1] = Math.min(lo[1]!, y); hi[0] = Math.max(hi[0]!, x); hi[1] = Math.max(hi[1]!, y); };
    for (const w of solids) for (let t = 0; t < w.indices.length; t += 3) { const pts = [0, 1, 2].map((c) => { const k = 3 * w.indices[t + c]; return [w.positions[k + px], w.positions[k + py]]; }); tris.push(pts); for (const q of pts) grow(q[0]!, q[1]!); }
    const shapes = (state.shapes[view] as any[]).filter((e) => e.shape.role !== "ground");
    for (const e of shapes) for (const r of e.rings) for (const q of r) grow(q.x, q.y);
    const long = Math.max(hi[0]! - lo[0]!, hi[1]! - lo[1]!);
    const cell = long / 260, pad = long * 0.04;
    const g: Grid = { x0: lo[0]! - pad, y0: lo[1]! - pad, cell, w: Math.ceil((hi[0]! - lo[0]! + 2 * pad) / cell), h: Math.ceil((hi[1]! - lo[1]! + 2 * pad) / cell), a: new Uint8Array(0) };
    g.a = new Uint8Array(g.w * g.h);
    for (const t of tris) fillPoly(g, [t], 1);
    const colour = new Uint8Array(g.w * g.h * 3);
    for (const e of [...shapes].sort((a, b) => a.shape.z - b.shape.z)) {
      const rings = e.rings.map((r: any[]) => r.map((q) => [q.x, q.y]));
      const tmp: Grid = { ...g, a: new Uint8Array(g.w * g.h) };
      const pen = ((e.shape.penMm ?? 0.13) * scale) / 1000;
      if (e.closed && e.shape.filled) fillPoly(tmp, rings, 1); else for (const r of rings) strokeLine(tmp, r, e.closed, pen, 1);
      const grey = Math.round(40 + 200 * e.shape.tone);
      const c = style !== undefined && e.shape.swatch !== undefined && style.swatches?.[e.shape.swatch]?.light ? hex(style.swatches[e.shape.swatch].light) : [grey, grey, grey];
      for (let i = 0; i < tmp.a.length; i++) if (tmp.a[i]) { g.a[i] = g.a[i]! | 2; colour[3 * i] = c[0]!; colour[3 * i + 1] = c[1]!; colour[3 * i + 2] = c[2]!; }
    }
    let inter = 0, uni = 0;
    for (let i = 0; i < g.a.length; i++) { const v = g.a[i]! & 3; if (v === 3) inter++; if (v !== 0) uni++; }
    notes.push(`${view} ${shapes.length} shapes rawIoU ${(inter / Math.max(1, uni)).toFixed(3)}`);
    const buf = Buffer.alloc(g.w * g.h * 3, 255);
    for (let j = 0; j < g.h; j++) for (let i = 0; i < g.w; i++) {
      const k = j * g.w + i, v = g.a[k]! & 3; if (v === 0) continue;
      const o = 3 * ((g.h - 1 - j) * g.w + i);
      const c = v === 1 ? [255, 0, 200] : v === 2 ? [0, 200, 255] : [colour[3 * k]!, colour[3 * k + 1]!, colour[3 * k + 2]!];
      buf[o] = c[0]!; buf[o + 1] = c[1]!; buf[o + 2] = c[2]!;
    }
    panels.push({ w: g.w, h: g.h, buf });
  }
  const W = panels.reduce((s, p) => s + p.w + 8, 8), H = Math.max(...panels.map((p) => p.h)) + 16;
  let left = 8;
  const composite = [];
  for (const p of panels) { composite.push({ input: await sharp(p.buf, { raw: { width: p.w, height: p.h, channels: 3 } }).png().toBuffer(), left, top: 8 }); left += p.w + 8; }
  await sharp({ create: { width: W, height: H, channels: 3, background: { r: 235, g: 235, b: 235 } } }).composite(composite).png().toFile(file);
  return notes.join("; ");
}

async function evaluateOne(slug: string): Promise<void> {
  const entry = entries.find((e: any) => e.folder === slug);
  const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
  const png = flags.has("png") ? resolve(flags.get("png")!) : undefined;
  if (png !== undefined) mkdirSync(png, { recursive: true });
  console.log(`=== ${slug}`);
  try {
    const issues = validateAsset(asset);
    console.log(`validateAsset: ${issues.length} issue(s)`);
    for (const issue of issues.slice(0, 20)) console.log(`  ✗ ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 300)}`);
    if (flags.has("ranges")) for (const issue of validateRanges(asset, DEFAULT_PRINT_PROFILE).filter((i: any) => scales.some((s) => i.path.includes(`.${s}.`))).slice(0, 12)) console.log(`  ✗ ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 160)}`);
  } catch (error) { console.log(`  ✗ validateAsset threw ${(error as Error).message}`); }
  for (const scale of scales) {
    const key = `${scale}`;
    const rep = asset.representations[key];
    const poses = flags.has("poses") ? asset.poses.filter((p: any) => !p.key).map((p: any) => p.id) : [asset.presentation.defaultPose];
    if (rep?.status === "authored") {
      try {
        const s = measureSuitability(asset, rep, scale, DEFAULT_PRINT_PROFILE);
        console.log(`[realistic 1:${scale}] shapes ${VIEWS.map((v) => rep.geometry[v].length).join("/")} | ${s.suitable ? "suitable" : "UNSUITABLE"} stroke ${s.minStrokeMm} gap ${f3(s.minGapMm)} feature ${f3(s.minFeatureMm)}`);
        for (const v of s.violations) console.log(`   ✗ suitability-${v.check} ${v.shapes.join("+")} ${v.measuredMm.toFixed(3)} < ${v.requiredMm}`);
      } catch (error) { console.log(`  ✗ suitability threw ${(error as Error).message}`); }
      for (const pose of poses) {
        try {
          const m = measureAsset(asset, scale, pose);
          console.log(`  pose ${pose}: ${VIEWS.map((v) => `${v} IoU ${m.views[v].iou.toFixed(3)}${m.views[v].iou < 0.92 ? " LOW" : ""} H ${(m.views[v].hausdorffM * 1000).toFixed(0)}mm`).join(" | ")} | bboxErr ${m.bboxError.map((e: number) => (100 * e).toFixed(1)).join("/")} %`);
          for (const f of checkVolumes(asset, { scale, rules: RULES, pose })) console.log(`   ✗ ${f.rule} ${f.code} ${f.path}: ${f.message.en.slice(0, 300)}`);
        } catch (error) { console.log(`  ✗ measure threw ${(error as Error).message.slice(0, 300)}`); }
      }
      if (png !== undefined) try {
        const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } });
        console.log(`  png: ${await overlay(join(png, `${slug}-realistic-s${scale}.png`), worldSolids(asset, state.bones, scale) as any[], state, scale, undefined)}`);
      } catch (error) { console.log(`  ✗ png threw ${(error as Error).message.slice(0, 300)}`); }
    } else console.log(`[realistic 1:${scale}] ${rep?.status}`);
    for (const id of styleIds) {
      const style = styles.find((l: any) => l.style.id === id)?.style;
      const document = await readRendition(entry.categoryFolder, entry.folder, id, root);
      if (style === undefined || document === null) { console.log(`  ✗ ${id}: no registry or document`); continue; }
      const rendition = document.rendition;
      const drawn = rendition.representations?.[key];
      try {
        const issues = (validateRendition(asset, style, rendition) as any[]).filter((i) => flags.has("all-scales") || /^(?:representations|volumes)\.(\d+)/u.exec(i.path)?.[1] === key || !/^(?:representations|volumes)\./u.test(i.path));
        let line = `[${id} 1:${scale}] ${drawn === undefined ? "no drawing" : `shapes ${VIEWS.map((v) => drawn.geometry[v].length).join("/")}`} solids ${rendition.volumes?.[key]?.body?.length ?? "-"} | ${issues.length} issue(s)`;
        if (drawn !== undefined && rep?.status === "authored") {
          const clone = structuredClone(asset);
          clone.volumes[key] = { ...clone.volumes[key], body: rendition.volumes[key].body, thermal: [], structure: [] };
          clone.representations[key] = { status: "authored", denominator: scale, validRange: drawn.validRange, pens: style.pens[key], hatches: style.hatches ?? [], geometry: drawn.geometry, decisions: {} };
          for (const pose of poses) {
            const m = measureAsset(clone, scale, pose);
            line += ` | ${pose}: ${VIEWS.map((v) => `${v[0]} ${m.views[v].iou.toFixed(3)}${m.views[v].iou < 0.95 ? " LOW" : ""}`).join(" ")}`;
          }
          if (png !== undefined) {
            const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } }, { style, rendition });
            const st3 = evaluate(clone, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } });
            await overlay(join(png, `${slug}-${id}-s${scale}.png`), worldSolids(clone, st3.bones, scale) as any[], state, scale, style);
          }
        }
        console.log(line);
        for (const issue of issues.slice(0, 10)) console.log(`   ✗ ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 300)}`);
      } catch (error) { console.log(`  ✗ ${id} threw ${(error as Error).message.slice(0, 400)}`); }
    }
  }
}

for (const slug of slugs) {
  try { if (flags.has("dump")) await dump(slug, resolve(flags.get("dump")!)); else await evaluateOne(slug); } catch (error) { console.log(`!! ${slug}: ${(error as Error).stack?.slice(0, 600)}`); }
}
