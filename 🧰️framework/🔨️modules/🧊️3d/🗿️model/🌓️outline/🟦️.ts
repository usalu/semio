/** 🌓️ The outline a triangle mesh casts on a plane, without rasterising and without uniting its triangles one by one.
 *
 * A closed convex mesh casts the convex hull of its projected vertices, which is read off directly. Any other mesh is cut into disks: connected sets of triangles that face the plane the same way and form a topological disk. A disk casts one simple polygon, its boundary, so the shadow of the mesh is the union of a few polygons instead of the union of all its triangles. A closed, consistently wound mesh is covered by the triangles of one facing alone (those that project counter-clockwise), whichever way it is wound; any other mesh contributes every triangle.
 * The connectivity depends on the mesh only ({@link meshTopology}, computed once), the facing on the projection ({@link projectedOutline}, computed per pose and view).
 *
 * @see ../🧪️tests/🌓️outline/🟦️.ts — the cases against shapely
 * @see ../🩻️integrity/🟦️.ts — closedness and winding of a mesh as a validator reads them */
import { atan2 } from "../🧮️math/🎯️portable/🟦️.ts";

/** 🕸️ The connectivity of a triangle mesh with its vertices welded by exact position: `corners` the welded vertex of every triangle corner, `vertex` one original vertex of every welded one, `neighbours` the triangle across the edge from corner k to corner k + 1 (-1 at an open edge, an edge used more than twice, an edge whose two triangles are wound against each other or a triangle with two equal corners) `closed` whether every edge has such a neighbour and `convex` whether the closed mesh is one convex surface. */
export type MeshTopology = { readonly triangles: number; readonly corners: Uint32Array; readonly vertex: Uint32Array; readonly neighbours: Int32Array; readonly closed: boolean; readonly convex: boolean };

/** 🧵️ Welds the vertices of a mesh by exact position and pairs every edge with the triangle across it. */
export function meshTopology(positions: ArrayLike<number>, indices: ArrayLike<number>): MeshTopology {
  const welded = new Uint32Array(positions.length / 3);
  const seen = new Map<string, number>();
  const vertex: number[] = [];
  for (let i = 0; i < welded.length; i++) {
    const key = `${positions[3 * i]},${positions[3 * i + 1]},${positions[3 * i + 2]}`;
    let id = seen.get(key);
    if (id === undefined) {
      seen.set(key, (id = vertex.length));
      vertex.push(i);
    }
    welded[i] = id;
  }
  const triangles = Math.floor(indices.length / 3);
  const corners = new Uint32Array(3 * triangles);
  for (let i = 0; i < corners.length; i++) corners[i] = welded[indices[i]!]!;
  const count = vertex.length;
  const edges = new Map<number, number>();
  const flat = (t: number): boolean => corners[3 * t] === corners[3 * t + 1] || corners[3 * t + 1] === corners[3 * t + 2] || corners[3 * t + 2] === corners[3 * t];
  for (let t = 0; t < triangles; t++) {
    if (flat(t)) continue;
    for (let k = 0; k < 3; k++) {
      const key = corners[3 * t + k]! * count + corners[3 * t + ((k + 1) % 3)]!;
      edges.set(key, edges.has(key) ? -2 : 3 * t + k);
    }
  }
  const neighbours = new Int32Array(3 * triangles).fill(-1);
  let closed = triangles > 0;
  for (let t = 0; t < triangles; t++) {
    if (flat(t)) continue;
    for (let k = 0; k < 3; k++) {
      const [a, b] = [corners[3 * t + k]!, corners[3 * t + ((k + 1) % 3)]!];
      const twin = edges.get(b * count + a);
      if (edges.get(a * count + b) === 3 * t + k && twin !== undefined && twin >= 0) neighbours[3 * t + k] = Math.floor(twin / 3);
      else closed = false;
    }
  }
  const vertices = Uint32Array.from(vertex);
  return { triangles, corners, vertex: vertices, neighbours, closed, convex: closed && convexSurface(positions, corners, vertices, neighbours, flat) };
}

/** 🪩️ How far, relative to the size of the mesh, a vertex may stand above the plane of a neighbouring triangle of a convex surface: the rounding of a tessellated curved face. */
const BULGE = 1e-9;

