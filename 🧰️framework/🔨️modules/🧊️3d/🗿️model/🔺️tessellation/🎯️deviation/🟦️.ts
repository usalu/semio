/** 🎯️ Tessellation for a drawing: the mesh of a solid that stays within a distance of its true surface with as few triangles as that allows, so a drawing at a scale asks for no more than its paper shows. Model documents and 3D exports are tessellated by the kernel quality alone.
 * Ellipsoids and capsules are meshed as the body longer by the tolerance in every radius, so the mesh may leave the true surface on both sides (which halves what it needs).
 * A round ellipsoid (longest radius at most twice the shortest) is a geodesic subdivision of the icosahedron, whose nearly equal triangles waste none; a long or flat one has the poles on its longest axis, rings and parallels counted apart and the parallels closer where the meridian is curved. Every other solid is the kernel's with the fewest segments per circle whose distance stays within the tolerance: a capsule and a rounded box are judged as doubly curved, a revolved profile and a loft ring by ring, and segment counts a solid authors itself are kept. A capsule that needs fewer than 12 segments takes the fewest even number that serves, a thicker one a multiple of 12 and lofts 48, 96 or 192 beyond that, so that overlapping branches do not cut through each other in slivers.
 * A loft of round sections that fixes neither segments nor a rotation (see `roundLoft`) is meshed longer by the tolerance like a capsule and gives every ring its own count, so the thin reaches of a tapering twig take few sides.
 * @see ../📏️segments/🟦️.ts — how the kernel turns a quality into segments
 * @see ../🧱️solid/🟦️.ts — `tessellateSolid`, `placeSolid` */
import type { CapsuleSolid, EllipsoidSolid, LoftSolid, Quality, Solid } from "../../🧬️schema/🟦️.ts";
import { TAU, add, cross, dot, identity4, mul, normalize, sub, type M4, type V3 } from "../../🧮️math/🟦️.ts";
import * as portable from "../../🧮️math/🎯️portable/🟦️.ts";
import { loftFrames, roundLoft } from "../🧵️loft/🟦️.ts";
import { MeshBuilder, gridSurface, type Geometry } from "../🧱️builder/🟦️.ts";
import { placeSolid, tessellateSolid } from "../🧱️solid/🟦️.ts";

const FEWEST = 4;
const MOST = 256;
const LOFT_SAMPLES = 8;
const CELL_SAMPLES = 4;
const MERIDIAN_STEPS = 96;
const PLAN_LIMIT = 4096;
const PLAN_GRAIN = 1.1;
const ROUNDISH = 2;
const FINEST = 64;
const TUBE = 12;
const THICK = 48;
const ROUNDING = 1 + 1e-9;

type Point = readonly [number, number, number];

/** 📐️ The distance of a point from a flat convex quadrilateral whose corners run around it; corners may coincide, as at a pole. */
function distanceToFacet(p: Point, corners: readonly Point[]): number {
  let nx = 0, ny = 0, nz = 0;
  for (let i = 0; i < 4; i++) {
    const a = corners[i]!, b = corners[(i + 1) % 4]!;
    nx += (a[1] - b[1]) * (a[2] + b[2]);
    ny += (a[2] - b[2]) * (a[0] + b[0]);
    nz += (a[0] - b[0]) * (a[1] + b[1]);
  }
  let inside = true, nearest = Infinity;
  for (let i = 0; i < 4; i++) {
    const a = corners[i]!, b = corners[(i + 1) % 4]!;
    const ex = b[0] - a[0], ey = b[1] - a[1], ez = b[2] - a[2], px = p[0] - a[0], py = p[1] - a[1], pz = p[2] - a[2];
    const square = ex * ex + ey * ey + ez * ez;
    if (square === 0) continue;
    if (nx * (ey * pz - ez * py) + ny * (ez * px - ex * pz) + nz * (ex * py - ey * px) < 0) inside = false;
    const t = Math.max(0, Math.min(1, (px * ex + py * ey + pz * ez) / square));
    nearest = Math.min(nearest, Math.hypot(px - t * ex, py - t * ey, pz - t * ez));
  }
  const a = corners[0]!;
  return inside ? Math.abs((p[0] - a[0]) * nx + (p[1] - a[1]) * ny + (p[2] - a[2]) * nz) / Math.hypot(nx, ny, nz) : nearest;
}

