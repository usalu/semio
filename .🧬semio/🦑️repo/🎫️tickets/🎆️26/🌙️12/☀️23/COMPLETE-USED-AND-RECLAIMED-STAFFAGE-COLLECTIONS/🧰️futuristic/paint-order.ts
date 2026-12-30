/** 🪟️ The paint order of a futuristic drawing derived from its own 3D body: which plate hides which is measured per pixel in every view, so tilted plates, marks and panes are ranked right.
 *
 * Run through `../slot.py`: `bun paint-order.ts <slug> [--write] [--file <rendition>]`. Prints per scale the visible area painted with a wrong swatch, in the default pose and the worst other pose; `--write` first replaces the `z` of the shapes.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, "🔨️modules", path)).href);
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles } = await load("🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🧮️evaluation/🟦️.ts");
const { depthOrder } = await load("🎨️depiction/🧊️depth/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { Slots, frameDataOf } = await load("🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🎨️depiction/🏗️structural-view/🟦️.ts");

const VIEWS = { elevation: { a: 0, b: 1, d: 2, near: -1 }, front: { a: 2, b: 1, d: 0, near: 1 }, plan: { a: 0, b: 2, d: 1, near: 1 } } as const;
type View = keyof typeof VIEWS;
const RESOLUTION = 320;
const TOLERANCE_M = 0.0004;
const HOME_WEIGHT = 8;
const slug = process.argv[2]!;
const write = process.argv.includes("--write");
const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((entry: any) => entry.asset.id === slug);
if (loaded === undefined) throw new Error(`unknown asset "${slug}" / unbekanntes Asset "${slug}"`);
const asset = loaded.asset;
const at = process.argv.indexOf("--file");
const file = at > 0 ? resolve(process.argv[at + 1]!) : join(S, "🗂️catalog", loaded.categoryFolder, loaded.folder, "🎭️styles/futuristic/🔣️.json");
const text = readFileSync(file, "utf8");
const rendition = JSON.parse(text).rendition;
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((entry: any) => entry.style).find((entry: any) => entry.id === "futuristic");

type Layer = { readonly x0: number; readonly y0: number; readonly w: number; readonly h: number; readonly depth: Float32Array };

/** 🧱️ One depth map per solid of a view, nearer is larger. */
function layersOf(soup: any, view: View): Map<string, Layer> {
  const { a, b, d, near } = VIEWS[view];
  const at = (index: number): number[] => [soup.vertices[3 * index + 2], soup.vertices[3 * index + 1], soup.vertices[3 * index]];
  const triangles = new Map<string, number[][][]>();
  let [low, side, high, top] = [Infinity, Infinity, -Infinity, -Infinity];
  for (let t = 0; t < soup.part.length; t++) {
    const part = soup.parts[soup.part[t]];
    if (part.kind !== "solid") continue;
    const corners = [0, 1, 2].map((c) => at(soup.indices[3 * t + c])).map((p) => [p[a]!, p[b]!, near * p[d]!]);
    for (const p of corners) [low, side, high, top] = [Math.min(low, p[0]!), Math.min(side, p[1]!), Math.max(high, p[0]!), Math.max(top, p[1]!)];
    if (!triangles.has(part.id)) triangles.set(part.id, []);
    triangles.get(part.id)!.push(corners);
  }
  const k = RESOLUTION / Math.max(high - low, top - side);
  const layers = new Map<string, Layer>();
  for (const [id, list] of triangles) {
    const points = list.flat().map((p) => [(p[0]! - low) * k, (p[1]! - side) * k]);
    const x0 = Math.floor(Math.min(...points.map((p) => p[0]!)));
    const y0 = Math.floor(Math.min(...points.map((p) => p[1]!)));
    const w = Math.ceil(Math.max(...points.map((p) => p[0]!))) - x0 + 1;
    const h = Math.ceil(Math.max(...points.map((p) => p[1]!))) - y0 + 1;
    const depth = new Float32Array(w * h).fill(-Infinity);
    for (const corners of list) {
      const [p, q, r] = corners.map((c) => [(c[0]! - low) * k - x0, (c[1]! - side) * k - y0, c[2]!]) as [number[], number[], number[]];
      const area = (q[0]! - p[0]!) * (r[1]! - p[1]!) - (r[0]! - p[0]!) * (q[1]! - p[1]!);
      if (Math.abs(area) < 1e-9) continue;
      for (let y = Math.max(0, Math.floor(Math.min(p[1]!, q[1]!, r[1]!))); y <= Math.min(h - 1, Math.max(p[1]!, q[1]!, r[1]!)); y++)
        for (let x = Math.max(0, Math.floor(Math.min(p[0]!, q[0]!, r[0]!))); x <= Math.min(w - 1, Math.max(p[0]!, q[0]!, r[0]!)); x++) {
          const [cx, cy] = [x + 0.5, y + 0.5];
          const u = ((cx - p[0]!) * (r[1]! - p[1]!) - (r[0]! - p[0]!) * (cy - p[1]!)) / area;
          const v = ((q[0]! - p[0]!) * (cy - p[1]!) - (cx - p[0]!) * (q[1]! - p[1]!)) / area;
          if (u < -1e-6 || v < -1e-6 || u + v > 1 + 1e-6) continue;
          const z = p[2]! + u * (q[2]! - p[2]!) + v * (r[2]! - p[2]!);
          if (z > depth[y * w + x]!) depth[y * w + x] = z;
        }
    }
    layers.set(id, { x0, y0, w, h, depth });
  }
  return layers;
}

