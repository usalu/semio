/** 🕳️ Finds where the outline of the drawing and of the projected volume of a view are farther apart than a distance and writes a new outline for every drawn filled `path` shape that lies there, one JSON line per shape with its new `d` in the local coordinates of the shape, ready for `apply-rings.py`: `bun slivers.ts <slug> <out.jsonl> "<scale> <pose> <view> <distance m>"...`.
 * A shape that draws solids of its own (the solids named `<shape id>-core` and `<shape id>-l<n>`, a foliage cluster with its core and leaflets) gets their projected outline: the union of the convex outlines of those solids, thinned to a fifteenth of the smallest feature. Any other shape (one crown outline) gets the area between the two outlines taken away where the volume leaves it open (`cut`) or joined where the volume fills it (`add`), traced on the measuring grid. Outer rings run one way and holes the other, so the outline holds under the even-odd and the non-zero rule. Areas under a shape that is no path are reported as `blocked`.
 * @see ./overlay.ts
 * @see ./apply-rings.py */
import { writeFileSync } from "node:fs";
import clipping from "../../../../../../../../node_modules/polygon-clipping";
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { Mask, boundaryOf, measureAsset, project, worldSolids, type Point, type Viewpoint } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

type Shape = { readonly shape: { readonly id: string; readonly kind: string; readonly role: string; readonly filled?: boolean; readonly d?: string }; readonly rings: readonly (readonly Point[])[] };

/** 📏 Squared distance in cells of every cell to the nearest set cell (Felzenszwalb and Huttenlocher, rows then columns). */
function distances(set: Uint8Array, width: number, height: number): Float64Array {
  const out = new Float64Array(width * height);
  const pass = (f: Float64Array, n: number): Float64Array => {
    const [d, v, z] = [new Float64Array(n), new Int32Array(n), new Float64Array(n + 1)];
    let k = 0;
    [z[0], z[1]] = [-Infinity, Infinity];
    for (let q = 1; q < n; q++) {
      let s = 0;
      for (;;) {
        s = (f[q]! + q * q - (f[v[k]!]! + v[k]! * v[k]!)) / (2 * q - 2 * v[k]!);
        if (s > z[k]! || k === 0) break;
        k--;
      }
      if (s <= z[k]!) k = 0;
      else k++;
      [v[k], z[k], z[k + 1]] = [q, k === 0 ? -Infinity : s, Infinity];
    }
    k = 0;
    for (let q = 0; q < n; q++) {
      while (z[k + 1]! < q) k++;
      d[q] = (q - v[k]!) ** 2 + f[v[k]!]!;
    }
    return d;
  };
  const big = 1e12;
  for (let j = 0; j < height; j++) {
    const row = new Float64Array(width);
    for (let i = 0; i < width; i++) row[i] = set[j * width + i] ? 0 : big;
    out.set(pass(row, width), j * width);
  }
  for (let i = 0; i < width; i++) {
    const column = new Float64Array(height);
    for (let j = 0; j < height; j++) column[j] = out[j * width + i]!;
    const d = pass(column, height);
    for (let j = 0; j < height; j++) out[j * width + i] = d[j]!;
  }
  return out;
}

/** ✂️ Douglas-Peucker on an open run of points. */
function simplify(run: readonly Point[], tolerance: number): Point[] {
  if (run.length < 3) return [...run];
  const [a, b] = [run[0]!, run.at(-1)!];
  const length = Math.hypot(b.x - a.x, b.y - a.y) || 1;
  let [worst, at] = [0, 0];
  for (let i = 1; i < run.length - 1; i++) {
    const d = Math.abs((b.x - a.x) * (a.y - run[i]!.y) - (a.x - run[i]!.x) * (b.y - a.y)) / length;
    if (d > worst) [worst, at] = [d, i];
  }
  return worst <= tolerance ? [a, b] : [...simplify(run.slice(0, at + 1), tolerance).slice(0, -1), ...simplify(run.slice(at), tolerance)];
}

