/** 🔭️ Bench tool of the goofy worker b: `frames <slug…>` dumps the rest frames and the realistic boxes of assets, `real <slug>` draws the realistic asset, `look <slug>` validates and draws the goofy rendition of one scale.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> b-look.ts frames <slug…> | real <slug> [--scale 50] [--pose id] | look <slug> --scale <50|100|200|500> [--pose id | --clip id --t s] [--draft file]`
 * Output: `../🗑️generated/goofy/b-frames-<slug>.json`, `b-real-<slug>-<scale>.png`, `b-look-<slug>-<scale>[-pose].png` (one contact sheet: the 2D drawing in the three views, the 3D body over it in magenta, three axonometric views, the true print size).
 * @see ../🧑‍🎨️rollout-brief.md
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const OUT = resolve(HERE, "../🗑️generated/goofy");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { volumeIssues } = await load("🔨️modules/🗂️catalog/🧊️volume/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { restFrames } = await load("🔨️modules/🦴️rig/🟦️.ts");
const { restBounds } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");
const { depict, textlessDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { BANDS, shaded } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🟦️.ts");
const { toneColour } = await load("🔨️modules/🎨️depiction/🖍️palette/🟦️.ts");
const { Slots, frameDataOf } = await load("🔨️modules/🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🔨️modules/🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const [mode, ...rest] = process.argv.slice(2);
const names = rest.filter((a, i) => !a.startsWith("--") && !(rest[i - 1] ?? "").startsWith("--"));
const flags = new Map<string, string>();
rest.forEach((a, i) => { if (a.startsWith("--")) flags.set(a.slice(2), rest[i + 1] ?? ""); });
mkdirSync(OUT, { recursive: true });
const root = DEFAULT_CATALOG_ROOT;
const catalog = await loadCatalogFromFiles(root, undefined, new Set(names));
const VIEWS = ["elevation", "front", "plan"] as const;
const round = (n: number) => Math.round(n * 1e5) / 1e5;
const vec = (v: any) => (Array.isArray(v) ? v.map(round) : [round(v.x), round(v.y), round(v.z)]);
const chrome = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"].find((c) => c !== undefined && c !== "" && existsSync(c));
function raster(html: string, png: string, w: number, h: number): void {
  if (chrome === undefined) throw new Error("no Chrome found, set CHROME / kein Chrome gefunden, CHROME setzen");
  const file = png.replace(/\.png$/u, ".html");
  writeFileSync(file, html);
  for (let attempt = 0; attempt < 4; attempt++) {
    const r = spawnSync(chrome, ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--screenshot=${png}`, `--window-size=${Math.ceil(w)},${Math.ceil(h)}`, `file://${file}`], { stdio: "ignore" });
    if (r.status === 0 && existsSync(png)) return;
  }
  throw new Error(`rasterising ${png} failed / Rastern von ${png} fehlgeschlagen`);
}
const sized = (svg: string, h: number): string => {
  const m = /viewBox="0 0 ([\d.]+) ([\d.]+)"/u.exec(svg);
  const w = m === null ? h : (Number(m[1]) / Number(m[2])) * h;
  return `<div style="display:inline-block;margin:3px;height:${h}px;width:${Math.round(w)}px">${svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="100%" height="100%"`)}</div>`;
};
const boxOfShapes = (state: any, view: string): number[] => {
  const b = [Infinity, Infinity, -Infinity, -Infinity];
  for (const e of state.shapes[view]) if (e.shape.role !== "ground") for (const r of e.rings) for (const q of r) { b[0] = Math.min(b[0]!, q.x); b[1] = Math.min(b[1]!, q.y); b[2] = Math.max(b[2]!, q.x); b[3] = Math.max(b[3]!, q.y); }
  return b.map(round);
};

for (const loaded of catalog.loaded) {
  const asset = loaded.asset;
  if (!names.includes(asset.id)) continue;
  const scale = Number(flags.get("scale") ?? 50);
  const selector = { kind: "scale", scale: { denominator: scale } } as const;
  const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
  const tag = query.kind === "pose" ? (flags.has("pose") ? `-${query.pose}` : "") : `-${query.clip}-${query.timeS}`;
  if (mode === "frames") {
    const frames = restFrames(asset.rig);
    const out: any = { id: asset.id, dimensions: asset.dimensions, defaultPose: asset.presentation.defaultPose, materials: asset.materials.map((m: any) => m.id), bones: {}, posed: {}, real2d: {}, real3d: {} };
    for (const b of asset.rig.bones) out.bones[b.id] = { parent: b.parent ?? null, lengthM: b.lengthM, o: vec(frames[b.id].frame.o), u: vec(frames[b.id].frame.u), v: vec(frames[b.id].frame.v), w: vec(frames[b.id].frame.w) };
    for (const d of [50, 100, 200, 500]) {
      const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } });
      out.real2d[d] = Object.fromEntries(VIEWS.map((v) => [v, boxOfShapes(state, v)]));
      const bounds = restBounds(asset, asset.volumes[d].body, d);
      out.real3d[d] = { x: [round(bounds.min[2]), round(bounds.max[2])], y: [round(bounds.min[1]), round(bounds.max[1])], z: [round(bounds.min[0]), round(bounds.max[0])] };
      if (d === 50) for (const b of asset.rig.bones) { const f = state.bones[b.id]; if (f?.frame !== undefined) out.posed[b.id] = { o: vec(f.frame.o), u: vec(f.frame.u), tip: f.tip === undefined ? null : vec(f.tip) }; }
    }
    writeFileSync(join(OUT, `b-frames-${asset.id}.json`), JSON.stringify(out, null, 1));
    console.log(`${asset.id}: frames written`);
    continue;
  }
  await loadAxonometric();
  if (mode === "real") {
    const state = evaluate(asset, query, selector);
    const cells = VIEWS.map((v) => sized(writeSvg(depict(state, { ...textlessDepictionOptions("realistic", "light-solid", scale, v), marginMm: 2 })), 520));
    const axo = [[-35, 20], [-145, 20]].map(([azimuthDeg, elevationDeg]) => sized(writeSvg(depict(state, { ...textlessDepictionOptions("realistic", "light-solid", scale, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg }, marginMm: 2 }, {})), 520));
    const png = join(OUT, `b-real-${asset.id}-${scale}${tag}.png`);
    raster(`<html><body style="margin:6px;background:#fff;white-space:nowrap">${cells.join("")}${axo.join("")}</body></html>`, png, 2300, 540);
    console.log(png);
    continue;
  }
  const style = structuredClone((await loadStyles(root)).map((e: any) => e.style).find((s: any) => s.id === "goofy"));
  const missingPens = [50, 100, 200, 500].filter((d) => style.pens[d] === undefined);
  for (const d of missingPens) style.pens[d] = style.pens["50"];
  if (missingPens.length > 0) console.log(`registry: goofy has no pens for ${missingPens.join(", ")} (the 1:50 pens stand in for this check)`);
  const document = flags.has("draft") ? JSON.parse(readFileSync(resolve(flags.get("draft")!), "utf8")) : await readRendition(loaded.categoryFolder, loaded.folder, "goofy", root);
  const rendition = document.rendition;
  const volume = rendition.volumes[scale];
  const key = String(scale);
  console.log(`== ${asset.id} 1:${scale} ${query.kind === "pose" ? query.pose : `${query.clip}@${query.timeS}`} == shapes ${VIEWS.map((v) => rendition.representations[key].geometry[v].length).join(" / ")} solids ${volume.body.length}`);
  const issues = (validateRendition(asset, style, rendition) as any[]).filter((i) => i.path.includes(`.${key}`) || !/\.(50|100|200|500)/u.test(i.path));
  console.log(issues.length === 0 ? "validateRendition: ok" : `validateRendition: ${issues.length} issue(s)`);
  for (const i of issues.slice(0, 25)) console.log(`  ${i.code} ${i.path}: ${i.message.en.slice(0, 260)}`);
  const clone = structuredClone(asset);
  clone.volumes[key] = { ...clone.volumes[key], body: volume.body.map(({ swatch: _s, ...solid }: any) => solid), thermal: [], structure: [] };
  const kernel = (volumeIssues(clone) as any[]).filter((i) => i.path.startsWith(`volumes.${key}.body`));
  console.log(kernel.length === 0 ? "kernel body validators: ok" : `kernel body validators: ${kernel.length} issue(s)`);
  for (const i of kernel.slice(0, 25)) console.log(`  ${i.code} ${i.path}: ${i.message.en.slice(0, 260)}`);
  const styling = { style, rendition };
  const restOf = (a: any): any => { const c = structuredClone(a); c.poses.push({ ...structuredClone(c.poses[0]), id: "rest-preview", bones: {}, ground: undefined, contacts: undefined }); return evaluate(c, { kind: "pose", pose: "rest-preview" }, selector); };
  type Soup = { vertices: Float64Array; indices: Uint32Array; part: Uint32Array; parts: { id: string; kind: string; role: string }[] };
  const soupOf = (a: any, state: any): Soup => {
    const slots = new Slots();
    const mm = scale / 1000;
    const frame = frameDataOf({ asset: a, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(a.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfacesAt(a, scale, "body")) } }, slots }, state, {});
    return poseSoup(a, frame, slots.map, scale, "body");
  };
  const world = (s: Soup, i: number): [number, number, number] => [s.vertices[3 * i + 2]!, s.vertices[3 * i + 1]!, s.vertices[3 * i]!];
  const boxOf = (s: Soup): number[] => {
    const b = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
    for (let t = 0; t < s.part.length; t++) {
      const p = s.parts[s.part[t]!]!;
      if (p.kind !== "solid" || p.role === "ground") continue;
      for (let c = 0; c < 3; c++) { const v = world(s, s.indices[3 * t + c]!); for (let a = 0; a < 3; a++) { b[a] = Math.min(b[a]!, v[a]!); b[a + 3] = Math.max(b[a + 3]!, v[a]!); } }
    }
    return b;
  };
  const envelope = (label: string, styled: number[], real: number[]): void => console.log(`3D envelope ${label}: ` + ["x", "y", "z"].map((n, a) => { const d = Math.max(Math.abs(styled[a]! - real[a]!), Math.abs(styled[a + 3]! - real[a + 3]!)) / (real[a + 3]! - real[a]!); return `${n} ${styled[a]!.toFixed(3)}..${styled[a + 3]!.toFixed(3)} (real ${real[a]!.toFixed(3)}..${real[a + 3]!.toFixed(3)}) ${(d * 100).toFixed(1)} %${d > style.envelope.tolerance ? " ENVELOPE!" : ""}`; }).join(" | "));
  const state = evaluate(clone, query, selector);
  const realState = evaluate(asset, query, selector);
  const styled2d = evaluate(asset, query, selector, styling);
  const soup = soupOf(clone, state);
  envelope("pose", boxOf(soup), boxOf(soupOf(asset, realState)));
  envelope("rest", boxOf(soupOf(clone, restOf(clone))), boxOf(soupOf(asset, restOf(asset))));
  const AXES = { elevation: [0, 1], front: [2, 1], plan: [0, 2] } as const;
  const swatchColour = (s: string): string => style.swatches[s]?.light ?? "#ff00ff";
  const silhouette = (view: (typeof VIEWS)[number]): string => {
    const k = 400;
    const [px, py] = AXES[view];
    const shapes = (styled2d.shapes[view] as any[]).filter((e) => e.shape.role !== "ground");
    const tris: number[][] = [];
    const sil = [Infinity, Infinity, -Infinity, -Infinity];
    for (let t = 0; t < soup.part.length; t++) {
      const p = soup.parts[soup.part[t]!]!;
      if (p.kind !== "solid" || p.role === "ground") continue;
      const pts = [0, 1, 2].map((c) => world(soup, soup.indices[3 * t + c]!)).map((v) => [v[px]!, v[py]!]);
      const area = (pts[1]![0]! - pts[0]![0]!) * (pts[2]![1]! - pts[0]![1]!) - (pts[2]![0]! - pts[0]![0]!) * (pts[1]![1]! - pts[0]![1]!);
      if (Math.abs(area) < 1e-12) continue;
      if (area > 0) pts.reverse();
      tris.push(pts.flat());
      for (const q of pts) { sil[0] = Math.min(sil[0]!, q[0]!); sil[1] = Math.min(sil[1]!, q[1]!); sil[2] = Math.max(sil[2]!, q[0]!); sil[3] = Math.max(sil[3]!, q[1]!); }
    }
    const two = boxOfShapes(styled2d, view), real = boxOfShapes(realState, view);
    const dev = (a: number[], b: number[]): number => Math.max(Math.abs(a[0]! - b[0]!) / (b[2]! - b[0]!), Math.abs(a[2]! - b[2]!) / (b[2]! - b[0]!), Math.abs(a[1]! - b[1]!) / (b[3]! - b[1]!), Math.abs(a[3]! - b[3]!) / (b[3]! - b[1]!));
    console.log(`${view}: 2D box ${two.map((n) => n.toFixed(3)).join(" ")} real ${real.map((n) => n.toFixed(3)).join(" ")} | 2D vs real ${(dev(two, real) * 100).toFixed(1)} %${dev(two, real) > style.envelope.tolerance ? " ENVELOPE!" : ""} | 3D vs 2D ${(dev(sil, two) * 100).toFixed(1)} %${dev(sil, two) > 0.05 ? " SILHOUETTE!" : ""}`);
    const lo = [Math.min(sil[0]!, two[0]!, real[0]!), Math.min(sil[1]!, two[1]!, real[1]!)], hi = [Math.max(sil[2]!, two[2]!, real[2]!), Math.max(sil[3]!, two[3]!, real[3]!)];
    const X = (x: number) => ((x - lo[0]!) * k + 8).toFixed(1), Y = (y: number) => ((hi[1]! - y) * k + 8).toFixed(1);
    const d = (rings: any[][], closed: boolean): string => rings.map((r) => "M" + r.map((q) => `${X(q.x)} ${Y(q.y)}`).join("L") + (closed ? "Z" : "")).join("");
    const fills = shapes.map((e) => `<path d="${d(e.rings, e.closed && e.shape.filled)}" fill="${e.shape.filled ? swatchColour(e.shape.swatch) : "none"}" fill-rule="evenodd" stroke="${style.ink.light}" stroke-width="1"/>`).join("");
    const mask = `<path d="${tris.map((t) => `M${X(t[0]!)} ${Y(t[1]!)}L${X(t[2]!)} ${Y(t[3]!)}L${X(t[4]!)} ${Y(t[5]!)}Z`).join("")}" fill="#ff00aa" fill-rule="nonzero" opacity="0.4"/>`;
    const frame = `<rect x="${X(real[0]!)}" y="${Y(real[3]!)}" width="${((real[2]! - real[0]!) * k).toFixed(1)}" height="${((real[3]! - real[1]!) * k).toFixed(1)}" fill="none" stroke="#0a0" stroke-dasharray="4 3"/>`;
    const w = (hi[0]! - lo[0]!) * k + 16, h = (hi[1]! - lo[1]!) * k + 16;
    return `<svg xmlns="http://www.w3.org/2000/svg" width="${w.toFixed(0)}" height="${h.toFixed(0)}" viewBox="0 0 ${w.toFixed(0)} ${h.toFixed(0)}"><rect width="100%" height="100%" fill="#fff"/>${fills}${mask}${frame}</svg>`;
  };
  const swatchOfSolid = new Map<string, string>(volume.body.map((s: any) => [s.id, s.swatch]));
  const tonesOf = new Map<string, number>(volume.body.map((s: any) => [s.id, s.tone]));
  const axonometric = (azimuthDeg: number, elevationDeg: number): string => {
    const scene = depict(state, { ...textlessDepictionOptions("realistic", "light-solid", scale, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg }, marginMm: 2 }, {});
    const painted = (fill: { color: string }, id: string): string => {
      const tone = tonesOf.get(id), swatch = swatchOfSolid.get(id);
      if (tone === undefined || swatch === undefined) return fill.color;
      const base = toneColour("light", tone);
      for (let band = 0; band < BANDS; band++) if (shaded(base, band) === fill.color) return shaded(swatchColour(swatch), band);
      return swatchColour(swatch);
    };
    return writeSvg({ ...scene, background: style.paper.light, layers: scene.layers.map((layer: any) => ({ ...layer, items: layer.items.map((item: any) => {
      if (item.kind !== "path") return item;
      const m = /^shape:(.+?)(?::band-\d)?$/u.exec(item.id);
      if (m !== null && item.fill !== undefined) { const color = painted(item.fill, m[1]!); return { ...item, fill: { ...item.fill, color }, ...(item.stroke === undefined ? {} : { stroke: { ...item.stroke, color } }) }; }
      return item.stroke === undefined ? item : { ...item, stroke: { ...item.stroke, color: style.ink.light } };
    }) })) });
  };
  const drawn = VIEWS.map((v) => writeSvg(depict(styled2d, { ...textlessDepictionOptions("goofy", "light-solid", scale, v), marginMm: 2 })));
  const mmOf = (svg: string): number => Number(/viewBox="0 0 ([\d.]+) ([\d.]+)"/u.exec(svg)![2]);
  const row1 = drawn.map((s) => sized(s, 500)).join("") + drawn.map((s) => sized(s, Math.round(mmOf(s) * 3.78))).join("");
  const row2 = VIEWS.map((v) => sized(silhouette(v), 500)).join("") + [[-35, 20], [-145, 20], [35, 65]].map(([a, e]) => sized(axonometric(a!, e!), 500)).join("");
  const png = join(OUT, `b-look-${asset.id}-${scale}${tag}.png`);
  raster(`<html><body style="margin:6px;background:#fff"><div style="white-space:nowrap">${row1}</div><div style="white-space:nowrap">${row2}</div></body></html>`, png, 2500, 1040);
  console.log(png);
}