/** ⚖️ For every pixel the front solid has to be painted after each solid of another swatch it hides: the number of such pixels per pair `[front][hidden]`. */
function demands(layers: Map<string, Layer>, shapes: readonly any[]): number[][] {
  const width = RESOLUTION + 4;
  const front = new Float32Array(width * width).fill(-Infinity);
  const owner = new Int32Array(width * width).fill(-1);
  const each = (visit: (index: number, cell: number, z: number) => void): void => shapes.forEach((shape, index) => {
    const layer = layers.get(shape.id)!;
    for (let y = 0; y < layer.h; y++)
      for (let x = 0; x < layer.w; x++) {
        const z = layer.depth[y * layer.w + x]!;
        if (z !== -Infinity) visit(index, (y + layer.y0) * width + x + layer.x0, z);
      }
  });
  each((index, cell, z) => { if (z > front[cell]!) { front[cell] = z; owner[cell] = index; } });
  const counts = shapes.map(() => new Array<number>(shapes.length).fill(0));
  each((index, cell, z) => { if (owner[cell] !== index && front[cell]! - z > TOLERANCE_M && shapes[owner[cell]!].swatch !== shapes[index].swatch) counts[owner[cell]!]![index]!++; });
  return counts;
}

/** 🎨️ Share of the drawn area whose front swatch in paint order differs from the front swatch of the body. */
function wrong(layers: Map<string, Layer>, painted: readonly any[]): number {
  const width = RESOLUTION + 4;
  const paint: (string | undefined)[] = new Array(width * width);
  const truth: (string | undefined)[] = new Array(width * width);
  const front = new Float32Array(width * width).fill(-Infinity);
  for (const shape of painted) {
    const layer = layers.get(shape.id);
    if (layer === undefined || shape.filled === false) continue;
    for (let y = 0; y < layer.h; y++)
      for (let x = 0; x < layer.w; x++) {
        const z = layer.depth[y * layer.w + x]!;
        if (z === -Infinity) continue;
        const cell = (y + layer.y0) * width + x + layer.x0;
        paint[cell] = shape.swatch;
        if (z > front[cell]! + TOLERANCE_M || (z > front[cell]! - TOLERANCE_M)) { front[cell] = Math.max(front[cell]!, z); truth[cell] = shape.swatch; }
      }
  }
  let [area, bad] = [0, 0];
  for (let cell = 0; cell < paint.length; cell++) if (paint[cell] !== undefined) { area++; if (paint[cell] !== truth[cell]) bad++; }
  return bad / area;
}