/** 🥚️ The rings and parallels of an ellipsoid mesh: `radii` after the cyclic exchange of axes that puts the longest one on the poles (`turn` steps), the latitudes from pole to pole and the segments per ring. */
type Plan = { readonly turn: number; readonly segments: number; readonly latitudes: readonly number[] };

const PLANS = new Map<string, Plan>();

const MERIDIAN = Array.from({ length: MERIDIAN_STEPS }, (_, i) => -Math.PI / 2 + (Math.PI * (i + 0.5)) / MERIDIAN_STEPS).flatMap((beta) => [portable.cos(beta), portable.sin(beta)]);

/** 🌐️ `count` bands of latitude, closer where the meridian ellipse of half axes `polar` and `radial` is curved: equal shares of the integral of the square root of the curvature along it. */
function latitudesOf(polar: number, radial: number, count: number): number[] {
  const sums = [0];
  for (let i = 0; i < MERIDIAN_STEPS; i++) {
    const c = MERIDIAN[2 * i]!, s = MERIDIAN[2 * i + 1]!;
    sums.push(sums[i]! + 1 / Math.sqrt(Math.sqrt(polar * polar * c * c + radial * radial * s * s)));
  }
  const out = [-Math.PI / 2];
  for (let i = 1, at = 0; i < count; i++) {
    const share = (sums[MERIDIAN_STEPS]! * Math.min(i, count - i)) / count;
    if (i * 2 <= count) {
      while (sums[at + 1]! < share) at++;
      out.push(-Math.PI / 2 + (Math.PI * (at + (share - sums[at]!) / (sums[at + 1]! - sums[at]!))) / MERIDIAN_STEPS);
    } else out.push(-out[count - i]!);
  }
  out.push(Math.PI / 2);
  return out;
}

/** 📏️ How far the surface of `radii` gets from the mesh of a plan whose vertices lie on the ellipsoid longer by `chordM`: sampled over every facet of one octant, stopping beyond `chordM`. */
function ellipsoidDistance([rx, ry, rz]: readonly number[], chordM: number, { segments, latitudes }: Plan): number {
  const around = Array.from({ length: Math.ceil(segments / 4) * CELL_SAMPLES + 1 }, (_, j) => (TAU * j) / (segments * CELL_SAMPLES)).map((theta) => [Math.cos(theta), Math.sin(theta)] as const);
  let worst = 0;
  for (let i = 0; i < Math.ceil((latitudes.length - 1) / 2); i++) {
    const lo = latitudes[i]!, hi = latitudes[i + 1]!;
    const along = Array.from({ length: CELL_SAMPLES + 1 }, (_, u) => lo + ((hi - lo) * u) / CELL_SAMPLES).map((beta) => [Math.cos(beta), Math.sin(beta)] as const);
    for (let j = 0; j < Math.ceil(segments / 4); j++) {
      const at = (grow: number, u: number, v: number): Point => {
        const [cb, sb] = along[u]!, [ct, st] = around[j * CELL_SAMPLES + v]!;
        return [(rx! + grow) * cb * st, (ry! + grow) * sb, (rz! + grow) * cb * ct];
      };
      const corners = [at(chordM, 0, 0), at(chordM, 0, CELL_SAMPLES), at(chordM, CELL_SAMPLES, CELL_SAMPLES), at(chordM, CELL_SAMPLES, 0)];
      for (let u = 0; u <= CELL_SAMPLES; u++)
        for (let v = 0; v <= CELL_SAMPLES; v++) worst = Math.max(worst, distanceToFacet(at(0, u, v), corners));
      if (worst > chordM * ROUNDING) return worst;
    }
  }
  return worst;
}

