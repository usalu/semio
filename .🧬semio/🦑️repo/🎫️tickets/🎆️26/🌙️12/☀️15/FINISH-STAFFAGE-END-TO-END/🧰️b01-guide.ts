/** 🦴️ Guide for the b01 modeller (measuring only, it authors nothing): for one asset at one scale the rest frame of every bone and, for the realistic body and the five styled bodies,
 * per solid its rest box, the convex outline it casts in each view, how much of it is seen, and the paint order far to near of each view (from a depth raster of the rest pose).
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- 🧰️b01-guide.ts <category/slug> <scale> <out.json>`
 * Frames: paper coordinates are elevation (ahead, up), front (left, up), plan (ahead, left).
 */
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "../../../../../../..");
const S = join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(path).href);
const { restFrames } = await load(join(S, "🔨️modules/🦴️rig/🟦️.ts"));
const { restWorldMatrices, tessellateSolid, transformPoint } = await load(join(ROOT, "🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts"));
const { skeletonOf } = await load(join(S, "🔨️modules/🧊️volume/🦴️skeleton/🟦️.ts"));
const { solidOf } = await load(join(S, "🔨️modules/🧊️volume/🧊️solids/🟦️.ts"));
const JOBS: [string, string, string][] = process.argv.length > 5 ? JSON.parse(readFileSync(process.argv[2]!, "utf8")) : existsSync(join(dirname(process.argv[4]!), "b01-jobs.json")) ? JSON.parse(readFileSync(join(dirname(process.argv[4]!), "b01-jobs.json"), "utf8")) : [process.argv.slice(2, 5) as [string, string, string]];
const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
const quality = { chordM: 0.0005, minSegments: 16, maxSegments: 64 };
type P3 = [number, number, number];
/** Triangles of one solid at rest as [ahead, up, left] points. */
function mesh(asset: any, world: any, solid: any): P3[][] {
  const { swatch: _s, ...plain } = solid;
  const weighted = (plain.weights ?? []).some((w: any) => w.weight > 0);
  const g = tessellateSolid(solidOf(plain, "m"), quality, weighted ? world.get(plain.bone) : IDENTITY);
  const m = weighted ? IDENTITY : world.get(plain.bone);
  const pts: P3[] = [];
  for (let i = 0; i < g.positions.length; i += 3) { const p = transformPoint(m, [g.positions[i], g.positions[i + 1], g.positions[i + 2]]); pts.push([p[2], p[1], p[0]]); }
  const tris: P3[][] = [];
  if (g.indices) for (let i = 0; i < g.indices.length; i += 3) tris.push([pts[g.indices[i]]!, pts[g.indices[i + 1]]!, pts[g.indices[i + 2]]!]);
  else for (let i = 0; i < pts.length; i += 3) tris.push([pts[i]!, pts[i + 1]!, pts[i + 2]!]);
  return tris;
}
const VIEWS = { elevation: (p: P3) => [p[0], p[1], -p[2]], front: (p: P3) => [p[2], p[1], p[0]], plan: (p: P3) => [p[0], p[2], p[1]] } as const;
function hull(points: number[][]): number[][] {
  const p = [...points].sort((a, b) => a[0]! - b[0]! || a[1]! - b[1]!);
  const cross = (o: number[], a: number[], b: number[]): number => (a[0]! - o[0]!) * (b[1]! - o[1]!) - (a[1]! - o[1]!) * (b[0]! - o[0]!);
  const lower: number[][] = [];
  for (const q of p) { while (lower.length >= 2 && cross(lower[lower.length - 2]!, lower[lower.length - 1]!, q) <= 1e-12) lower.pop(); lower.push(q); }
  const upper: number[][] = [];
  for (const q of p.reverse()) { while (upper.length >= 2 && cross(upper[upper.length - 2]!, upper[upper.length - 1]!, q) <= 1e-12) upper.pop(); upper.push(q); }
  return [...lower.slice(0, -1), ...upper.slice(0, -1)];
}
const r5 = (n: number): number => Math.round(n * 1e5) / 1e5;
function guide(asset: any, world: any, body: any[]): unknown {
  const solids = body.filter((s) => s.role !== "ground").map((s) => ({ id: s.id as string, tris: mesh(asset, world, s) }));
  const all = solids.flatMap((s) => s.tris.flat());
  const box = [0, 1, 2].flatMap((a) => [Math.min(...all.map((p) => p[a]!))]).concat([0, 1, 2].map((a) => Math.max(...all.map((p) => p[a]!))));
  const result: any = { box: box.map(r5), solids: {}, order: {}, area: {} };
  for (const s of solids) { const pts = s.tris.flat(); result.solids[s.id] = { box: [0, 1, 2].map((a) => r5(Math.min(...pts.map((p) => p[a]!)))).concat([0, 1, 2].map((a) => r5(Math.max(...pts.map((p) => p[a]!))))), hull: {}, seen: {} }; }
  for (const [view, project] of Object.entries(VIEWS)) {
    const flat = solids.map((s) => s.tris.map((t) => t.map((p) => project(p))));
    const xs = flat.flat(2).map((p) => p[0]!), ys = flat.flat(2).map((p) => p[1]!);
    const minX = Math.min(...xs), minY = Math.min(...ys), w = Math.max(...xs) - minX, h = Math.max(...ys) - minY;
    const cell = Math.max(w, h) / 420, nx = Math.ceil(w / cell) + 2, ny = Math.ceil(h / cell) + 2;
    const depth = solids.map(() => new Float32Array(nx * ny).fill(-Infinity));
    flat.forEach((tris, k) => {
      const d = depth[k]!;
      for (const [a, b, c] of tris as number[][][]) {
        const x0 = Math.max(0, Math.floor((Math.min(a![0]!, b![0]!, c![0]!) - minX) / cell)), x1 = Math.min(nx - 1, Math.ceil((Math.max(a![0]!, b![0]!, c![0]!) - minX) / cell));
        const y0 = Math.max(0, Math.floor((Math.min(a![1]!, b![1]!, c![1]!) - minY) / cell)), y1 = Math.min(ny - 1, Math.ceil((Math.max(a![1]!, b![1]!, c![1]!) - minY) / cell));
        const den = (b![1]! - c![1]!) * (a![0]! - c![0]!) + (c![0]! - b![0]!) * (a![1]! - c![1]!);
        if (Math.abs(den) < 1e-18) continue;
        for (let j = y0; j <= y1; j++) for (let i = x0; i <= x1; i++) {
          const px = minX + (i + 0.5) * cell, py = minY + (j + 0.5) * cell;
          const l1 = ((b![1]! - c![1]!) * (px - c![0]!) + (c![0]! - b![0]!) * (py - c![1]!)) / den, l2 = ((c![1]! - a![1]!) * (px - c![0]!) + (a![0]! - c![0]!) * (py - c![1]!)) / den, l3 = 1 - l1 - l2;
          if (l1 < -1e-9 || l2 < -1e-9 || l3 < -1e-9) continue;
          const z = l1 * a![2]! + l2 * b![2]! + l3 * c![2]!;
          if (z > d[j * nx + i]!) d[j * nx + i] = z;
        }
      }
    });
    const n = solids.length, front = Array.from({ length: n }, () => new Float64Array(n)), area = new Float64Array(n), seen = new Float64Array(n);
    let union = 0;
    for (let c = 0; c < nx * ny; c++) {
      const here: number[] = [];
      for (let k = 0; k < n; k++) if (depth[k]![c]! > -Infinity) { here.push(k); area[k]!++; }
      if (here.length === 0) continue;
      union++;
      here.sort((p, q) => depth[q]![c]! - depth[p]![c]!);
      seen[here[0]!]!++;
      for (let i = 0; i < here.length; i++) for (let j = i + 1; j < here.length; j++) front[here[i]!]![here[j]!]!++;
    }
    const left = new Set(solids.map((_, k) => k)), order: string[] = [];
    while (left.size > 0) {
      let best = -1, bestCost = Infinity;
      for (const k of left) { let cost = 0; for (const t of left) if (t !== k) cost += front[k]![t]! - front[t]![k]! * 1e-6; cost -= area[k]! * 1e-9; if (cost < bestCost) { bestCost = cost; best = k; } }
      left.delete(best); order.push(solids[best]!.id);
    }
    result.order[view] = order;
    result.area[view] = r5(union * cell * cell);
    solids.forEach((s, k) => { result.solids[s.id].hull[view] = hull(flat[k]!.flat().map((p) => [p[0]!, p[1]!])).map((p) => p.map(r5)); result.solids[s.id].seen[view] = area[k]! === 0 ? 0 : Math.round((seen[k]! / area[k]!) * 100) / 100; });
  }
  return result;
}
for (const [slug, scale, out] of JOBS) {
  if (existsSync(out)) { console.log("kept", out); continue; }
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", slug, "🔣️.json"), "utf8")).asset;
  const frames = Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([id, f]: [string, any]) => [id, f.frame]));
  const world = restWorldMatrices(skeletonOf(asset));
  const bodies: Record<string, unknown> = { realistic: guide(asset, world, asset.volumes[scale].body) };
  for (const style of ["goofy", "aquarell", "manga", "futuristic", "retro"]) {
    const file = join(S, "🗂️catalog", slug, "🎭️styles", style, "🔣️.json");
    if (!existsSync(file)) continue;
    const body = JSON.parse(readFileSync(file, "utf8")).rendition.volumes?.[scale]?.body;
    if (body !== undefined) bodies[style] = guide(asset, world, body);
  }
  writeFileSync(out, JSON.stringify({ slug, scale, frames, bodies }));
  console.log(slug, scale, "bones", Object.keys(frames).length, Object.entries(bodies).map(([k, v]: [string, any]) => `${k} ${Object.keys(v.solids).length} box ${JSON.stringify(v.box)}`).join(" | "));
}