/** 🥚️ Whether a closed mesh is one connected surface that bends the same way across every edge, which makes it the boundary of a convex body; a triangle without area leaves that open and counts against it. */
function convexSurface(positions: ArrayLike<number>, corners: Uint32Array, vertex: Uint32Array, neighbours: Int32Array, flat: (t: number) => boolean): boolean {
  const triangles = corners.length / 3;
  let size = 0;
  for (let i = 0; i < positions.length; i++) size = Math.max(size, Math.abs(positions[i]! - positions[i % 3]!));
  const at = (v: number, d: number): number => positions[3 * vertex[v]! + d]!;
  const seen = new Uint8Array(triangles);
  const queue: number[] = [];
  let solids = 0;
  for (let t = 0; t < triangles; t++) {
    if (flat(t)) continue;
    solids++;
    if (queue.length === 0) {
      queue.push(t);
      seen[t] = 1;
    }
  }
  let inward = false;
  let outward = false;
  for (let head = 0; head < queue.length; head++) {
    const t = queue[head]!;
    const [a, b, c] = [corners[3 * t]!, corners[3 * t + 1]!, corners[3 * t + 2]!];
    const [ux, uy, uz, vx, vy, vz] = [at(b, 0) - at(a, 0), at(b, 1) - at(a, 1), at(b, 2) - at(a, 2), at(c, 0) - at(a, 0), at(c, 1) - at(a, 1), at(c, 2) - at(a, 2)];
    const [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    const length = Math.sqrt(nx * nx + ny * ny + nz * nz);
    if (!(length > 0)) return false;
    for (let k = 0; k < 3; k++) {
      const n = neighbours[3 * t + k]!;
      if (n < 0) return false;
      const [p, q] = [corners[3 * t + k]!, corners[3 * t + ((k + 1) % 3)]!];
      for (let j = 0; j < 3; j++) {
        const v = corners[3 * n + j]!;
        if (v === p || v === q) continue;
        const height = (nx * (at(v, 0) - at(a, 0)) + ny * (at(v, 1) - at(a, 1)) + nz * (at(v, 2) - at(a, 2))) / length;
        if (height > BULGE * size) outward = true;
        else if (height < -BULGE * size) inward = true;
      }
      if (inward && outward) return false;
      if (seen[n] === 0) {
        seen[n] = 1;
        queue.push(n);
      }
    }
  }
  return queue.length === solids && (inward || outward);
}

/** 🪡️ Twice the area below which a projected triangle is seen edge-on and casts nothing, in the square of the unit of the projection. */
export const EDGE_ON = 1e-13;

/** 🧭️ The angle the triangles of one disk may fill about a vertex: a full turn, with the rounding of the sum of the angles of a closed fan. */
const FULL_TURN = 2 * Math.PI + 1e-9;

/** 🤏️ How near a sum of {@link wedge} angles may come to a full turn before it says on which side of {@link FULL_TURN} the angles lie: far beyond their error. */
const DOUBT = 1e-3;

/** 📐️ The angle in [0, π] between two directions from the size of their cross product and their dot product, within 1e-5 rad by arithmetic alone, so every platform finds the same value at a fraction of the cost of an exact arc tangent.
 * @see https://personal.math.ubc.ca/~cbm/aands/page_81.htm — Abramowitz and Stegun 4.4.49 */
function wedge(cross: number, dot: number): number {
  const along = Math.abs(dot);
  const steep = cross > along;
  const z = steep ? along / cross : along > 0 ? cross / along : 0;
  const s = z * z;
  const low = z * (0.999866 + s * (-0.3302995 + s * (0.180141 + s * (-0.085133 + s * 0.0208351))));
  const acute = steep ? Math.PI / 2 - low : low;
  return dot < 0 ? Math.PI - acute : acute;
}

/** 🛡️ The convex hull of points (x, y pairs) as one counter-clockwise ring, none when they span no area. */
function hullRing(xy: Float64Array): Float64Array[] {
  const count = xy.length / 2;
  const order = new Int32Array(count);
  for (let i = 0; i < count; i++) order[i] = i;
  order.sort((p, q) => xy[2 * p]! - xy[2 * q]! || xy[2 * p + 1]! - xy[2 * q + 1]!);
  const chain = new Int32Array(count + 1);
  const ring: number[] = [];
  let twice = 0;
  for (const step of [1, -1]) {
    let length = 0;
    for (let n = 0; n < count; n++) {
      const i = order[step > 0 ? n : count - 1 - n]!;
      while (length >= 2) {
        const [o, a] = [2 * chain[length - 2]!, 2 * chain[length - 1]!];
        if ((xy[a]! - xy[o]!) * (xy[2 * i + 1]! - xy[o + 1]!) - (xy[a + 1]! - xy[o + 1]!) * (xy[2 * i]! - xy[o]!) > 0) break;
        length--;
      }
      chain[length++] = i;
    }
    for (let k = 0; k + 1 < length; k++) ring.push(xy[2 * chain[k]!]!, xy[2 * chain[k]! + 1]!);
  }
  for (let i = 2; i + 2 < ring.length; i += 2) twice += (ring[i]! - ring[0]!) * (ring[i + 3]! - ring[1]!) - (ring[i + 1]! - ring[1]!) * (ring[i + 2]! - ring[0]!);
  return ring.length >= 6 && twice > EDGE_ON ? [Float64Array.from(ring)] : [];
}

/** ✂️ Whether a closed polygon (x, y pairs) crosses itself: two of its edges that share no end cross properly. */
export function crossesItself(ring: ArrayLike<number>): boolean {
  const n = ring.length / 2;
  if (n < 4) return false;
  const order = Array.from({ length: n }, (_, i) => i).sort((p, q) => Math.min(ring[2 * p]!, ring[2 * ((p + 1) % n)]!) - Math.min(ring[2 * q]!, ring[2 * ((q + 1) % n)]!));
  for (let s = 0; s < n; s++) {
    const i = order[s]!;
    const [ax, ay, bx, by] = [ring[2 * i]!, ring[2 * i + 1]!, ring[2 * ((i + 1) % n)]!, ring[2 * ((i + 1) % n) + 1]!];
    const reach = Math.max(ax, bx);
    for (let r = s + 1; r < n; r++) {
      const j = order[r]!;
      const [cx, cy, dx, dy] = [ring[2 * j]!, ring[2 * j + 1]!, ring[2 * ((j + 1) % n)]!, ring[2 * ((j + 1) % n) + 1]!];
      if (Math.min(cx, dx) > reach) break;
      if (j === (i + 1) % n || i === (j + 1) % n || Math.max(cy, dy) < Math.min(ay, by) || Math.min(cy, dy) > Math.max(ay, by)) continue;
      const [d1, d2] = [(bx - ax) * (cy - ay) - (by - ay) * (cx - ax), (bx - ax) * (dy - ay) - (by - ay) * (dx - ax)];
      const [d3, d4] = [(dx - cx) * (ay - cy) - (dy - cy) * (ax - cx), (dx - cx) * (by - cy) - (dy - cy) * (bx - cx)];
      if (((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0)) && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0))) return true;
    }
  }
  return false;
}