/** 🗺️ The plan of the fewest triangles found for an ellipsoid: started from the sagitta of its ring and meridian, refined until it is within the tolerance and then thinned while it stays there. */
function planOf(measured: readonly number[], chordM: number): Plan {
  const steps = measured.map((r) => Math.ceil(Math.log(Math.max(r / chordM, 1)) / Math.log(PLAN_GRAIN)));
  const radii = steps.map((step) => chordM * Math.pow(PLAN_GRAIN, step));
  const key = `${steps.join(" ")} ${chordM}`;
  const known = PLANS.get(key);
  if (known !== undefined) return known;
  const turn = (radii.indexOf(Math.max(...radii)) + 2) % 3;
  const turned = [0, 1, 2].map((i) => radii[(i + turn) % 3]!);
  const [across, polar, along] = turned as [number, number, number];
  const ring = Math.max(across, along);
  const plan = (segments: number, bands: number): Plan => ({ turn, segments, latitudes: latitudesOf(polar, ring, bands) });
  const within = (segments: number, bands: number): boolean => ellipsoidDistance(turned, chordM, plan(segments, bands)) <= chordM * ROUNDING;
  let meridian = 0;
  for (let i = 0; i < MERIDIAN_STEPS; i++) {
    meridian += (Math.PI / MERIDIAN_STEPS) * Math.sqrt((polar * ring) / Math.hypot(polar * MERIDIAN[2 * i]!, ring * MERIDIAN[2 * i + 1]!));
  }
  let segments = Math.min(MOST, Math.max(FEWEST, 2 * Math.ceil(Math.PI / (2 * portable.acos(Math.max(-1, 1 - chordM / ring))))));
  let bands = Math.min(MOST / 2, Math.max(2, Math.ceil(meridian / Math.sqrt(8 * chordM))));
  while (!within(segments, bands) && (segments < MOST || bands < MOST / 2)) {
    segments = Math.min(MOST, segments + 2 * Math.ceil(segments / 32));
    bands = Math.min(MOST / 2, bands + Math.ceil(bands / 16));
  }
  while (bands > 2 && within(segments, bands - 1)) bands--;
  while (segments > FEWEST && within(segments - 2, bands)) segments -= 2;
  const made = plan(segments, bands);
  if (PLANS.size >= PLAN_LIMIT) PLANS.delete(PLANS.keys().next().value!);
  PLANS.set(key, made);
  return made;
}

type Sphere = { readonly points: readonly Point[]; readonly triangles: readonly number[]; readonly reach: number };

const SPHERES = new Map<number, Sphere>();

