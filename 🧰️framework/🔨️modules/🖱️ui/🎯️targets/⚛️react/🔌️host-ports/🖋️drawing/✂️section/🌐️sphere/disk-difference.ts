/** 🟠 Computes the circular boundaries of a planar difference of two sphere sections. */
import { exactCircleTripleContact } from "../../../🔪️solid-cut/🌐️sphere-source/contact.ts";
import { Vector3, type Matrix4 } from "three";
import type { SectionPoint } from "../../../✂️section-cut/🟦️.ts";
import { ellipseArc, type SectionView } from "../📐️conic/🟦️.ts";

export interface SectionDisk {
  readonly center: Vector3;
  readonly radius: number;
}

const TURN = 2 * Math.PI;

const coincides = (first: SectionDisk, second: SectionDisk) => first.radius === second.radius && first.center.equals(second.center);

async function arc(view: SectionView, projection: Matrix4, disk: SectionDisk, u: Vector3, v: Vector3, from: number, to: number): Promise<SectionPoint[] | undefined> {
  return ellipseArc(view, projection, disk.center, u.clone().multiplyScalar(disk.radius), v.clone().multiplyScalar(disk.radius), from, to);
}

/** ✂️ Returns ordered loops for stock minus tool, or defers a numerically ambiguous boundary. */
export async function diskDifference(view: SectionView, projection: Matrix4, stock: SectionDisk, tool: SectionDisk | undefined, normal: Vector3, tolerance: number): Promise<SectionPoint[][] | undefined> {
  const delta = tool?.center.clone().sub(stock.center);
  const distance = delta?.length() ?? 0;
  const radial = new Vector3(Math.abs(normal.x) < 0.9 ? 1 : 0, Math.abs(normal.x) < 0.9 ? 0 : 1, 0).cross(normal).normalize();
  const u = delta && distance > tolerance ? delta.multiplyScalar(1 / distance) : radial;
  const v = normal.clone().cross(u);
  const full = async (disk: SectionDisk, direction: 1 | -1) => {
    const loop = await arc(view, projection, disk, u, v, 0, direction * TURN);
    if (!loop) return;
    loop.pop();
    return loop;
  };
  if (!tool || distance > stock.radius + tool.radius + tolerance) {
    const loop = await full(stock, 1);
    if (loop) return [loop];
    return;
  }
  if (distance + stock.radius < tool.radius - tolerance) return [];
  if (distance + tool.radius < stock.radius - tolerance) {
    const outer = await full(stock, 1), hole = await full(tool, -1);
    if (outer && hole) return [outer, hole];
    return;
  }
  if (!(distance < stock.radius + tool.radius - tolerance && distance > Math.abs(stock.radius - tool.radius) + tolerance)) return;

  const scale = Math.max(distance, stock.radius, tool.radius);
  const r = stock.radius / scale, t = tool.radius / scale, d = distance / scale;
  const chord = (d + ((r - t) * (r + t)) / d) / 2;
  const reach = Math.sqrt((r - chord) * (r + chord));
  if (!(reach > 0) || !Number.isFinite(reach)) return;
  const a = Math.atan2(reach, chord), b = Math.atan2(reach, chord - d);
  const outer = await arc(view, projection, stock, u, v, a, TURN - a);
  const inner = await arc(view, projection, tool, u, v, TURN - b, b);
  if (!outer || !inner) return;
  const centre = stock.center.clone().addScaledVector(u, chord * scale);
  outer[0] = centre.clone().addScaledVector(v, reach * scale).toArray();
  outer[outer.length - 1] = centre.addScaledVector(v, -reach * scale).toArray();
  return [[...outer, ...inner.slice(1, -1)]];
}