/** 🪡 A closed ring thinned in two runs between its first point and the point farthest from it. */
function thin(ring: readonly Point[], tolerance: number): Point[] {
  const apex = ring.reduce((best, p, i) => (Math.hypot(p.x - ring[0]!.x, p.y - ring[0]!.y) > Math.hypot(ring[best]!.x - ring[0]!.x, ring[best]!.y - ring[0]!.y) ? i : best), 0);
  return [...simplify(ring.slice(0, apex + 1), tolerance).slice(0, -1), ...simplify([...ring.slice(apex), ring[0]!], tolerance).slice(0, -1)];
}

/** 🎯 Whether the rings cover the point by the even-odd rule. */
function covers(p: Point, rings: readonly (readonly Point[])[]): boolean {
  let odd = false;
  for (const ring of rings)
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const [a, b] = [ring[i]!, ring[j]!];
      if (a.y > p.y !== b.y > p.y && p.x < ((b.x - a.x) * (p.y - a.y)) / (b.y - a.y) + a.x) odd = !odd;
    }
  return odd;
}

/** 📍 Distance of a point to the edges of rings. */
function toEdges(p: Point, rings: readonly (readonly Point[])[]): number {
  let best = Infinity;
  for (const ring of rings)
    for (let i = 0; i < ring.length; i++) {
      const [a, b] = [ring[i]!, ring[(i + 1) % ring.length]!];
      const [dx, dy] = [b.x - a.x, b.y - a.y];
      const t = Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy || 1)));
      best = Math.min(best, Math.hypot(p.x - a.x - t * dx, p.y - a.y - t * dy));
    }
  return best;
}

/** 🧮 The least-squares affine map of the view plane onto the local plane of a path shape. */
function localOf(s: Shape): { readonly map: (p: Point) => Point; readonly residual: number } {
  const local = [...s.shape.d!.matchAll(/[ML]\s*(-?[\d.e-]+)[\s,]+(-?[\d.e-]+)/gu)].map((p) => ({ x: Number(p[1]), y: Number(p[2]) }));
  const world = s.rings.flat();
  if (local.length !== world.length || /[^MLZ\s\d.e-]/u.test(s.shape.d!)) throw new Error(`${s.shape.id}: ${local.length} path points, ${world.length} evaluated points, or curve commands`);
  const n = world.length;
  const mean = (list: readonly Point[]): Point => ({ x: list.reduce((t, p) => t + p.x, 0) / n, y: list.reduce((t, p) => t + p.y, 0) / n });
  const [cw, cl] = [mean(world), mean(local)];
  let [sxx, sxy, syy, ax, ay, bx, by] = [0, 0, 0, 0, 0, 0, 0];
  for (let i = 0; i < n; i++) {
    const [u, v, p, q] = [world[i]!.x - cw.x, world[i]!.y - cw.y, local[i]!.x - cl.x, local[i]!.y - cl.y];
    [sxx, sxy, syy, ax, ay, bx, by] = [sxx + u * u, sxy + u * v, syy + v * v, ax + u * p, ay + v * p, bx + u * q, by + v * q];
  }
  const det = sxx * syy - sxy * sxy;
  const [a, b, c, d] = [(ax * syy - ay * sxy) / det, (ay * sxx - ax * sxy) / det, (bx * syy - by * sxy) / det, (by * sxx - bx * sxy) / det];
  const map = (p: Point): Point => ({ x: cl.x + a * (p.x - cw.x) + b * (p.y - cw.y), y: cl.y + c * (p.x - cw.x) + d * (p.y - cw.y) });
  return { map, residual: Math.max(...world.map((p, i) => Math.hypot(map(p).x - local[i]!.x, map(p).y - local[i]!.y))) };
}

/** 🐚 Convex outline of points (monotone chain), counter-clockwise, closed. */
function hull(points: readonly Point[]): [number, number][] {
  const sorted = [...points].sort((a, b) => a.x - b.x || a.y - b.y);
  const half = (list: readonly Point[]): Point[] => {
    const out: Point[] = [];
    for (const p of list) {
      while (out.length >= 2 && (out.at(-1)!.x - out.at(-2)!.x) * (p.y - out.at(-2)!.y) - (out.at(-1)!.y - out.at(-2)!.y) * (p.x - out.at(-2)!.x) <= 0) out.pop();
      out.push(p);
    }
    return out.slice(0, -1);
  };
  const ring = [...half(sorted), ...half(sorted.reverse())];
  return [...ring, ring[0]!].map((p) => [p.x, p.y]);
}