/** ⚽️ The icosahedron with every edge cut in `frequency` pieces, pushed out to the unit sphere; `reach` is the radius of the largest ball it holds. */
function geodesicOf(frequency: number): Sphere {
  const known = SPHERES.get(frequency);
  if (known !== undefined) return known;
  const g = (1 + Math.sqrt(5)) / 2;
  const corners: Point[] = [[-1, g, 0], [1, g, 0], [-1, -g, 0], [1, -g, 0], [0, -1, g], [0, 1, g], [0, -1, -g], [0, 1, -g], [g, 0, -1], [g, 0, 1], [-g, 0, -1], [-g, 0, 1]];
  const faces = [0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1, 8, 3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1];
  const points: Point[] = [], ids = new Map<string, number>(), triangles: number[] = [];
  let reach = 1;
  for (let f = 0; f < faces.length; f += 3) {
    const face = [faces[f]!, faces[f + 1]!, faces[f + 2]!];
    const at = (i: number, j: number): number => {
      const weights = [frequency - i - j, i, j];
      const key = face.map((corner, k) => [corner, weights[k]!] as const).filter(([, weight]) => weight > 0).sort((a, b) => a[0] - b[0]).join(" ");
      let id = ids.get(key);
      if (id === undefined) {
        const [x, y, z] = [0, 1, 2].map((axis) => face.reduce((sum, corner, k) => sum + weights[k]! * corners[corner]![axis]!, 0));
        const length = Math.sqrt(x! * x! + y! * y! + z! * z!);
        ids.set(key, (id = points.push([x! / length, y! / length, z! / length]) - 1));
      }
      return id;
    };
    for (let i = 0; i < frequency; i++)
      for (let j = 0; i + j < frequency; j++) {
        triangles.push(at(i, j), at(i + 1, j), at(i, j + 1));
        if (i + j + 1 < frequency) triangles.push(at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
      }
  }
  for (let t = 0; t < triangles.length; t += 3) {
    const [a, b, c] = [points[triangles[t]!]!, points[triangles[t + 1]!]!, points[triangles[t + 2]!]!];
    const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    const n = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
    reach = Math.min(reach, Math.abs(n[0]! * a[0] + n[1]! * a[1] + n[2]! * a[2]) / Math.sqrt(n[0]! * n[0]! + n[1]! * n[1]! + n[2]! * n[2]!));
  }
  const made = { points, triangles, reach };
  SPHERES.set(frequency, made);
  return made;
}

/** 🔮️ The coarsest geodesic mesh of a round ellipsoid of `radii` within `chordM`: a support `|Du|` grows by at least `chordM · g` with radii longer by `chordM` (`g = 2√(ab) / (a + b)` of the longest and shortest radius), so a mesh holding the ball `reach` misses by at most `(1 - reach) · longest - reach · chordM · g`. */
function geodesicFor(radii: readonly number[], chordM: number): Sphere {
  const longest = Math.max(...radii), shortest = Math.min(...radii);
  const gain = (2 * Math.sqrt(longest * shortest)) / (longest + shortest);
  let frequency = 1;
  while (frequency < FINEST && (1 - geodesicOf(frequency).reach) * longest - geodesicOf(frequency).reach * chordM * gain > chordM) frequency++;
  return geodesicOf(frequency);
}

/** 🥚️ The mesh of one copy of an ellipsoid before its `transform`, for a tolerance measured after it. */
function ellipsoidMesh(solid: EllipsoidSolid, chordM: number): Geometry {
  const scale = (solid.transform?.scale ?? [1, 1, 1]).map((s) => Math.abs(s) || 1);
  const radii = solid.radii.map((r, i) => r * scale[i]!);
  if (Math.max(...radii) <= ROUNDISH * Math.min(...radii)) {
    const { points, triangles } = geodesicFor(radii, chordM);
    const long = radii.map((r) => r + chordM);
    return {
      positions: points.flatMap((p) => p.map((v, axis) => (v * long[axis]!) / scale[axis]!)),
      normals: points.flatMap((p) => normalize(p.map((v, axis) => (v * scale[axis]!) / long[axis]!) as [number, number, number])),
      indices: [...triangles],
    };
  }
  const { turn, segments, latitudes } = planOf(radii, chordM);
  const outer = [0, 1, 2].map((i) => radii[(i + turn) % 3]! + chordM);
  const back = (v: readonly number[]): [number, number, number] => [v[(3 - turn) % 3]!, v[(4 - turn) % 3]!, v[(5 - turn) % 3]!];
  const builder = new MeshBuilder();
  gridSurface(builder, latitudes.length, segments, true, (i, j) => {
    const pole = i === 0 || i === latitudes.length - 1;
    const beta = latitudes[i]!, theta = (TAU * j) / segments, c = portable.cos(beta);
    const [x, y, z] = pole ? [0, i === 0 ? -outer[1]! : outer[1]!, 0] : [outer[0]! * c * portable.sin(theta), outer[1]! * portable.sin(beta), outer[2]! * c * portable.cos(theta)];
    const p = back([x!, y!, z!]).map((v, axis) => v / scale[axis]!);
    return { p: p as [number, number, number], n: normalize(back([x! / outer[0]! ** 2, y! / outer[1]! ** 2, z! / outer[2]! ** 2]).map((v, axis) => v * scale[axis]!) as [number, number, number]) };
  });
  return builder.build();
}

/** 🧵️ The largest sagitta of a chord of any section ring plus, between two sections, half the gap between the diagonals of a skew cell, by which either way of cutting it can miss the skin. */
function loftDeviation(sections: LoftSolid["sections"], segments: number): number {
  let sagitta = 0;
  const { frames, turn } = loftFrames(sections);
  const rings = sections.map(({ at, rx, ry, exponent = 2 }, i) => {
    const e = 2 / exponent;
    const on = (theta: number): [number, number] => {
      const c = Math.cos(theta), s = Math.sin(turn[i]! * theta);
      return e === 1 ? [rx * c, ry * s] : [rx * Math.sign(c) * Math.pow(Math.abs(c), e), ry * Math.sign(s) * Math.pow(Math.abs(s), e)];
    };
    return Array.from({ length: segments }, (_, j): Point => {
      const [ax, ay] = on((TAU * j) / segments), [bx, by] = on((TAU * (j + 1)) / segments);
      const dx = bx - ax, dy = by - ay, square = dx * dx + dy * dy;
      for (let k = 1; k < LOFT_SAMPLES; k++) {
        const [px, py] = on((TAU * (j + k / LOFT_SAMPLES)) / segments);
        const t = square > 0 ? Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / square)) : 0;
        sagitta = Math.max(sagitta, Math.hypot(px - ax - t * dx, py - ay - t * dy));
      }
      const { x, y } = frames[i]!;
      return [at[0] + ax * x[0] + ay * y[0], at[1] + ax * x[1] + ay * y[1], at[2] + ax * x[2] + ay * y[2]];
    });
  });
  let skew = 0;
  for (let i = 0; i + 1 < rings.length; i++)
    for (let j = 0; j < segments; j++) {
      const a = rings[i]![j]!, b = rings[i]![(j + 1) % segments]!, c = rings[i + 1]![j]!, d = rings[i + 1]![(j + 1) % segments]!;
      const u = [d[0] - a[0], d[1] - a[1], d[2] - a[2]], v = [c[0] - b[0], c[1] - b[1], c[2] - b[2]];
      const n = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
      const length = Math.hypot(n[0]!, n[1]!, n[2]!);
      if (length > 0) skew = Math.max(skew, Math.abs(n[0]! * (b[0] - a[0]) + n[1]! * (b[1] - a[1]) + n[2]! * (b[2] - a[2])) / length);
    }
  return sagitta + skew / 2;
}