/** 🔵 Returns stock boundaries after subtracting pairwise disjoint disks. */
export async function diskDifferenceMultiple(view: SectionView, projection: Matrix4, stock: SectionDisk, tools: readonly SectionDisk[], normal: Vector3, tolerance: number): Promise<SectionPoint[][] | undefined> {
  if (tools.length <= 1) return diskDifference(view, projection, stock, tools[0], normal, tolerance);
  if (!Number.isFinite(tolerance) || tolerance < 0 || !Number.isFinite(stock.radius) || stock.radius <= 0 || !Number.isFinite(normal.length()) || normal.length() === 0) return;
  const n = normal.clone().normalize();
  const u = new Vector3(Math.abs(n.x) < 0.9 ? 1 : 0, Math.abs(n.x) < 0.9 ? 0 : 1, 0).cross(n).normalize();
  const v = n.clone().cross(u);
  const disks = [stock, ...tools];
  if (disks.some(disk => !Number.isFinite(disk.radius) || disk.radius <= 0 || ![disk.center.x, disk.center.y, disk.center.z].every(Number.isFinite) || Math.abs(disk.center.clone().sub(stock.center).dot(n)) > tolerance)) return;
  for (let i = 0; i < tools.length; i++) for (let j = i + 1; j < tools.length; j++) {
    if (view.slices.due()) await view.slices.pause();
    if (tools[i]!.center.distanceTo(tools[j]!.center) <= tools[i]!.radius + tools[j]!.radius + tolerance) return;
  }
  const crossings: { disk: SectionDisk; theta: number; a: number; b: number; lower: SectionPoint; upper: SectionPoint }[] = [];
  const holes: SectionDisk[] = [];
  for (const disk of tools) {
    if (view.slices.due()) await view.slices.pause();
    const delta = disk.center.clone().sub(stock.center);
    const distance = delta.length();
    if (distance > stock.radius + disk.radius + tolerance) continue;
    if (distance + stock.radius < disk.radius - tolerance) return [];
    if (distance + disk.radius < stock.radius - tolerance) { holes.push(disk); continue; }
    if (!(distance < stock.radius + disk.radius - tolerance && distance > Math.abs(stock.radius - disk.radius) + tolerance)) return;
    const scale = Math.max(distance, stock.radius, disk.radius);
    const r = stock.radius / scale, t = disk.radius / scale, d = distance / scale;
    const chord = (d + ((r - t) * (r + t)) / d) / 2;
    const reach = Math.sqrt((r - chord) * (r + chord));
    if (!(reach > 0) || !Number.isFinite(reach)) return;
    const theta = Math.atan2(delta.dot(v), delta.dot(u));
    const direction = delta.multiplyScalar(1 / distance);
    const side = n.clone().cross(direction);
    const centre = stock.center.clone().addScaledVector(direction, chord * scale);
    crossings.push({ disk, theta, a: Math.atan2(reach, chord), b: Math.atan2(reach, chord - d), lower: centre.clone().addScaledVector(side, -reach * scale).toArray(), upper: centre.clone().addScaledVector(side, reach * scale).toArray() });
  }
  crossings.sort((left, right) => left.theta - right.theta);
  const loops: SectionPoint[][] = [];
  if (!crossings.length) {
    const outer = await arc(view, projection, stock, u, v, 0, TURN);
    if (!outer) return;
    outer.pop();
    loops.push(outer);
  } else {
    const outer: SectionPoint[] = [];
    for (let i = 0; i < crossings.length; i++) {
      const current = crossings[i]!;
      const next = crossings[(i + 1) % crossings.length]!;
      const end = next.theta - next.a + (i === crossings.length - 1 ? TURN : 0);
      if (!(end > current.theta + current.a)) return;
      const stockArc = await arc(view, projection, stock, u, v, current.theta + current.a, end);
      const toolArc = await arc(view, projection, next.disk, u, v, next.theta - next.b, next.theta + next.b - TURN);
      if (!stockArc || !toolArc) return;
      stockArc[0] = current.upper;
      stockArc[stockArc.length - 1] = next.lower;
      outer.push(...stockArc, ...toolArc.slice(1, -1));
    }
    loops.push(outer);
  }
  for (const disk of holes) {
    const hole = await arc(view, projection, disk, u, v, 0, -TURN);
    if (!hole) return;
    hole.pop();
    loops.push(hole);
  }
  return loops;
}