const [slug, outFile, ...jobs] = process.argv.slice(2) as [string, string, ...string[]];
const entries = await assetPathsFromFiles();
const { asset } = (await readStreamedAsset(entries.find((e) => e.folder === slug)!)) as { asset: Asset };
const lines: string[] = [];
for (const job of jobs) {
  const [scaleText, pose, view, limitText] = job.split(" ") as [string, string, Viewpoint, string];
  const [scale, limit] = [Number(scaleText), Number(limitText)];
  const m = measureAsset(asset, scale, pose, undefined, featureOf(scale)).views[view];
  const [volume, drawn] = [new Mask(m.box, m.cell), new Mask(m.box, m.cell)];
  for (const g of m.reference) volume.fill(g);
  for (const g of [...m.filled, ...m.outlines]) drawn.fill(g);
  const { width, height } = volume;
  const [edgeV, edgeD] = [boundaryOf(volume.cells, width, height), boundaryOf(drawn.cells, width, height)];
  const [toV, toD] = [distances(edgeV, width, height), distances(edgeD, width, height)];
  const far = new Uint8Array(width * height);
  let count = 0;
  for (let k = 0; k < far.length; k++)
    if ((edgeV[k] && Math.sqrt(toD[k]!) * m.cell > limit) || (edgeD[k] && Math.sqrt(toV[k]!) * m.cell > limit)) {
      far[k] = 1;
      count++;
    }
  console.log(`${slug} 1:${scale} ${pose} ${view}: gate distance ${m.hausdorffM.toFixed(4)}, cell ${m.cell.toFixed(5)}, ${count} outline cells farther than ${limit} m`);
  if (count === 0) continue;
  const reach = distances(far, width, height);
  const radius = ((2 * limit) / m.cell + 2) ** 2;
  const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: scale } });
  const shapes = (state.shapes[view] as readonly Shape[]).filter((s) => s.rings.length > 0 && s.shape.filled === true);
  const worlds = worldSolids(asset, state.bones as never, scale);
  const changes = new Map<Shape, { kind: "cut" | "add"; ring: Point[] }[]>();
  const seen = new Uint8Array(width * height);
  const centre = (k: number): Point => ({ x: m.box.minX + ((k % width) + 0.5) * m.cell, y: m.box.minY + (Math.floor(k / width) + 0.5) * m.cell });
  for (let k = 0; k < seen.length; k++) {
    if (seen[k] || volume.cells[k] === drawn.cells[k] || reach[k]! > radius) continue;
    const kind = drawn.cells[k] ? "cut" : "add";
    const [cells, stack] = [new Set<number>(), [k]];
    seen[k] = 1;
    while (stack.length > 0) {
      const c = stack.pop()!;
      cells.add(c);
      for (const n of [c - 1, c + 1, c - width, c + width]) {
        if (n < 0 || n >= seen.length || seen[n] || volume.cells[n] === drawn.cells[n] || drawn.cells[n] !== drawn.cells[k] || reach[n]! > radius || (Math.abs(n - c) === 1 && Math.floor(n / width) !== Math.floor(c / width))) continue;
        seen[n] = 1;
        stack.push(n);
      }
    }
    const samples = [...cells].filter((_, i) => i % Math.ceil(cells.size / 24) === 0).map(centre);
    const grown = new Set(cells);
    for (let round = 0; round < 2; round++)
      for (const c of [...grown])
        for (const n of [c - 1, c + 1, c - width, c + width, c - width - 1, c - width + 1, c + width - 1, c + width + 1])
          if (n >= 0 && n < seen.length && Math.abs((n % width) - (c % width)) <= 1 && (volume.cells[n] === 1) === (kind === "add")) grown.add(n);
    const next = new Map<string, [number, number]>();
    for (const c of grown) {
      const [i, j] = [c % width, Math.floor(c / width)];
      const has = (di: number, dj: number): boolean => i + di >= 0 && i + di < width && grown.has(c + di + dj * width);
      if (!has(0, -1)) next.set(`${i},${j}`, [i + 1, j]);
      if (!has(1, 0)) next.set(`${i + 1},${j}`, [i + 1, j + 1]);
      if (!has(0, 1)) next.set(`${i + 1},${j + 1}`, [i, j + 1]);
      if (!has(-1, 0)) next.set(`${i},${j + 1}`, [i, j]);
    }
    const first = Math.min(...grown);
    const start = `${first % width},${Math.floor(first / width)}`;
    const corners: Point[] = [];
    for (let key = start; (corners.length === 0 || key !== start) && corners.length <= next.size; ) {
      const [i, j] = key.split(",").map(Number) as [number, number];
      corners.push({ x: m.box.minX + i * m.cell, y: m.box.minY + j * m.cell });
      const to = next.get(key);
      if (to === undefined) break;
      key = `${to[0]},${to[1]}`;
    }
    const ring = thin(corners, m.cell);
    const targets = kind === "cut" ? shapes.filter((s) => samples.some((p) => covers(p, s.rings))) : [shapes.filter((s) => s.shape.kind === "path" && s.shape.role === "body").reduce<Shape | undefined>((best, s) => (best === undefined || toEdges(samples[0]!, s.rings) < toEdges(samples[0]!, best.rings) ? s : best), undefined)!];
    const where = `near (${centre(k).x.toFixed(3)}, ${centre(k).y.toFixed(3)}), ${(cells.size * m.cell * m.cell).toFixed(5)} m2`;
    for (const s of targets) {
      console.log(`  ${s.shape.kind === "path" ? "" : "blocked "}${kind} ${where}: ${s.shape.id}${s.shape.kind === "path" ? "" : ` is a ${s.shape.kind}`}`);
      if (s.shape.kind === "path") changes.set(s, [...(changes.get(s) ?? []), { kind, ring }]);
    }
  }
  for (const [s, list] of changes) {
    const { map, residual } = localOf(s);
    const pairs = (ring: readonly Point[]): [number, number][] => [...ring.map((p): [number, number] => [p.x, p.y]), [ring[0]!.x, ring[0]!.y]];
    const own = worlds.filter((w) => w.id.startsWith(`${s.shape.id}-`) && /^(core|l\d+)$/u.test(w.id.slice(s.shape.id.length + 1)));
    let shape = s.rings.length === 1 ? clipping.union([[pairs(s.rings[0]!)]]) : clipping.xor([[pairs(s.rings[0]!)]], ...s.rings.slice(1).map((ring) => [[pairs(ring)]]));
    if (own.length > 0) {
      const hulls = own.map((w) => [[hull(Array.from({ length: w.positions.length / 3 }, (_, i) => project(view, w.positions[i * 3]!, w.positions[i * 3 + 1]!, w.positions[i * 3 + 2]!)))]]);
      shape = clipping.union(hulls[0]!, ...hulls.slice(1)).map((polygon) => polygon.map((ring) => pairs(thin(ring.slice(0, -1).map(([x, y]) => ({ x, y })), featureOf(scale) / 15))));
    } else for (const { kind, ring } of list) shape = kind === "cut" ? clipping.difference(shape, [[pairs(ring)]]) : clipping.union(shape, [[pairs(ring)]]);
    const d = shape.flatMap((polygon) => polygon.map((ring) => `M ${ring.slice(0, -1).map(([x, y]) => map({ x, y })).map((p) => `${Number(p.x.toFixed(4))} ${Number(p.y.toFixed(4))}`).join(" L ")} Z`)).join(" ");
    console.log(`  ${s.shape.id}: ${own.length > 0 ? `outline of ${own.length} solids` : `${list.length} change(s)`}, ${s.rings.length} ring(s) before, ${shape.reduce((t, polygon) => t + polygon.length, 0)} after, fit residual ${residual.toExponential(1)} m`);
    lines.push(JSON.stringify({ scale: String(scale), view, id: s.shape.id, d }));
  }
}
writeFileSync(outFile, lines.join("\n") + (lines.length > 0 ? "\n" : ""));