/** 📏️ The distance in metres, bounded from above or sampled, between the surface of one copy of a solid after its `transform` and the kernel's mesh of it with `segments` segments per circle; 0 where the segments change nothing. Not for ellipsoids, whose mesh {@link tessellateWithin} plans itself. */
export function deviationOf(solid: Solid, segments: number): number {
  const largest = Math.max(...(solid.transform?.scale ?? [1, 1, 1]).map(Math.abs));
  const half = Math.PI / segments;
  switch (solid.kind) {
    case "capsule":
      return largest * Math.max(solid.r0, solid.r1) * Math.max(1, solid.lateralScale ?? 1) * (1 - portable.cos(half) * portable.cos(Math.PI / (4 * Math.max(2, Math.ceil(segments / 4)))));
    case "box": {
      const radius = Math.max(0, Math.min(solid.cornerRadius ?? 0, ...solid.size.map((size) => size / 2)));
      return largest * radius * (1 - portable.cos(Math.PI / (8 * Math.max(2, Math.ceil(segments / 4)))) ** 2);
    }
    case "revolve":
      return solid.segments !== undefined ? 0 : largest * Math.max(0, ...solid.profile.map((p) => p[1])) * Math.max(1, solid.lateralScale ?? 1) * (1 - portable.cos(half));
    case "loft":
      return solid.segments !== undefined ? 0 : largest * loftDeviation(solid.sections, segments);
    default:
      return 0;
  }
}

