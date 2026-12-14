/** 🔭️🏠 `look.ts` for houses: the same checks and picture, but the silhouette compares like with like.
 *
 * A house draws its terrain and water as `body` shapes (the realistic drawings count them into the extents of each view) and models them as `ground` solids (the realistic 3D envelope leaves them out), so the silhouette of the non-ground solids is compared with the 2D shapes of the same parts only. The 2D envelope still counts every drawn shape.
 * Run ONE house and ONE scale per process: `repo capacity run --memory=1500 --cpu=1 -- sh houses-look.sh "<flags>" <slug>…`
 * The picture rows are 250 px high and the paper-size row is drawn at 1:500 only, so the three views and the four cameras of a 40 m site fit the 2400 px page.
 * @see ./look.ts
 */
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { boxDeviation, validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { depthOrder } = await load("🔨️modules/🎨️depiction/🧊️depth/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { BANDS, shaded } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🟦️.ts");
const { toneColour } = await load("🔨️modules/🎨️depiction/🖍️palette/🟦️.ts");
const { Slots, frameDataOf } = await load("🔨️modules/🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🔨️modules/🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slugPath = flags.get("asset");
if (slugPath === undefined || !flags.has("scale")) {
  console.error("usage: look.ts --asset <category/slug> --scale 100[,200,500] [--pose <id> | --clip <id> --t <s>] [--check true]\nAufruf: look.ts --asset <Kategorie/Slug> --scale 100[,200,500] [--pose <id> | --clip <id> --t <s>] [--check true]");
  process.exit(2);
}
const styleId = flags.get("style") ?? "goofy";
const PROPOSED: Record<string, number> = { "100": 0.16, "200": 0.12, "500": 0.08 };
const slug = slugPath.split("/").pop()!;
const out = join(HERE, "../🗑️generated", styleId);
mkdirSync(out, { recursive: true });
const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", slugPath, "🔣️.json"), "utf8")).asset;
const style = JSON.parse(readFileSync(join(S, "🗂️catalog/🎭️styles", styleId, "🔣️.json"), "utf8")).style;
const rendition = JSON.parse(readFileSync(join(S, "🗂️catalog", slugPath, "🎭️styles", styleId, "🔣️.json"), "utf8")).rendition;
const proposed: string[] = [];
for (const [scale, pen] of Object.entries(PROPOSED)) if (style.pens[scale] === undefined) { style.pens[scale] = { body: pen, detail: pen, texture: pen, glazing: pen, ground: pen }; proposed.push(scale); }
const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
const queryName = query.kind === "pose" ? query.pose : `${query.clip}@${query.timeS}s`;
const colourOf = (swatch: string): string => style.swatches[swatch]?.light ?? "#ff00ff";
const esc = (s: string): string => s.replace(/&/gu, "&amp;").replace(/</gu, "&lt;");
const CHROME = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"].filter((c): c is string => c !== undefined && c !== "").find((c) => existsSync(c));
const AXES = { elevation: { px: 0, py: 1 }, front: { px: 2, py: 1 }, plan: { px: 0, py: 2 } } as const;
type View = keyof typeof AXES;
const VIEWS = ["elevation", "front", "plan"] as const;
const CAMERAS = { "front-left": [-35, 20], "front-right": [35, 20], "back-left": [-145, 20], top: [35, 70] } as const;
type Soup = { vertices: Float64Array; indices: Uint32Array; part: Uint32Array; parts: { id: string; kind: string; role: string }[] };
type Box = [number, number, number, number, number, number];
let failed = 0;

for (const scale of flags.get("scale")!.split(",")) {
  const denominator = Number(scale);
  const representation = rendition.representations[scale];
  const volume = rendition.volumes?.[scale];
  console.log(`== ${slug} / ${styleId} / 1:${scale} / ${queryName} ==`);
  if (volume === undefined || (representation === undefined && asset.representations[scale]?.status === "authored")) { console.log("  not authored"); failed++; continue; }
  const bodyOnly = representation === undefined;
  if (bodyOnly) console.log("  body only: the asset draws nothing at this scale, so there is no 2D drawing and no silhouette to compare");
  const issues = (validateRendition(asset, style, rendition) as readonly { path: string; code: string; message: { en: string } }[]).filter((i) => i.path.startsWith(`representations.${scale}`) || i.path.startsWith(`volumes.${scale}`) || i.path === "volumes");
  console.log(issues.length === 0 ? `validators: ok${proposed.includes(scale) ? ` (with the proposed pen ${PROPOSED[scale]} of 1:${scale}; the registry has none yet)` : ""}` : `validators: ${issues.length} issue(s)`);
  for (const issue of issues.slice(0, 20)) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 260)}`);
  failed += issues.length;
  console.log(`counts: ${bodyOnly ? "" : `shapes ${VIEWS.map((v) => `${v} ${representation.geometry[v].length}`).join(", ")} | `}solids ${volume.body.length}`);

  const selector = { kind: "scale", scale: { denominator } } as const;
  const clone = structuredClone(asset);
  clone.volumes[scale] = { ...clone.volumes[scale], body: volume.body.map(({ swatch: _swatch, ...solid }: any) => solid), thermal: [], structure: [] };
  if (!bodyOnly) clone.representations[scale] = { ...clone.representations[scale], geometry: Object.fromEntries(VIEWS.map((view) => [view, []])), pens: style.pens[scale] };
  const drawn = structuredClone(asset);
  if (!bodyOnly) {
    drawn.representations[scale] = { ...drawn.representations[scale], geometry: Object.fromEntries(VIEWS.map((v) => [v, representation.geometry[v].map(({ swatch: _swatch, ...shape }: any) => shape)])), hatches: [] };
    delete drawn.representations[scale].sections;
  }
  const bodySelector = bodyOnly ? ({ kind: "scale", scale: { denominator: Number(Object.keys(asset.representations).find((k) => asset.representations[k].status === "authored")) } } as const) : selector;
  const stateOf = (a: any, q: any): any => evaluate(a, q, bodySelector);
  const restOf = (a: any): any => { const c = structuredClone(a); c.poses.push({ ...structuredClone(c.poses[0]), id: "rest-look", bones: {}, ground: undefined, contacts: undefined }); return stateOf(c, { kind: "pose", pose: "rest-look" }); };
  const soupOf = (a: any, state: any): Soup => {
    const slots = new Slots();
    const mm = denominator / 1000;
    const frame = frameDataOf({ asset: a, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(a.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfacesAt(a, denominator, "body")) } }, slots }, state, {});
    return poseSoup(a, frame, slots.map, denominator, "body");
  };
  const world = (s: Soup, i: number): [number, number, number] => [s.vertices[3 * i + 2]!, s.vertices[3 * i + 1]!, s.vertices[3 * i]!];
  const boxOf = (s: Soup): Box => {
    const b: Box = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
    for (let t = 0; t < s.part.length; t++) {
      const p = s.parts[s.part[t]!]!;
      if (p.kind !== "solid" || p.role === "ground") continue;
      for (let c = 0; c < 3; c++) { const v = world(s, s.indices[3 * t + c]!); for (let a = 0; a < 3; a++) { b[a] = Math.min(b[a]!, v[a]!); b[a + 3] = Math.max(b[a + 3]!, v[a]!); } }
    }
    return b;
  };
  const envelope = (label: string, styled: Box, real: Box): void => {
    const parts = ["ahead", "up", "left"].map((name, a) => {
      const d = Math.max(Math.abs(styled[a]! - real[a]!), Math.abs(styled[a + 3]! - real[a + 3]!)) / (real[a + 3]! - real[a]!);
      if (d > style.envelope.tolerance) failed++;
      return `${name} ${styled[a]!.toFixed(3)}..${styled[a + 3]!.toFixed(3)} (real ${real[a]!.toFixed(3)}..${real[a + 3]!.toFixed(3)}) ${(d * 100).toFixed(1)} %${d > style.envelope.tolerance ? " ENVELOPE!" : ""}`;
    });
    console.log(`3D envelope ${label}: ${parts.join(" | ")}`);
  };
  const state = stateOf(clone, query);
  const styledState = bodyOnly ? null : evaluate(asset, query, selector, { style, rendition });
  const realState = stateOf(asset, query);
  const drawnState = bodyOnly ? null : stateOf(drawn, query);
  const styledSoup = soupOf(clone, state);
  if (flags.has("parts")) {
    const pattern = new RegExp(flags.get("parts")!);
    for (const [label, soup] of [["styled", styledSoup], ["real", soupOf(asset, realState)]] as const) {
      const extents = new Map<string, number[]>();
      for (let t = 0; t < soup.part.length; t++) {
        const part = soup.parts[soup.part[t]!]!;
        if (part.kind !== "solid" || !pattern.test(part.id)) continue;
        const bounds = extents.get(part.id) ?? [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
        for (let c = 0; c < 3; c++) {
          const point = world(soup,soup.indices[3*t+c]!);
          for (let a = 0; a < 3; a++) { bounds[a]=Math.min(bounds[a]!,point[a]!); bounds[a+3]=Math.max(bounds[a+3]!,point[a]!); }
        }
        extents.set(part.id,bounds);
      }
      console.log("PARTS",scale,label,JSON.stringify(Object.fromEntries([...extents].map(([id,b])=>[id,b.map(value=>Number(value.toFixed(4)))]))));
    }
  }
  const lowest = boxOf(styledSoup)[1]!;
  const contactTriangle = styledSoup.part.findIndex((part, triangle) => styledSoup.parts[part]?.kind === "solid" && [0, 1, 2].some((corner) => world(styledSoup, styledSoup.indices[triangle * 3 + corner]!)[1] === lowest));
  const contact = styledSoup.parts[styledSoup.part[contactTriangle]!]?.id;
  console.log(`ground: lowest point of the posed body y = ${lowest.toFixed(4)} m (${contact})`);
  envelope("pose", boxOf(styledSoup), boxOf(soupOf(asset, realState)));
  envelope("rest", boxOf(soupOf(clone, restOf(clone))), boxOf(soupOf(asset, restOf(asset))));
  const ext = (list: any[]): number[] => { const b = [Infinity, Infinity, -Infinity, -Infinity]; for (const e of list) for (const r of e.rings) for (const q of r) { b[0] = Math.min(b[0]!, q.x); b[1] = Math.min(b[1]!, q.y); b[2] = Math.max(b[2]!, q.x); b[3] = Math.max(b[3]!, q.y); } return b; };
  const dev = (a: number[], b: number[]): number => Math.max(Math.abs(a[0]! - b[0]!) / (b[2]! - b[0]!), Math.abs(a[2]! - b[2]!) / (b[2]! - b[0]!), Math.abs(a[1]! - b[1]!) / (b[3]! - b[1]!), Math.abs(a[3]! - b[3]!) / (b[3]! - b[1]!));
  const shapesOf = (view: View): any[] => {
    const items = [...drawnState.shapes[view]].map((e: any, index: number) => ({ e, index })).sort((a, b) => a.e.shape.z - b.e.shape.z || a.index - b.index).map(({ e }) => e).filter((e: any) => e.shape.role !== "ground");
    return (depthOrder(drawnState, view, items) as number[]).map((position) => items[position]);
  };
  const swatchOf = (view: View): Map<string, string> => new Map(representation.geometry[view].map((s: any) => [s.id, s.swatch]));
  const heightM = Math.max(asset.dimensions.heightM, asset.dimensions.widthM, asset.dimensions.depthM);
  const pxPerMm = Math.min(160, Math.max(4, 330 / ((heightM * 1000) / denominator)));
  const k = (1000 / denominator) * pxPerMm;
  const cells: { name: string; svg: string; w: number; h: number }[] = [];
  for (const view of bodyOnly ? [] : VIEWS) {
    const { px, py } = AXES[view];
    const shapes = shapesOf(view);
    const tris: number[][] = [];
    const sil = [Infinity, Infinity, -Infinity, -Infinity];
    for (let t = 0; t < styledSoup.part.length; t++) {
      const p = styledSoup.parts[styledSoup.part[t]!]!;
      if (p.kind !== "solid" || p.role === "ground") continue;
      const pts = [0, 1, 2].map((c) => world(styledSoup, styledSoup.indices[3 * t + c]!)).map((v) => [v[px]!, v[py]!]);
      const area = (pts[1]![0]! - pts[0]![0]!) * (pts[2]![1]! - pts[0]![1]!) - (pts[2]![0]! - pts[0]![0]!) * (pts[1]![1]! - pts[0]![1]!);
      if (Math.abs(area) < 1e-12) continue;
      if (area > 0) pts.reverse();
      tris.push(pts.flat());
      for (const q of pts) { sil[0] = Math.min(sil[0]!, q[0]!); sil[1] = Math.min(sil[1]!, q[1]!); sil[2] = Math.max(sil[2]!, q[0]!); sil[3] = Math.max(sil[3]!, q[1]!); }
    }
    const whole = [Infinity, Infinity, -Infinity, -Infinity];
    for (let i = 0; i < styledSoup.indices.length; i++) {
      if (styledSoup.parts[styledSoup.part[Math.floor(i / 3)]!]?.kind !== "solid") continue;
      const v = world(styledSoup, styledSoup.indices[i]!);
      whole[0] = Math.min(whole[0]!, v[px]!); whole[1] = Math.min(whole[1]!, v[py]!); whole[2] = Math.max(whole[2]!, v[px]!); whole[3] = Math.max(whole[3]!, v[py]!);
    }
    const site = dev(whole, ext(drawnState.shapes[view] as any[]));
    const two = ext(shapes);
    const real = ext((realState.shapes[view] as any[]).filter((e) => e.shape.role !== "ground"));
    const terrain = new Set<string>(volume.body.filter((solid: any) => solid.role === "ground").map((solid: any) => solid.id));
    const vs2d = dev(sil, ext(shapes.filter((e: any) => !terrain.has(e.shape.id))));
    const env2d = boxDeviation({ x0: two[0], y0: two[1], x1: two[2], y1: two[3] }, { x0: real[0], y0: real[1], x1: real[2], y1: real[3] });
    if (site > 0.05) failed++;
    console.log(`${view}: 2D envelope ${(env2d * 100).toFixed(1)} %${env2d > style.envelope.tolerance ? " ENVELOPE!" : ""} | 3D vs 2D silhouette of the house (terrain and water left out on both sides) ${(vs2d * 100).toFixed(1)} %${vs2d > 0.05 ? " SILHOUETTE!" : ""} | 2D box ${two.map((v) => v.toFixed(3)).join(" ")} | 3D box ${sil.map((v) => v.toFixed(3)).join(" ")} | site outline (terrain and water on both sides) ${(site * 100).toFixed(1)} %${site > 0.05 ? " SITE!" : ""}`);
    if (flags.has("check")) continue;
    const lo = [Math.min(sil[0]!, two[0]!), Math.min(sil[1]!, two[1]!)], hi = [Math.max(sil[2]!, two[2]!), Math.max(sil[3]!, two[3]!)];
    const swatches = swatchOf(view);
    const sheet = (scalePx: number, overlay: boolean): { svg: string; w: number; h: number } => {
      const pad = 10 + 1.5 * scalePx * (denominator / 1000);
      const w = (hi[0]! - lo[0]!) * scalePx + 2 * pad, h = (hi[1]! - lo[1]!) * scalePx + 2 * pad;
      const at = (x: number, y: number): string => `${(pad + (x - lo[0]!) * scalePx).toFixed(1)} ${(pad + (hi[1]! - y) * scalePx).toFixed(1)}`;
      const d = (rings: readonly { x: number; y: number }[][], closed: boolean): string => rings.map((r) => "M" + r.map((q) => at(q.x, q.y)).join("L") + (closed ? "Z" : "")).join("");
      const penPx = (e: any): number => (e.shape.penMm ?? style.pens[scale].body) * style.paint.outline.factor * (scalePx * denominator) / 1000;
      const body = overlay
        ? shapes.map((e) => `<path d="${d(e.rings, e.closed)}" fill="${colourOf(swatches.get(e.shape.id) ?? "ink")}" fill-rule="evenodd" stroke="${style.ink.light}" stroke-width="1"/>`).join("") + `<path d="${tris.map((t) => `M${at(t[0]!, t[1]!)}L${at(t[2]!, t[3]!)}L${at(t[4]!, t[5]!)}Z`).join("")}" fill="#ff00aa" fill-rule="nonzero" opacity="0.4"/>`
        : shapes.map((e) => `<path d="${d(e.rings, e.closed)}" fill="${colourOf(swatches.get(e.shape.id) ?? "ink")}" fill-rule="evenodd" stroke="${style.ink.light}" stroke-width="${penPx(e).toFixed(2)}" stroke-linecap="round" stroke-linejoin="round"/>`).join("");
      return { svg: `<svg xmlns="http://www.w3.org/2000/svg" width="${w.toFixed(0)}" height="${h.toFixed(0)}" viewBox="0 0 ${w.toFixed(0)} ${h.toFixed(0)}"><rect width="100%" height="100%" fill="${style.paper.light}"/>${body}</svg>`, w, h };
    };
    let real2d: { svg: string; w: number; h: number } | null = null;
    try {
      const scene = depict(styledState, { ...textlessDepictionOptions(styleId, "light-solid", denominator, view), marginMm: 1 });
      real2d = { svg: writeSvg(scene), w: scene.widthMm, h: scene.heightMm };
    } catch (error) {
      failed++;
      console.log(`  depiction of ${view} refused: ${(error as Error).message.slice(0, 300)}`);
    }
    cells.push(real2d === null ? { name: `${view} (drawing)`, ...sheet(k, false) } : { name: `${view} (drawing)`, svg: real2d.svg, w: real2d.w * pxPerMm, h: real2d.h * pxPerMm });
    cells.push({ name: `${view} 3D on 2D ${(vs2d * 100).toFixed(1)} %`, ...sheet(k, true) });
    cells.push(real2d === null ? { name: `${view} ×2 paper`, ...sheet((1000 / denominator) * 7.56, false) } : { name: `${view} ×2 paper`, svg: real2d.svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="${Math.ceil(real2d.w * 7.56)}" height="${Math.ceil(real2d.h * 7.56)}"`), w: real2d.w * 7.56, h: real2d.h * 7.56 });
  }
  if (flags.has("check")) continue;
  if (bodyOnly) {
    const swatchById = new Map<string, string>(volume.body.map((s: any) => [s.id, s.swatch]));
    const DEPTH = { elevation: (v: number[]) => -v[2]!, front: (v: number[]) => v[0]!, plan: (v: number[]) => v[1]! } as const;
    for (const view of VIEWS) {
      const { px, py } = AXES[view];
      const tris: { d: number; pts: number[][]; fill: string }[] = [];
      const box = [Infinity, Infinity, -Infinity, -Infinity];
      for (let tri = 0; tri < styledSoup.part.length; tri++) {
        const part = styledSoup.parts[styledSoup.part[tri]!]!;
        if (part.kind !== "solid" || part.role === "ground") continue;
        const vs = [0, 1, 2].map((c) => world(styledSoup, styledSoup.indices[3 * tri + c]!));
        const pts = vs.map((v) => [v[px]!, v[py]!]);
        for (const q of pts) { box[0] = Math.min(box[0]!, q[0]!); box[1] = Math.min(box[1]!, q[1]!); box[2] = Math.max(box[2]!, q[0]!); box[3] = Math.max(box[3]!, q[1]!); }
        tris.push({ d: Math.max(...vs.map(DEPTH[view])), pts, fill: colourOf(swatchById.get(part.id.replace(/#\d+$/u, "")) ?? swatchById.get(part.id) ?? "ink") });
      }
      tris.sort((a, b) => a.d - b.d);
      const pad = 12, w = (box[2]! - box[0]!) * k + 2 * pad, h = (box[3]! - box[1]!) * k + 2 * pad;
      const at = (q: number[]): string => `${(pad + (q[0]! - box[0]!) * k).toFixed(1)} ${(pad + (box[3]! - q[1]!) * k).toFixed(1)}`;
      cells.push({ name: `3D ${view} (body only, painted far to near)`, svg: `<svg xmlns="http://www.w3.org/2000/svg" width="${w.toFixed(0)}" height="${h.toFixed(0)}" viewBox="0 0 ${w.toFixed(0)} ${h.toFixed(0)}"><rect width="100%" height="100%" fill="${style.paper.light}"/>${tris.map((tr) => `<path d="M${at(tr.pts[0]!)}L${at(tr.pts[1]!)}L${at(tr.pts[2]!)}Z" fill="${tr.fill}" stroke="${tr.fill}" stroke-width="0.6"/>`).join("")}</svg>`, w, h });
    }
  } else {
  await loadAxonometric();
  const tonesOf = new Map<string, number>(volume.body.map((s: any) => [s.id, s.tone]));
  const swatchOfSolid = new Map<string, string>(volume.body.map((s: any) => [s.id, s.swatch]));
  for (const [name, [azimuthDeg, elevationDeg]] of Object.entries(CAMERAS)) {
    try {
      if (styledState === null) throw new Error("body only");
      const scene = depict(styledState, { ...textlessDepictionOptions(styleId, "light-solid", denominator, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg }, marginMm: 2 }, {});
      cells.push({ name: `3D ${name}`, svg: writeSvg(scene), w: scene.widthMm * pxPerMm, h: scene.heightMm * pxPerMm });
      continue;
    } catch (error) {
      console.log(`  styled axonometric ${name} refused, recoloured realistic pipeline instead: ${(error as Error).message.slice(0, 200)}`);
    }
    const options = { ...textlessDepictionOptions("realistic", "light-solid", denominator, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg }, marginMm: 2 };
    const scene = depict(state, options, {});
    const painted = (fill: { color: string }, solidId: string): string => {
      const tone = tonesOf.get(solidId), swatch = swatchOfSolid.get(solidId);
      if (tone === undefined || swatch === undefined) return fill.color;
      const base = toneColour("light", tone);
      for (let band = 0; band < BANDS; band++) if (shaded(base, band) === fill.color) return shaded(colourOf(swatch), band);
      return colourOf(swatch);
    };
    const recoloured = { ...scene, background: style.paper.light, layers: scene.layers.map((layer: any) => ({ ...layer, items: layer.items.map((item: any) => {
      if (item.kind !== "path") return item;
      const m = /^shape:(.+?)(?::band-\d)?$/u.exec(item.id);
      if (m !== null && item.fill !== undefined) { const color = painted(item.fill, m[1]!); return { ...item, fill: { ...item.fill, color }, ...(item.stroke === undefined ? {} : { stroke: { ...item.stroke, color } }) }; }
      return item.stroke === undefined ? item : { ...item, stroke: { ...item.stroke, color: style.ink.light } };
    }) })) };
    cells.push({ name: `3D ${name}`, svg: writeSvg(recoloured), w: scene.widthMm * pxPerMm, h: scene.heightMm * pxPerMm });
  }
  }
  const rowH = 250;
  const fit = (c: { svg: string; w: number; h: number }, natural: boolean): string => natural ? `<div style="width:${Math.ceil(c.w)}px;height:${Math.ceil(c.h)}px">${c.svg}</div>` : `<div style="height:${rowH}px;width:${Math.round((c.w / c.h) * rowH)}px">${c.svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="100%" height="100%"`)}</div>`;
  const cell = (c: { name: string; svg: string; w: number; h: number }): string => `<div style="display:inline-block;margin:4px;vertical-align:top"><div style="font:12px sans-serif">${esc(c.name)}</div>${fit(c, c.name.endsWith("paper"))}</div>`;
  const rows = [cells.filter((c) => c.name.endsWith("(drawing)")), cells.filter((c) => c.name.includes("3D on 2D")), cells.filter((c) => c.name.startsWith("3D ")), cells.filter((c) => c.name.endsWith("paper") && denominator >= 500)];
  const paperH = Math.max(0, ...rows[3]!.map((c) => Math.ceil(c.h)));
  const widthOf = (c: { name: string; w: number; h: number }): number => (c.name.endsWith("paper") ? Math.ceil(c.w) : Math.round((c.w / c.h) * rowH)) + 12;
  const width = Math.max(bodyOnly ? 1120 : 0, ...rows.map((row) => row.reduce((sum, c) => sum + widthOf(c), 24)));
  const html = `<html><body style="margin:8px;background:#fff"><div style="font:bold 14px sans-serif">${esc(`${slug} / ${styleId} / 1:${scale} / ${queryName}`)}</div>${rows.map((row) => `<div style="white-space:nowrap">${row.map(cell).join("")}</div>`).join("")}</body></html>`;
  const png = join(out, `${slug}-${scale}${flags.has("pose") || flags.has("clip") ? `-${queryName}` : ""}.png`);
  const file = png.replace(/\.png$/u, ".html");
  writeFileSync(file, html);
  if (!flags.has("pose") && !flags.has("clip")) {
    mkdirSync(join(out, "sheet"), { recursive: true });
    writeFileSync(join(out, "sheet", slug + "-" + scale + ".json"), JSON.stringify(cells.filter((c) => c.name.endsWith("(drawing)") || c.name === "3D front-left")));
  }
  if (CHROME === undefined) throw new Error("no Chrome found, set CHROME / kein Chrome gefunden, CHROME setzen");
  for (let attempt = 0; attempt < 4; attempt++) {
    const r = spawnSync(CHROME, ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--screenshot=${png}`, `--window-size=${Math.min(width, 2400)},${3 * (rowH + 30) + paperH + 70}`, `file://${file}`], { stdio: "ignore" });
    if (r.status === 0 && existsSync(png)) break;
  }
  rmSync(file, { force: true });
  console.log(`picture: ${png}`);
}
process.exit(failed === 0 ? 0 : 1);
