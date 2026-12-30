/** 🔭️ What a planar view of a seasoned body shows, as hidden-surface removal sees it: a coarse depth grid of the filled solids says which solids are hidden and where a mark still lies on its surface; the drawn layers are ordered by their depth in the cells they share.
 *
 * @see ../✏️drawing/🟦️.ts — the draw order that reads it
 * @see ../../../🧫️fixtures/🍂️season/🔣️.json — language-agnostic cases
 */
import type { Asset, PlanarViewpoint, Slug, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import { lookingOf } from "../../🎨️depiction/🔭️views/🟦️.ts";
import { geometryOf } from "../../🧊️volume/🥽️posed/🟦️.ts";
import { worldMeshes } from "../🧲️attachment/🟦️.ts";

/** 🔲️ The cells of the depth grid along the longer side of a view. */
export const GRID_CELLS = 256;

/** 🤿️ The farthest a solid may sink below a surface and still show, in metres: less when it is thinner. */
export const SUNK_M = 0.06;

/** 🪵️ The share of a twig (an added part solid more than four times as long as wide and no wider than {@link SUNK_M}) that may be hidden before the whole of it is left out: its ends would stick out of what covers it. Authored stems, limbs and blades stay and are covered by the draw order. */
export const TWIG_LOST = 0.5;

/** 👁️ How much of a solid a view shows. */
export type Shown = "all" | "some" | "none";

type Seen = { readonly lo: readonly [number, number, number]; readonly hi: readonly [number, number, number]; readonly span: number; readonly points: readonly (readonly [number, number, number])[]; readonly corners: ArrayLike<number> };

/** 👣️ What a drawn layer lies on: the depth of its nearest point in every cell of the grid it covers, and how far it may sink below a surface and still lie on it. */
export type Footprint = { readonly cells: ReadonlyMap<number, number>; readonly sunk: number };

/** 🎬️ The view of a body: what covers what and what is hidden. `thin` solids hide nothing, `fresh` ones are those a season added or reshaped, `twig` ones may be left out as twigs. */
export type Scene = {
  readonly footprint: (ids: readonly Slug[]) => Footprint;
  readonly front: (id: Slug) => number;
  readonly shown: (id: Slug) => Shown;
  readonly covered: (id: Slug) => boolean;
  readonly depth: (id: Slug) => number;
  readonly clip: (line: readonly (readonly [number, number])[], ids: readonly Slug[]) => readonly (readonly (readonly [number, number])[])[];
  readonly view: (point: readonly number[]) => readonly [number, number];
  readonly cell: () => number;
  readonly world: (x: number, y: number, depth: number) => readonly [number, number, number];
};

const PROJECTED = new WeakMap<ReturnType<typeof worldMeshes>, Partial<Record<PlanarViewpoint, Seen>>>();

type Extent = { readonly length: number; readonly width: number };

const EXTENTS = new WeakMap<Seen, Extent>();

/** 📏️ How long a solid looks along its longest direction in a view and how wide across it, found once per projection. */
function extentIn(seen: Seen): Extent {
  let found = EXTENTS.get(seen);
  if (found !== undefined) return found;
  const { points } = seen;
  const n = points.length;
  let mx = 0;
  let my = 0;
  for (let i = 0; i < n; i++) {
    mx += points[i]![0];
    my += points[i]![1];
  }
  mx /= n;
  my /= n;
  let xx = 0;
  let xy = 0;
  let yy = 0;
  for (let i = 0; i < n; i++) {
    const dx = points[i]![0] - mx;
    const dy = points[i]![1] - my;
    xx += dx ** 2;
    xy += dx * dy;
    yy += dy ** 2;
  }
  const turn = 0.5 * Math.atan2(2 * xy, xx - yy);
  const ux = Math.cos(turn);
  const uy = Math.sin(turn);
  let low = Infinity;
  let high = -Infinity;
  let from = Infinity;
  let to = -Infinity;
  for (let i = 0; i < n; i++) {
    const dx = points[i]![0] - mx;
    const dy = points[i]![1] - my;
    const t = dy * ux - dx * uy;
    const along = dx * ux + dy * uy;
    if (t < low) low = t;
    if (t > high) high = t;
    if (along < from) from = along;
    if (along > to) to = along;
  }
  EXTENTS.set(seen, (found = { length: to - from, width: high - low }));
  return found;
}

/** 📽️ The corners of the meshes of a solid in the coordinates of a view, the same for every scene that shows the solid from there. */
function projected(meshes: ReturnType<typeof worldMeshes>, across: readonly number[], up: readonly number[], toward: readonly number[]): Seen {
  const lo: [number, number, number] = [Infinity, Infinity, Infinity];
  const hi: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  const points: [number, number, number][] = [];
  const corners: number[] = [];
  let span = 0;
  for (const mesh of meshes) {
    const at = new Map<readonly number[], number>();
    for (const p of mesh.points) {
      const q: [number, number, number] = [across[0]! * p[0] + across[1]! * p[1] + across[2]! * p[2], up[0]! * p[0] + up[1]! * p[1] + up[2]! * p[2], toward[0]! * p[0] + toward[1]! * p[1] + toward[2]! * p[2]];
      at.set(p, points.length);
      points.push(q);
      for (let d = 0; d < 3; d++) {
        if (q[d]! < lo[d]!) lo[d] = q[d]!;
        if (q[d]! > hi[d]!) hi[d] = q[d]!;
      }
    }
    for (const triangle of mesh.triangles) for (const p of triangle) corners.push(at.get(p)!);
    span = Math.max(span, mesh.hi[0]! - mesh.lo[0]!, mesh.hi[1]! - mesh.lo[1]!, mesh.hi[2]! - mesh.lo[2]!);
  }
  return { lo, hi, span, points, corners };
}

/** 🗄️ How many scenes of one asset and view are kept. */
export const KEPT_SCENES = 4;

type Held = { readonly solids: readonly VolumeSolid[]; readonly flags: Uint8Array; readonly scene: Scene };

const SCENES = new WeakMap<Asset, Partial<Record<PlanarViewpoint, Held[]>>>();

/** 🎯️ The {@link Scene} of one view of a body; solids are named by their ids. A body of the same geometry, thinness and freshness, as in states that differ by paint alone, has the same scene with all it has found out. */
export function sceneIn(asset: Asset, solids: Iterable<VolumeSolid>, viewpoint: PlanarViewpoint, thin: (solid: VolumeSolid) => boolean = () => false, fresh: (id: Slug) => boolean = () => false, twig: (id: Slug) => boolean = () => true): Scene {
  const all = [...solids].map(geometryOf);
  const flags = new Uint8Array(all.length);
  for (let i = 0; i < all.length; i++) flags[i] = (thin(all[i]!) ? 1 : 0) | (fresh(all[i]!.id) ? 2 : 0) | (twig(all[i]!.id) ? 4 : 0);
  let views = SCENES.get(asset);
  if (views === undefined) SCENES.set(asset, (views = {}));
  const kept = (views[viewpoint] ??= []);
  const at = kept.findIndex((held) => held.solids.length === all.length && held.solids.every((solid, i) => solid === all[i] && held.flags[i] === flags[i]));
  if (at >= 0) {
    const [held] = kept.splice(at, 1);
    kept.push(held!);
    return held!.scene;
  }
  const scene = sceneOf(asset, all, flags, viewpoint);
  kept.push({ solids: all, flags, scene });
  if (kept.length > KEPT_SCENES) kept.shift();
  return scene;
}

function sceneOf(asset: Asset, all: readonly VolumeSolid[], flags: Uint8Array, viewpoint: PlanarViewpoint): Scene {
  const look = lookingOf(viewpoint);
  const toward = [-look.x, -look.y, -look.z] as const;
  const across = Math.abs(toward[1]) > 0.9 ? ([1, 0, 0] as const) : ([-toward[2], 0, toward[0]] as const);
  const up = [toward[1] * across[2] - toward[2] * across[1], toward[2] * across[0] - toward[0] * across[2], toward[0] * across[1] - toward[1] * across[0]] as const;
  const along = (axis: readonly number[], p: readonly number[]): number => axis[0]! * p[0]! + axis[1]! * p[1]! + axis[2]! * p[2]!;
  const byId = new Map(all.map((solid) => [solid.id, solid]));
  const twigs = new Set(all.flatMap((solid, i) => ((flags[i]! & 4) !== 0 ? [solid.id] : [])));
  const seen = new Map<Slug, Seen>();
  const see = (id: Slug): Seen | undefined => {
    let found = seen.get(id);
    const solid = byId.get(id);
    if (found !== undefined || solid === undefined) return found;
    const meshes = worldMeshes(asset, solid);
    let views = PROJECTED.get(meshes);
    if (views === undefined) PROJECTED.set(meshes, (views = {}));
    seen.set(id, (found = views[viewpoint] ??= projected(meshes, across, up, toward)));
    return found;
  };
  const triangleAt = (points: Seen["points"], corners: ArrayLike<number>, t: number) => {
    const [a, b, c] = [points[corners[t]!]!, points[corners[t + 1]!]!, points[corners[t + 2]!]!];
    const det = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
    return { a, b, c, det };
  };
  const front = ({ points, corners }: Seen, x: number, y: number): number => {
    let found = -Infinity;
    for (let t = 0; t < corners.length; t += 3) {
      const { a, b, c, det } = triangleAt(points, corners, t);
      if (Math.abs(det) < 1e-12) continue;
      const s = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / det;
      const r = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / det;
      if (s >= -1e-9 && r >= -1e-9 && s + r <= 1 + 1e-9) found = Math.max(found, s * a[2] + r * b[2] + (1 - s - r) * c[2]);
    }
    return found;
  };

  let grid: { readonly x: number; readonly y: number; readonly cell: number; readonly wide: number; readonly high: number; readonly depth: Float64Array; readonly fresh: Uint8Array } | undefined;
  const raster = (solid: Seen, visit: (cell: number, depth: number) => void): void => {
    const g = grid!;
    const { points, corners } = solid;
    for (let t = 0; t < corners.length; t += 3) {
      const a = points[corners[t]!]!;
      const b = points[corners[t + 1]!]!;
      const c = points[corners[t + 2]!]!;
      const det = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
      if (Math.abs(det) < 1e-12) continue;
      const i0 = Math.max(0, Math.ceil((Math.min(a[0], b[0], c[0]) - g.x) / g.cell - 0.5));
      const i1 = Math.min(g.wide - 1, Math.floor((Math.max(a[0], b[0], c[0]) - g.x) / g.cell - 0.5));
      const j0 = Math.max(0, Math.ceil((Math.min(a[1], b[1], c[1]) - g.y) / g.cell - 0.5));
      const j1 = Math.min(g.high - 1, Math.floor((Math.max(a[1], b[1], c[1]) - g.y) / g.cell - 0.5));
      for (let j = j0; j <= j1; j++) {
        const y = g.y + (j + 0.5) * g.cell;
        for (let i = i0; i <= i1; i++) {
          const x = g.x + (i + 0.5) * g.cell;
          const s = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / det;
          const r = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / det;
          if (s >= -1e-9 && r >= -1e-9 && s + r <= 1 + 1e-9) visit(j * g.wide + i, s * a[2] + r * b[2] + (1 - s - r) * c[2]);
        }
      }
    }
  };
  const drawn = () => {
    if (grid !== undefined) return grid;
    let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
    for (const solid of all) {
      const { lo, hi } = see(solid.id)!;
      [x0, y0, x1, y1] = [Math.min(x0, lo[0]), Math.min(y0, lo[1]), Math.max(x1, hi[0]), Math.max(y1, hi[1])];
    }
    const cell = Math.max(x1 - x0, y1 - y0, 1e-6) / GRID_CELLS;
    const [wide, high] = [Math.floor((x1 - x0) / cell) + 1, Math.floor((y1 - y0) / cell) + 1];
    grid = { x: x0, y: y0, cell, wide, high, depth: new Float64Array(wide * high).fill(-Infinity), fresh: new Uint8Array(wide * high) };
    for (let i = 0; i < all.length; i++) {
      if ((flags[i]! & 1) !== 0) continue;
      const solid = all[i]!;
      const is = (flags[i]! >> 1) & 1;
      raster(see(solid.id)!, (at, depth) => {
        if (depth <= grid!.depth[at]!) return;
        grid!.depth[at] = depth;
        grid!.fresh[at] = is;
      });
    }
    return grid;
  };
  const cellOf = (x: number, y: number): number => {
    const g = drawn();
    const [i, j] = [Math.floor((x - g.x) / g.cell), Math.floor((y - g.y) / g.cell)];
    return i < 0 || j < 0 || i >= g.wide || j >= g.high ? -1 : j * g.wide + i;
  };
  const hidden = (at: number, depth: number, sunk: number): boolean => at >= 0 && drawn().depth[at]! > depth + sunk;

  const extentOf = (id: Slug): Extent => extentIn(see(id)!);
  const widthOf = (id: Slug): number => extentOf(id).width;
  const sunkOf = (id: Slug): number => Math.max(drawn().cell, Math.min(widthOf(id), SUNK_M));

  const rasters = new Map<Slug, ReadonlyMap<number, number>>();
  const cellsOf = (id: Slug): ReadonlyMap<number, number> => {
    let own = rasters.get(id) as Map<number, number> | undefined;
    if (own !== undefined) return own;
    rasters.set(id, (own = new Map()));
    const solid = see(id);
    if (solid === undefined) return own;
    const note = (at: number, depth: number): void => {
      if (depth > (own.get(at) ?? -Infinity)) own.set(at, depth);
    };
    raster(solid, note);
    if (own.size === 0)
      for (const p of solid.points) {
        const at = cellOf(p[0], p[1]);
        if (at >= 0) note(at, p[2]);
      }
    return own;
  };

  const samples = new Map<Slug, { readonly shown: Shown; readonly covered: boolean }>();
  const sampled = (id: Slug) => {
    let found = samples.get(id);
    if (found !== undefined) return found;
    const solid = see(id);
    if (solid === undefined) return { shown: "all" as Shown, covered: false };
    const sunk = sunkOf(id);
    const own = cellsOf(id);
    let [lost, covered] = [0, 0];
    for (const [at, depth] of own)
      if (hidden(at, depth, sunk)) {
        lost++;
        covered += drawn().fresh[at]!;
      }
    const gone = lost === own.size || (lost > TWIG_LOST * own.size && twigs.has(id) && extentOf(id).length > 4 * extentOf(id).width && extentOf(id).width <= SUNK_M);
    samples.set(id, (found = { shown: lost === 0 ? "all" : gone ? "none" : "some", covered: covered > 0 }));
    return found;
  };

  const runsOf = <T>(items: readonly T[], keep: (item: T) => boolean): T[][] => {
    const out: T[][] = [];
    let run: T[] = [];
    for (const item of items) {
      if (keep(item)) run.push(item);
      else {
        if (run.length > 1) out.push(run);
        run = [];
      }
    }
    if (run.length > 1) out.push(run);
    return out;
  };

  return {
    cell: () => drawn().cell,
    footprint: (ids) => {
      const present = ids.filter((id) => see(id) !== undefined);
      const sunk = present.reduce((most, id) => Math.max(most, sunkOf(id)), 0);
      if (present.length === 1) return { cells: cellsOf(present[0]!), sunk };
      const cells = new Map<number, number>();
      for (const id of present) for (const [at, depth] of cellsOf(id)) if (depth > (cells.get(at) ?? -Infinity)) cells.set(at, depth);
      return { cells, sunk };
    },
    front: (id) => see(id)!.hi[2],
    shown: (id) => sampled(id).shown,
    covered: (id) => sampled(id).covered,
    depth: (id) => {
      const solid = see(id)!;
      return (solid.lo[2] + solid.hi[2]) / 2 + Math.min(widthOf(id), SUNK_M) / 2;
    },
    clip: (line, ids) => {
      const g = drawn();
      const own = new Map<number, number>();
      for (const id of ids) {
        const solid = see(id);
        if (solid === undefined) continue;
        const note = (at: number, depth: number): void => {
          if (depth > (own.get(at) ?? -Infinity)) own.set(at, depth);
        };
        raster(solid, note);
        for (const p of solid.points) {
          const at = cellOf(p[0], p[1]);
          if (at >= 0) note(at, p[2]);
        }
      }
      const sunk = Math.max(g.cell, ...ids.map((id) => (see(id) === undefined ? 0 : sunkOf(id))));
      const lies = ([x, y]: readonly [number, number]): boolean => {
        for (const [dx, dy] of [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
          const at = cellOf(x + dx * g.cell, y + dy * g.cell);
          const depth = own.get(at);
          if (depth !== undefined) return !hidden(at, depth, sunk);
        }
        return false;
      };
      const dense = line.flatMap((point, i) => {
        if (i === 0) return [point];
        const before = line[i - 1]!;
        const steps = Math.max(1, Math.ceil(Math.hypot(point[0] - before[0], point[1] - before[1]) / g.cell));
        return Array.from({ length: steps }, (_, k) => [before[0] + ((point[0] - before[0]) * (k + 1)) / steps, before[1] + ((point[1] - before[1]) * (k + 1)) / steps] as const);
      });
      return runsOf(dense, lies);
    },
    view: (point) => [along(across, point), along(up, point)],
    world: (x, y, depth) => [0, 1, 2].map((d) => x * across[d]! + y * up[d]! + depth * toward[d]!) as unknown as [number, number, number],
  };
}

/** 🧅️ A drawn layer: its footprint, its depth where it overlaps nothing, whether it is the ground (everything lies over it) or a mark (a line, which lies on whatever it is level with). */
export type Layer = { readonly footprint: Footprint; readonly depth: number; readonly floor?: boolean; readonly mark?: boolean };

/** 🥞️ Layers in draw order. A new layer is set where it agrees with most of the cells it shares with the others: over what lies behind it there, under what lies in front; within the smaller {@link Footprint.sunk} of the two the finer one lies on top. Where nothing overlaps, its depth decides. */
export class Stack {
  private readonly layers: Layer[];
  /** 📚️ The indices of the layers from back to front, in the order they were given and added. */
  readonly order: number[];
  private readonly cells = new Map<number, number[]>();

  constructor(layers: readonly Layer[]) {
    this.layers = [...layers];
    this.order = layers.map((_, i) => i);
    layers.forEach((layer, i) => this.file(layer, i));
  }

  private file(layer: Layer, index: number): void {
    for (const [at, depth] of layer.footprint.cells) {
      const cell = this.cells.get(at);
      if (cell === undefined) this.cells.set(at, [index, depth]);
      else cell.push(index, depth);
    }
  }

  /** 🎰️ The position a layer takes in {@link Stack.order}. */
  slot({ footprint, depth, mark }: Layer): number {
    const weight = new Float64Array(this.layers.length);
    for (const [at, own] of footprint.cells) {
      const cell = this.cells.get(at);
      if (cell === undefined) continue;
      for (let i = 0; i < cell.length; i += 2) {
        const other = this.layers[cell[i]!]!.footprint.sunk;
        const ahead = own - cell[i + 1]!;
        const near = Math.min(footprint.sunk, other);
        weight[cell[i]!]! += ahead > near || (ahead >= -near && (mark === true || footprint.sunk <= other)) ? 1 : -1;
      }
    }
    let [floor, byDepth, reach] = [0, 0, -Infinity];
    this.order.forEach((index, at) => {
      const layer = this.layers[index]!;
      if (layer.floor === true) floor = at + 1;
      else reach = Math.max(reach, layer.depth);
      if (reach <= depth) byDepth = at + 1;
    });
    byDepth = Math.max(byDepth, floor);
    let [best, most, score] = [floor, 0, 0];
    for (let at = floor + 1; at <= this.order.length; at++) {
      score += weight[this.order[at - 1]!]!;
      if (score > most || (score === most && Math.abs(at - byDepth) <= Math.abs(best - byDepth))) [best, most] = [at, score];
    }
    return best;
  }

  /** 📥️ Sets a layer into the stack and returns its index. */
  add(layer: Layer): number {
    const index = this.layers.length;
    this.order.splice(this.slot(layer), 0, index);
    this.layers.push(layer);
    this.file(layer, index);
    return index;
  }
}
