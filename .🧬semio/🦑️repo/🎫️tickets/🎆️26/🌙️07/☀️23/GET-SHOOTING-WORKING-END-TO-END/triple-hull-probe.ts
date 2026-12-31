import { generateSphereCut } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🌐️sphere-cut/🟦️.ts";
import { generateFloat32Hull, type HullPoint } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🌐️sphere-cut/float32-hull.ts";

const stock = { center: [0, 0, 0] as const, radius: 3 };
const a = { center: [2, 1.5, 0] as const, radius: 2.5 };
const b = { center: [2, -1.5, 0] as const, radius: 2.5 };
const centers = [stock.center, a.center, b.center];
const spheres = [stock, a, b];
const pairs = [[0, 1], [0, 2], [1, 2]] as const;
const finish = <T>(g: Generator<unknown, T, void>) => { let x = g.next(); while (x.done !== true) x = g.next(); return x.value; };
const frames = pairs.map(([i, j]) => { const r = finish(generateSphereCut(spheres[i], spheres[j], { maxAngle: Math.PI / 8, maxTriangles: 200000 })).rim; return { ...r, center: r.center.map((v, k) => v + centers[i][k]) }; });
const ends = [[2.25, 0, 3 * Math.sqrt(7) / 4], [2.25, 0, -3 * Math.sqrt(7) / 4]];
const dot = (a: readonly number[], b: readonly number[]) => a.reduce((s, v, k) => s + v * b[k], 0);
const distance = (a: readonly number[], b: readonly number[]) => Math.hypot(...a.map((v, k) => v - b[k]));
const arcs = frames.map((f, index) => {
  const angles = ends.map((p) => Math.atan2(dot(p.map((v, k) => v - f.center[k]), f.v), dot(p.map((v, k) => v - f.center[k]), f.u)));
  let span = (angles[1] - angles[0] + 2 * Math.PI) % (2 * Math.PI);
  const point = (angle: number) => f.center.map((v, k) => v + f.radius * (f.u[k] * Math.cos(angle) + f.v[k] * Math.sin(angle)));
  const third = index === 0 ? b : index === 1 ? a : stock;
  if ((distance(point(angles[0] + span / 2), third.center) < third.radius) !== (index === 2)) span -= 2 * Math.PI;
  const count = Math.ceil(Math.abs(span) / (Math.PI / 8));
  return Array.from({ length: count + 1 }, (_, i) => (i === 0 ? ends[0] : i === count ? ends[1] : point(angles[0] + span * i / count)).map(Math.fround) as HullPoint);
});
console.log("arc segments", arcs.map((arc) => arc.length - 1));
for (let k = 0; k < 3; k++) {
  const [i, j] = [[0, 1], [0, 2], [1, 2]][k];
  const boundary = [...arcs[i], ...arcs[j].slice(1, -1).reverse()];
  const candidates: HullPoint[] = [...boundary];
  const sphere = spheres[k];
  for (let lat = 0; lat <= 8; lat++) for (let lon = 0; lon < (lat === 0 || lat === 8 ? 1 : 16); lon++) {
    const t = Math.PI * lat / 8, p = 2 * Math.PI * lon / 16;
    const v = [sphere.center[0] + sphere.radius * Math.sin(t) * Math.cos(p), sphere.center[1] + sphere.radius * Math.sin(t) * Math.sin(p), sphere.center[2] + sphere.radius * Math.cos(t)] as HullPoint;
    if (k === 0 ? distance(v, a.center) > a.radius + 1e-6 && distance(v, b.center) > b.radius + 1e-6 : distance(v, stock.center) < stock.radius - 1e-6 && distance(v, spheres[3 - k].center) > spheres[3 - k].radius + 1e-6) candidates.push(v);
  }
  const interior = candidates.slice(boundary.length);
  for (const edge of boundary) {
    const nearest = interior.reduce((best, point) => distance(point, edge) < distance(best, edge) ? point : best);
    const v = edge.map((coordinate, axis) => (coordinate - sphere.center[axis]) * 0.8 + (nearest[axis] - sphere.center[axis]) * 0.2);
    const length = Math.hypot(...v);
    candidates.push(v.map((coordinate, axis) => sphere.center[axis] + sphere.radius * coordinate / length) as HullPoint);
  }
  try {
    const hull = finish(generateFloat32Hull(candidates, { maxVertices: 512, maxFaces: 1020, maxChecks: 2000000, requiredIndices: boundary.map((_, i) => i) }));
    const retained = [] as number[], removed = [] as number[];
    for (let n = 0; n < hull.indices.length; n += 3) { const face = hull.indices.slice(n, n + 3); (face.every((id) => id < boundary.length) ? removed : retained).push(...face); }
    const edges = new Map<string, number>();
    for (let n = 0; n < retained.length; n += 3) for (let q = 0; q < 3; q++) { const x = retained[n + q], y = retained[n + (q + 1) % 3], key = [Math.min(x, y), Math.max(x, y)].join(":"); edges.set(key, (edges.get(key) ?? 0) + 1); }
    const expected = boundary.map((_, n) => [Math.min(n, (n + 1) % boundary.length), Math.max(n, (n + 1) % boundary.length)].join(":"));
    console.log(JSON.stringify({ patch: k, boundary: boundary.length, candidates: candidates.length, retained: retained.length / 3, removed: removed.length / 3, expectedEdges: expected.filter((key) => edges.get(key) === 1).length, actualEdges: [...edges.values()].filter((n) => n === 1).length }));
  } catch (e) { console.log("patch", k, String(e)); }
}