/** 🎚️ The quality that tessellates a solid with the fewest segments (even, 4 to 256) whose {@link deviationOf} stays within `chordM`: doubled until within, then halved in between. */
export function qualityWithin(solid: Solid, chordM: number): Quality {
  let below = FEWEST / 2 - 1, within = FEWEST / 2;
  while (within < MOST / 2 && deviationOf(solid, 2 * within) > chordM) [below, within] = [within, Math.min(MOST / 2, 2 * within)];
  while (within - below > 1) {
    const middle = (below + within) >> 1;
    if (deviationOf(solid, 2 * middle) > chordM) below = middle;
    else within = middle;
  }
  return { chordM, minSegments: 2 * within, maxSegments: 2 * within };
}

/** 🪈️ The quality of a tube, which overlaps its neighbours in a chain of branches: rings that share their corners let coinciding facets lie on one another instead of cutting through, so from {@link TUBE} segments on the counts climb a short ladder of multiples of it (`next`) until within `chordM`; a tube that needs fewer overlaps within the tolerance and takes the fewest. */
function tubeQuality(solid: Solid, chordM: number, next: (segments: number) => number): Quality {
  let segments = FEWEST;
  while (segments < TUBE && deviationOf(solid, segments) > chordM) segments += 2;
  while (next(segments) <= MOST && deviationOf(solid, segments) > chordM) segments = next(segments);
  return { chordM, minSegments: segments, maxSegments: segments };
}

const finer = (segments: number): number => segments + TUBE;
const coarser = (segments: number): number => Math.max(THICK, 2 * segments);

/** 🧭️ A ring of a round loft in a drawing: its centre, the radius of its mesh and the axes its angles start from. */
type Ring = { readonly at: V3; readonly radius: number; readonly x: V3; readonly y: V3 };

/** 🎗️ The rings of a loft of round sections in the carried frames of {@link loftFrames}, every radius longer by `grow`. */
function ringsOf(sections: LoftSolid["sections"], grow: number): Ring[] {
  const { frames } = loftFrames(sections);
  return sections.map((section, i) => ({ at: [section.at[0], section.at[1], section.at[2]], radius: section.rx + grow, x: frames[i]!.x, y: frames[i]!.y }));
}

const spoke = ({ x, y }: Ring, theta: number): V3 => add(mul(x, portable.cos(theta)), mul(y, portable.sin(theta)));

const rimOf = (ring: Ring, count: number): V3[] => Array.from({ length: count }, (_, j) => add(ring.at, mul(spoke(ring, (TAU * j) / count), ring.radius)));

/** 🪢️ Half the widest gap between the two diagonals of a cell of the skin between two rings of `count` corners: how far either way of cutting a cell misses the skin. */
function skewOf(a: Ring, b: Ring, count: number): number {
  const [near, far] = [rimOf(a, count), rimOf(b, count)];
  let skew = 0;
  for (let j = 0; j < count; j++) {
    const k = (j + 1) % count;
    const n = cross(sub(far[k]!, near[j]!), sub(far[j]!, near[k]!));
    const length = Math.hypot(n[0], n[1], n[2]);
    if (length > 0) skew = Math.max(skew, Math.abs(dot(n, sub(near[k]!, near[j]!))) / length);
  }
  return skew / 2;
}

/** 🎚️ The fewest corners of every ring whose sagitta, with the skew of the cells to its neighbours, stays within `spare` metres. */
function cornersOf(rings: readonly Ring[], spare: number): number[] {
  return rings.map((ring, i) => {
    const off = (count: number): number => ring.radius * (1 - portable.cos(Math.PI / count)) + Math.max(i > 0 ? skewOf(rings[i - 1]!, ring, count) : 0, i + 1 < rings.length ? skewOf(ring, rings[i + 1]!, count) : 0);
    let count = Math.max(FEWEST, Math.ceil(Math.PI / portable.acos(Math.max(-1, 1 - spare / Math.max(ring.radius, spare / 2)))));
    while (count < MOST && off(count) > spare) count++;
    return count;
  });
}