/** 🌗️ The polygons whose union is the projection of a mesh (one convex ring for a `convex` mesh): `positions` (x, y, z per vertex) are mapped by the affine `map` = [xx, xy, xz, x0, yx, yy, yz, y0] to the plane (x = xx·px + xy·py + xz·pz + x0, likewise y), and every disk of triangles of one facing gives its boundary as one counter-clockwise ring of x, y pairs. A disk never fills more than a full turn about one of its vertices (a fan that winds past itself at the rim of a curved face starts another disk), and a disk whose boundary still crosses itself in the plane (the fold of a curved face at a cusp of its contour, a ramp wound over itself) keeps the first half of its triangles in the order it grew and lets the others grow into further disks, down to a single triangle, so every ring is a simple polygon. */
export function projectedOutline(topology: MeshTopology, positions: ArrayLike<number>, map: ArrayLike<number>): Float64Array[] {
  const { triangles, corners, vertex, neighbours, closed } = topology;
  const count = vertex.length;
  const xy = new Float64Array(2 * count);
  for (let i = 0; i < count; i++) {
    const p = 3 * vertex[i]!;
    const [px, py, pz] = [positions[p]!, positions[p + 1]!, positions[p + 2]!];
    xy[2 * i] = map[0]! * px + map[1]! * py + map[2]! * pz + map[3]!;
    xy[2 * i + 1] = map[4]! * px + map[5]! * py + map[6]! * pz + map[7]!;
  }
  if (topology.convex) return hullRing(xy);
  const facing = new Int8Array(triangles);
  for (let t = 0; t < triangles; t++) {
    const [a, b, c] = [2 * corners[3 * t]!, 2 * corners[3 * t + 1]!, 2 * corners[3 * t + 2]!];
    const twice = (xy[b]! - xy[a]!) * (xy[c + 1]! - xy[a + 1]!) - (xy[b + 1]! - xy[a + 1]!) * (xy[c]! - xy[a]!);
    facing[t] = twice > EDGE_ON ? 1 : twice < -EDGE_ON && !closed ? -1 : 0;
  }
  const disk = new Int32Array(triangles).fill(-1);
  const inDisk = new Int32Array(count).fill(-1);
  const next = new Int32Array(count);
  const walked = new Int32Array(count).fill(-1);
  const rings: Float64Array[] = [];
  const members: number[] = [];
  const ringOf = (t: number): Float64Array => {
    const order = facing[t]! > 0 ? [0, 1, 2] : [0, 2, 1];
    return Float64Array.from(order.flatMap((k) => [xy[2 * corners[3 * t + k]!]!, xy[2 * corners[3 * t + k]! + 1]!]));
  };
  const turn = new Float64Array(count);
  const angleAt = (t: number, k: number, measure: (cross: number, dot: number) => number): number => {
    const [o, p, q] = [2 * corners[3 * t + k]!, 2 * corners[3 * t + ((k + 1) % 3)]!, 2 * corners[3 * t + ((k + 2) % 3)]!];
    const [ax, ay, bx, by] = [xy[p]! - xy[o]!, xy[p + 1]! - xy[o + 1]!, xy[q]! - xy[o]!, xy[q + 1]! - xy[o + 1]!];
    return measure(Math.abs(ax * by - ay * bx), ax * bx + ay * by);
  };
  const closes = (t: number, k: number, id: number): boolean => [neighbours[3 * t + k]!, neighbours[3 * t + ((k + 2) % 3)]!].every((across) => across >= 0 && disk[across] === id);
  const measuredTurn = (v: number, id: number): number => {
    let sum = 0;
    for (const t of members) for (let k = 0; k < 3; k++) if (corners[3 * t + k] === v && disk[t] === id) sum += angleAt(t, k, atan2);
    return sum;
  };
  const fits = (t: number, id: number): boolean => {
    for (let k = 0; k < 3; k++) {
      const v = corners[3 * t + k]!;
      if (inDisk[v] !== id) continue;
      const about = turn[v]! + angleAt(t, k, wedge);
      if (about > FULL_TURN + DOUBT || (about > FULL_TURN - DOUBT && !closes(t, k, id) && measuredTurn(v, id) + angleAt(t, k, atan2) > FULL_TURN)) return false;
    }
    return true;
  };
  const join = (t: number, id: number): void => {
    for (let k = 0; k < 3; k++) {
      const v = corners[3 * t + k]!;
      turn[v] = (inDisk[v] === id ? turn[v]! : 0) + angleAt(t, k, wedge);
      inDisk[v] = id;
    }
  };
  let disks = 0;
  let walks = 0;
  const pending: number[] = [];
  const grow = (seed: number): void => {
    const id = disks++;
    members.length = 0;
    members.push(seed);
    disk[seed] = id;
    join(seed, id);
    for (let head = 0; head < members.length; head++) {
      const s = members[head]!;
      for (let k = 0; k < 3; k++) {
        const t = neighbours[3 * s + k]!;
        if (t < 0 || disk[t]! >= 0 || facing[t] !== facing[s]) continue;
        let shared = 0;
        let apex = -1;
        for (let j = 0; j < 3; j++) {
          const across = neighbours[3 * t + j]!;
          if (across >= 0 && disk[across] === id) {
            shared++;
            apex = corners[3 * t + ((j + 2) % 3)]!;
          }
        }
        if (shared === 3 || (shared === 1 && inDisk[apex] === id) || !fits(t, id)) continue;
        disk[t] = id;
        members.push(t);
        join(t, id);
      }
    }
    for (;;) {
      let edges = 0;
      let start = -1;
      for (const t of members)
        for (let k = 0; k < 3; k++) {
          const across = neighbours[3 * t + k]!;
          if (across >= 0 && disk[across] === id) continue;
          const [a, b] = [corners[3 * t + k]!, corners[3 * t + ((k + 1) % 3)]!];
          if (facing[t]! > 0) next[a] = b;
          else next[b] = a;
          start = facing[t]! > 0 ? a : b;
          edges++;
        }
      const ring = new Float64Array(2 * edges);
      const walk = walks++;
      let at = start;
      let once = true;
      for (let i = 0; i < edges; i++) {
        once &&= walked[at] !== walk;
        walked[at] = walk;
        ring[2 * i] = xy[2 * at]!;
        ring[2 * i + 1] = xy[2 * at + 1]!;
        at = next[at]!;
      }
      if (members.length === 1 || (once && at === start && !crossesItself(ring))) {
        rings.push(members.length === 1 ? ringOf(members[0]!) : ring);
        return;
      }
      const kept = members.length >> 1;
      for (let i = kept; i < members.length; i++) {
        disk[members[i]!] = -1;
        pending.push(members[i]!);
      }
      members.length = kept;
    }
  };
  for (let seed = 0; seed < triangles; seed++) {
    if (facing[seed] !== 0 && disk[seed]! < 0) grow(seed);
    while (pending.length > 0) {
      const t = pending.pop()!;
      if (disk[t]! < 0) grow(t);
    }
  }
  return rings;
}