/** 🫧 Returns stock boundaries with the union of up to two enclosed disks removed. */
export async function diskDifferenceEnclosedUnion(view: SectionView, projection: Matrix4, stock: SectionDisk, tools: readonly SectionDisk[], normal: Vector3, tolerance: number): Promise<SectionPoint[][] | undefined> {
  if (tools.length > 2 || !Number.isFinite(tolerance) || tolerance < 0 || !Number.isFinite(normal.length()) || normal.length() === 0) return;
  const n = normal.clone().normalize();
  const disks = [stock, ...tools];
  if (disks.some(disk => !Number.isFinite(disk.radius) || disk.radius <= 0 || ![disk.center.x, disk.center.y, disk.center.z].every(Number.isFinite) || Math.abs(disk.center.clone().sub(stock.center).dot(n)) > tolerance)) return;
  if (tools.some(tool => tool.center.distanceTo(stock.center) + tool.radius >= stock.radius - tolerance)) return;
  if (tools.length < 2) return diskDifference(view, projection, stock, tools[0], n, tolerance);
  const [first, second] = tools as readonly [SectionDisk, SectionDisk];
  if (coincides(first, second)) return diskDifference(view, projection, stock, first, n, tolerance);
  const delta = second.center.clone().sub(first.center);
  const distance = delta.length();
  if (distance > first.radius + second.radius + tolerance) return diskDifferenceMultiple(view, projection, stock, tools, n, tolerance);
  if (distance + Math.min(first.radius, second.radius) < Math.max(first.radius, second.radius) - tolerance)
    return diskDifference(view, projection, stock, first.radius > second.radius ? first : second, n, tolerance);
  if (!(distance < first.radius + second.radius - tolerance && distance > Math.abs(first.radius - second.radius) + tolerance)) return;
  const u = delta.multiplyScalar(1 / distance), v = n.clone().cross(u);
  const scale = Math.max(distance, first.radius, second.radius);
  const r = first.radius / scale, t = second.radius / scale, d = distance / scale;
  const chord = (d + ((r - t) * (r + t)) / d) / 2;
  const reach = Math.sqrt((r - chord) * (r + chord));
  if (!(reach > 0) || !Number.isFinite(reach)) return;
  const a = Math.atan2(reach, chord), b = Math.atan2(reach, chord - d);
  const left = await arc(view, projection, first, u, v, a, TURN - a);
  const right = await arc(view, projection, second, u, v, TURN - b, TURN + b);
  const outer = await diskDifference(view, projection, stock, undefined, n, tolerance);
  if (!left || !right || !outer?.length) return;
  const centre = first.center.clone().addScaledVector(u, chord * scale);
  left[0] = centre.clone().addScaledVector(v, reach * scale).toArray();
  left[left.length - 1] = centre.addScaledVector(v, -reach * scale).toArray();
  return [...outer, [...left, ...right.slice(1, -1)].reverse()];
}