/** 🥁️ The skin of rings with their own counts, closed between neighbours by the corner that comes next around, with the end caps of the loft. */
function skinOf(rings: readonly Ring[], counts: readonly number[], capStart: boolean, capEnd: boolean): Geometry {
  const builder = new MeshBuilder();
  const rows = rings.map((ring, i) => rimOf(ring, counts[i]!).map((p) => builder.vertex(p, normalize(sub(p, ring.at)))));
  for (let i = 0; i + 1 < rows.length; i++) {
    const [a, b] = [rows[i]!, rows[i + 1]!];
    for (let j = 0, k = 0; j < a.length || k < b.length; ) {
      if (k >= b.length || (j < a.length && (j + 1) * b.length <= (k + 1) * a.length)) builder.triangle(a[j % a.length]!, a[(j + 1) % a.length]!, b[k % b.length]!), j++;
      else builder.triangle(a[j % a.length]!, b[(k + 1) % b.length]!, b[k % b.length]!), k++;
    }
  }
  const cap = (i: number, forward: boolean): void => {
    const ring = rings[i]!;
    const outward = mul(cross(ring.x, ring.y), forward ? 1 : -1);
    const centre = builder.vertex(ring.at, outward);
    const ids = rimOf(ring, counts[i]!).map((p) => builder.vertex(p, outward));
    ids.forEach((id, j) => {
      const next = ids[(j + 1) % ids.length]!;
      if (forward) builder.triangle(centre, id, next);
      else builder.triangle(centre, next, id);
    });
  };
  if (capStart) cap(0, false);
  if (capEnd) cap(rings.length - 1, true);
  return builder.build();
}

/** 🧵️ A loft for a drawing: one of round sections, under a uniform scale, as the {@link skinOf} rings longer by the tolerance with twice the distance to spend; any other as the kernel meshes it. */
function loftMesh(solid: LoftSolid, chordM: number, extra: M4): Geometry {
  const [sx, sy, sz] = (solid.transform?.scale ?? [1, 1, 1]).map(Math.abs);
  const round = solid.segments === undefined && roundLoft(solid.sections);
  if (!round || sx !== sy || sy !== sz || sx === 0) return tessellateSolid(solid, tubeQuality(solid, chordM, coarser), extra);
  const rings = ringsOf(solid.sections, chordM / sx!);
  return placeSolid(solid, skinOf(rings, cornersOf(rings, (2 * chordM) / sx!), solid.capStart === true, solid.capEnd === true), extra);
}

/** 💊️ A capsule with radii longer by the tolerance and the fewest segments whose mesh stays within it of the true one, where its scale and cross section are round; otherwise the kernel's inscribed mesh. */
function capsuleMesh(solid: CapsuleSolid, chordM: number, extra: M4): Geometry {
  const [sx, sy, sz] = (solid.transform?.scale ?? [1, 1, 1]).map(Math.abs);
  if (sx !== sy || sy !== sz || sx === 0 || (solid.lateralScale ?? 1) !== 1) return tessellateSolid(solid, tubeQuality(solid, chordM, finer), extra);
  const longer = { ...solid, r0: solid.r0 + chordM / sx!, r1: solid.r1 + chordM / sx! };
  return tessellateSolid(longer, tubeQuality(longer, 2 * chordM, finer), extra);
}

/** 🖊️ The geometry of a solid for a drawing, within `chordM` metres of its true surface, placed like {@link tessellateSolid} places it. */
export function tessellateWithin(solid: Solid, chordM: number, extra: M4 = identity4()): Geometry {
  switch (solid.kind) {
    case "ellipsoid": return placeSolid(solid, ellipsoidMesh(solid, chordM), extra);
    case "capsule": return capsuleMesh(solid, chordM, extra);
    case "loft": return loftMesh(solid, chordM, extra);
    default: return tessellateSolid(solid, qualityWithin(solid, chordM), extra);
  }
}
