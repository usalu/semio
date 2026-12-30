/** 📏️ Visible area painted wrongly: the 3D body of every drawn shape is rasterised per view, and the look painted on top of each pixel is compared with the look of the nearest body (idea of `../🧰️futuristic/paint-order.ts`).
 *
 * `bun area.ts <slug…> [--order <module>] [--styles a,b] [--scales 50,200] [--poses a,b] [--list]`
 */
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { VIEWS, drawings, evaluate, files, itemsOf, load } from "./common.ts";

const { poseSoup, surfacesAt } = await load("🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { Slots, frameDataOf } = await load("🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🎨️depiction/🏗️structural-view/🟦️.ts");

const flag = (name: string): string | undefined => { const at = process.argv.indexOf(`--${name}`); return at > 0 ? process.argv[at + 1] : undefined; };
const orderPath = flag("order");
const { depthOrder } = orderPath === undefined ? await load("🎨️depiction/🧊️depth/🟦️.ts") : await import(pathToFileURL(resolve(orderPath)).href);
const slugs = process.argv.slice(2).filter((a, i, all) => !a.startsWith("--") && !all[i - 1]?.match(/^--(order|styles|scales|poses)$/u));
const AXES = { elevation: { a: 0, b: 1, d: 2, near: -1 }, front: { a: 2, b: 1, d: 0, near: 1 }, plan: { a: 0, b: 2, d: 1, near: 1 } } as const;
const RESOLUTION = 320;
const WIDTH = RESOLUTION + 4;
const TOLERANCE_M = 0.0004;

function layersOf(soup: any, view: keyof typeof AXES, groups: ReadonlyMap<string, string[]>): Map<string, Map<number, number>> {
  const { a, b, d, near } = AXES[view];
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
  const layers = new Map<string, Map<number, number>>();
  for (const [shape, solids] of groups) {
    const layer = new Map<number, number>();
    for (const corners of solids.flatMap((id) => triangles.get(id) ?? [])) {
      const [p, q, r] = corners.map((c) => [(c[0]! - low) * k, (c[1]! - side) * k, c[2]!]) as [number[], number[], number[]];
      const area = (q[0]! - p[0]!) * (r[1]! - p[1]!) - (r[0]! - p[0]!) * (q[1]! - p[1]!);
      if (Math.abs(area) < 1e-9) continue;
      for (let y = Math.max(0, Math.floor(Math.min(p[1]!, q[1]!, r[1]!))); y <= Math.max(p[1]!, q[1]!, r[1]!); y++)
        for (let x = Math.max(0, Math.floor(Math.min(p[0]!, q[0]!, r[0]!))); x <= Math.max(p[0]!, q[0]!, r[0]!); x++) {
          const [cx, cy] = [x + 0.5, y + 0.5];
          const u = ((cx - p[0]!) * (r[1]! - p[1]!) - (r[0]! - p[0]!) * (cy - p[1]!)) / area;
          const v = ((q[0]! - p[0]!) * (cy - p[1]!) - (cx - p[0]!) * (q[1]! - p[1]!)) / area;
          if (u < -1e-6 || v < -1e-6 || u + v > 1 + 1e-6) continue;
          const z = p[2]! + u * (q[2]! - p[2]!) + v * (r[2]! - p[2]!);
          if (z > (layer.get(y * WIDTH + x) ?? -Infinity)) layer.set(y * WIDTH + x, z);
        }
    }
    layers.set(shape, layer);
  }
  return layers;
}

function wrong(layers: Map<string, Map<number, number>>, painted: readonly any[], look: (shape: any) => string): number {
  const paint = new Map<number, string>();
  const front = new Map<number, { z: number; looks: Set<string> }>();
  for (const shape of painted) {
    const layer = layers.get(shape.id);
    if (layer === undefined || shape.filled === false || shape.role === "ground") continue;
    for (const [cell, z] of layer) {
      paint.set(cell, look(shape));
      const known = front.get(cell);
      if (known === undefined || z > known.z + TOLERANCE_M) front.set(cell, { z, looks: new Set([look(shape)]) });
      else if (z > known.z - TOLERANCE_M) known.looks.add(look(shape));
    }
  }
  let bad = 0;
  for (const [cell, painted] of paint) if (!front.get(cell)!.looks.has(painted)) bad++;
  return paint.size === 0 ? 0 : bad / paint.size;
}

export async function measure(slug: string): Promise<void> {
  const loaded = (await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((entry: any) => entry.asset.id === slug);
  const asset = loaded.asset;
  for (const { id, styling } of (await drawings(loaded)).filter((entry) => flag("styles")?.split(",").includes(entry.id) ?? true)) {
    for (const scale of flag("scales")?.split(",") ?? ["50", "100", "200", "500"]) {
      const denominator = Number(scale);
      const volume = styling === undefined ? asset.volumes[scale] : styling.rendition.volumes?.[scale];
      if (volume === undefined) continue;
      const clone = structuredClone(asset);
      clone.volumes[scale] = { ...clone.volumes[scale], body: volume.body.map(({ swatch: _swatch, ...solid }: any) => solid), thermal: [], structure: [] };
      if (styling !== undefined) for (const view of VIEWS) clone.representations[scale].geometry[view] = clone.representations[scale].geometry[view].filter((shape: any) => shape.kind !== "body");
      const selector = { kind: "scale", scale: { denominator } };
      const mm = denominator / 1000;
      const surfaces = surfacesAt(clone, denominator, "body");
      const looks: any = { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfaces) } };
      for (const pose of flag("poses")?.split(",") ?? asset.poses.map((p: any) => p.id)) {
        if (!asset.poses.some((p: any) => p.id === pose)) continue;
        const state = evaluate(asset, { kind: "pose", pose }, selector, styling);
        const posed = evaluate(clone, { kind: "pose", pose }, selector);
        const slots = new Slots();
        const frame = frameDataOf({ asset: clone, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(clone.dimensions.heightM / mm), looks, slots }, posed, {});
        const soup = poseSoup(clone, frame, slots.map, denominator, "body");
        const report = VIEWS.map((view) => {
          const items = itemsOf(state, view);
          const groups = new Map<string, string[]>(items.map((e: any) => [e.shape.id, e.shape.kind === "body" ? e.shape.of : [e.shape.id]]));
          const painted = depthOrder(state, view, items).map((i: number) => items[i].shape);
          const look = (shape: any): string => (styling === undefined ? `${shape.material}|${shape.tone}` : String(shape.swatch ?? `${shape.material}|${shape.tone}`));
          const bad = wrong(layersOf(soup, view, groups), painted, look);
          return `${view} ${(100 * bad).toFixed(1)}`;
        });
        console.log(`${slug} ${id} 1:${scale} ${pose}: ${report.join(" | ")}`);
      }
    }
  }
}
for (const slug of slugs) await measure(slug);