const lines = text.split("\n");
for (const scale of ["50", "100", "200", "500"]) {
  const drawing = rendition.representations[scale];
  if (drawing === undefined) continue;
  const denominator = Number(scale);
  const clone = structuredClone(asset);
  clone.volumes[scale] = { ...clone.volumes[scale], body: rendition.volumes[scale].body.map(({ swatch: _swatch, ...solid }: any) => solid), thermal: [], structure: [] };
  for (const view of ["elevation", "front", "plan"]) clone.representations[scale].geometry[view] = clone.representations[scale].geometry[view].filter((shape: any) => shape.kind !== "body");
  const stateOf = (pose: string): any => evaluate(clone, { kind: "pose", pose }, { kind: "scale", scale: { denominator } });
  const mm = denominator / 1000;
  const surfaces = surfacesAt(clone, denominator, "body");
  const soupOf = (state: any): any => {
    const slots = new Slots();
    const frame = frameDataOf({ asset: clone, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(clone.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfaces) } }, slots }, state, {});
    return poseSoup(clone, frame, slots.map, denominator, "body");
  };
  const report: string[] = [];
  const home = asset.presentation.defaultPose;
  const poses = [home, ...asset.poses.map((pose: any) => pose.id).filter((id: string) => id !== home)];
  const scenes = poses.map((pose: string) => { return { pose, state: evaluate(clone, { kind: "pose", pose }, { kind: "scale", scale: { denominator } }, { style, rendition }), soup: soupOf(stateOf(pose)) }; });
  for (const view of ["elevation", "front", "plan"] as const) {
    const drawn = new Map<any, Map<string, any>>(scenes.map((scene: any) => [scene.state, new Map(scene.state.shapes[view].map((item: any) => [item.shape.id, item]))]));
    const evaluated = (state: any, shape: any): any => ({ ...drawn.get(state)!.get(shape.id), shape });
    const sorted = (): any[] => drawing.geometry[view].map((shape: any, index: number) => ({ shape, index })).sort((p: any, q: any) => p.shape.z - q.shape.z || p.index - q.index).map((entry: any) => entry.shape);
    const all = scenes.map((scene: any) => ({ ...scene, layers: layersOf(scene.soup, view) }));
    const measure = (scene: any): number => { const items = sorted(); return wrong(scene.layers, depthOrder(scene.state, view, items.map((shape) => evaluated(scene.state, shape))).map((i: number) => items[i])); };
    const before = measure(all[0]);
    const score = (): number => all.reduce((sum: number, scene: any, index: number) => sum + measure(scene) * (index === 0 ? HOME_WEIGHT : 1), 0);
    if (write) {
      const known = sorted().filter((shape) => all[0]!.layers.has(shape.id) && shape.role !== "ground" && shape.filled !== false);
      const authored = known.map((shape) => shape.z);
      const old = score();
      const after = known.map(() => new Array<number>(known.length).fill(0));
      all.forEach(({ layers, state }: any, index: number) => {
        const counts = demands(layers, known);
        const keeps = (first: number, second: number): boolean => depthOrder(state, view, [evaluated(state, known[first]), evaluated(state, known[second])])[0] === 0;
        for (let i = 0; i < known.length; i++)
          for (let j = 0; j < known.length; j++) {
            const weight = counts[i]![j]! * (index === 0 ? HOME_WEIGHT : 1);
            if (weight === 0) continue;
            const [plain, turned] = [keeps(j, i), !keeps(i, j)];
            if (plain && !turned) after[i]![j]! += weight;
            else if (turned && !plain) after[j]![i]! += weight;
          }
      });
      const open = new Set(known.keys());
      let rank = 0;
      while (open.size > 0) {
        let [pick, cost] = [-1, Infinity];
        for (const i of open) {
          let waiting = 0;
          for (const j of open) waiting += Math.max(0, after[i]![j]! - after[j]![i]!);
          if (waiting < cost) [pick, cost] = [i, waiting];
        }
        open.delete(pick);
        known[pick].z = Math.round((20 + 0.05 * rank++) * 100) / 100;
      }
      if (score() >= old) known.forEach((shape, index) => { shape.z = authored[index]; });
    }
    const [after, ...others] = all.map(measure) as [number, ...number[]];
    const worst = Math.max(0, ...others);
    report.push(`${view} ${write ? `${(100 * before).toFixed(1)} -> ` : ""}${(100 * after).toFixed(1)} % (worst pose ${(100 * worst).toFixed(1)} % ${poses[1 + others.indexOf(worst)] ?? "-"})`);
  }
  console.log(`${slug} 1:${scale} wrong swatch: ${report.join(" | ")}`);
}
if (write) {
  let scale = "";
  let view = "";
  const cursor = new Map<string, number>();
  const end = lines.findIndex((line) => line.startsWith('    "volumes": {'));
  for (let i = 0; i < end; i++) {
    const denominator = /"denominator": (\d+)/u.exec(lines[i]!);
    if (denominator !== null) scale = denominator[1]!;
    const heading = /^\s*"(elevation|front|plan)": \[/u.exec(lines[i]!);
    if (heading !== null) view = heading[1]!;
    if (!/^\s*\{"id": /u.test(lines[i]!)) continue;
    const key = `${scale}/${view}`;
    const index = cursor.get(key) ?? 0;
    cursor.set(key, index + 1);
    const shape = rendition.representations[scale].geometry[view][index];
    if (!lines[i]!.includes(`"id": "${shape.id}"`)) throw new Error(`line ${i + 1} is not shape ${shape.id} / Zeile ${i + 1} ist nicht Form ${shape.id}`);
    lines[i] = lines[i]!.replace(/"z": -?[\d.]+/u, `"z": ${shape.z}`);
  }
  writeFileSync(file, lines.join("\n"));
}