/** 🌓 Returns all section regions of stock minus a pair of cutter disks. */
export async function diskDifferencePairUnion(view: SectionView, projection: Matrix4, stock: SectionDisk, tools: readonly [SectionDisk, SectionDisk], normal: Vector3, tolerance: number): Promise<SectionPoint[][] | undefined> {
  const disks = [stock, ...tools];
  if (!Number.isFinite(tolerance) || tolerance < 0 || !Number.isFinite(normal.length()) || normal.length() === 0) return;
  const n = normal.clone().normalize();
  if (disks.some(disk => !Number.isFinite(disk.radius) || disk.radius <= 0 || ![disk.center.x, disk.center.y, disk.center.z].every(Number.isFinite) || Math.abs(disk.center.clone().sub(stock.center).dot(n)) > tolerance)) return;
  if (tools.some(tool => coincides(stock, tool))) return [];
  if (coincides(tools[0], tools[1])) return diskDifference(view, projection, stock, tools[0], n, tolerance);
  const u = new Vector3(Math.abs(n.x) < 0.9 ? 1 : 0, Math.abs(n.x) < 0.9 ? 0 : 1, 0).cross(n).normalize();
  const v = n.clone().cross(u);
  type Vertex = { id: number; point: SectionPoint; angle: number };
  const vertices: Vertex[][] = disks.map(() => []);
  const shared: SectionPoint[] = [];
  const triple: { point: Vector3; id: number; pairs: Set<number> }[] = [];
  const contactMargin = Math.max(tolerance, 64 * Number.EPSILON * Math.max(...disks.map(({ radius, center }) =>
    Math.max(radius, Math.abs(center.x), Math.abs(center.y), Math.abs(center.z)))));
  const sphere = ({ center, radius }: SectionDisk) => ({ center: center.toArray(), radius });
  for (let i = 0; i < disks.length; i++) for (let j = i + 1; j < disks.length; j++) {
    await view.slices.tick();
    const first = disks[i]!, second = disks[j]!, delta = second.center.clone().sub(first.center);
    const distance = delta.length(), sum = first.radius + second.radius, difference = Math.abs(first.radius - second.radius);
    if (Math.abs(distance - sum) <= tolerance || Math.abs(distance - difference) <= tolerance) return;
    if (distance > sum || distance < difference) continue;
    const direction = delta.multiplyScalar(1 / distance), side = n.clone().cross(direction);
    const scale = Math.max(distance, first.radius, second.radius);
    const r = first.radius / scale, t = second.radius / scale, d = distance / scale;
    const chord = (d + ((r - t) * (r + t)) / d) / 2;
    const reach = Math.sqrt((r - chord) * (r + chord));
    if (!(reach > 0) || !Number.isFinite(reach)) return;
    const centre = first.center.clone().addScaledVector(direction, chord * scale);
    for (const sign of [-1, 1] as const) {
      const point = centre.clone().addScaledVector(side, sign * reach * scale);
      const third = disks[3 - i - j]!;
      let id: number;
      if (Math.abs(point.distanceTo(third.center) - third.radius) <= contactMargin) {
        if (!exactCircleTripleContact(sphere(first), sphere(second), sphere(third), normal.toArray(), sign)) return;
        const matching = triple.filter(vertex => vertex.point.distanceTo(point) <= 4 * contactMargin);
        if (matching.length > 1 || (!matching.length && triple.length === 2)) return;
        const pair = 3 * i + j;
        const existing = matching[0];
        if (existing?.pairs.has(pair)) return;
        id = existing?.id ?? shared.push(point.toArray()) - 1;
        if (existing) existing.pairs.add(pair);
        else triple.push({ point, id, pairs: new Set([pair]) });
      } else {
        id = shared.push(point.toArray()) - 1;
      }
      for (const index of [i, j]) {
        if (vertices[index]!.some(vertex => vertex.id === id)) continue;
        const offset = new Vector3(...shared[id]!).sub(disks[index]!.center);
        vertices[index]!.push({ id, point: shared[id]!, angle: (Math.atan2(offset.dot(v), offset.dot(u)) + TURN) % TURN });
      }
    }
  }
  if (triple.some(({ pairs }) => pairs.size !== 3)) return;
  type Edge = { from: number; to: number; points: SectionPoint[] };
  const edges: Edge[] = [], loops: SectionPoint[][] = [];
  for (let i = 0; i < disks.length; i++) {
    const disk = disks[i]!, points = vertices[i]!.sort((a, b) => a.angle - b.angle);
    const count = points.length || 1;
    for (let k = 0; k < count; k++) {
      await view.slices.tick();
      const start = points[k], end = points[(k + 1) % count];
      const a = start?.angle ?? 0, b = end ? end.angle + (k === count - 1 ? TURN : 0) : TURN;
      const middle = disk.center.clone().addScaledVector(u, disk.radius * Math.cos((a + b) / 2)).addScaledVector(v, disk.radius * Math.sin((a + b) / 2));
      let keep = true;
      for (let j = 0; j < disks.length; j++) {
        if (j === i) continue;
        const distance = middle.distanceTo(disks[j]!.center) - disks[j]!.radius;
        if (Math.abs(distance) <= tolerance) return;
        if (i === 0 ? distance < 0 : j === 0 ? distance > 0 : distance < 0) keep = false;
      }
      if (!keep) continue;
      const sampled = await arc(view, projection, disk, u, v, i === 0 ? a : b, i === 0 ? b : a);
      if (!sampled) return;
      if (!start || !end) {
        sampled.pop();
        loops.push(sampled);
      } else {
        const from = i === 0 ? start : end, to = i === 0 ? end : start;
        sampled[0] = from.point;
        sampled[sampled.length - 1] = to.point;
        edges.push({ from: from.id, to: to.id, points: sampled });
      }
    }
  }
  const outgoing = new Map<number, Edge>(), incoming = new Set<number>();
  for (const edge of edges) {
    if (outgoing.has(edge.from) || incoming.has(edge.to)) return;
    outgoing.set(edge.from, edge);
    incoming.add(edge.to);
  }
  while (outgoing.size) {
    const first = outgoing.values().next().value as Edge;
    const loop: SectionPoint[] = [];
    let edge = first;
    do {
      outgoing.delete(edge.from);
      loop.push(...edge.points.slice(0, -1));
      const next = outgoing.get(edge.to);
      if (!next && edge.to !== first.from) return;
      if (!next) break;
      edge = next;
    } while (true);
    if (loop.length < 3) return;
    loops.push(loop);
  }
  const signed = (loop: SectionPoint[]) => loop.reduce((sum, point, index) => {
    const a = new Vector3(...point).sub(stock.center), b = new Vector3(...loop[(index + 1) % loop.length]!).sub(stock.center);
    return sum + a.dot(u) * b.dot(v) - a.dot(v) * b.dot(u);
  }, 0);
  const ordered = loops.map(loop => ({ loop, area: signed(loop) })).sort((a, b) => b.area - a.area);
  if (ordered.some(({ area }) => !Number.isFinite(area) || area === 0) || (ordered.length && !(ordered[0]!.area > 0))) return;
  return ordered.map(({ loop }) => loop);
}
