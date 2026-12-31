import { readTopology, type Coordinates, type SolidTopology } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";

const equal = (a: readonly number[], b: readonly number[]) => a.length === b.length && a.every((v, i) => v === b[i]);
const subtract = (a: Coordinates, b: Coordinates): Coordinates => [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
const cross = (a: Coordinates, b: Coordinates): Coordinates => [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
const dot = (a: Coordinates, b: Coordinates) => a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const integer = (n: number) => Number.isInteger(n) && Math.abs(n) <= 1024;
const axis = (v: Coordinates) => v.every(n => n === 0 || Math.abs(n) === 1) && v.filter(n => n !== 0).length === 1;

/** 📦️ Certifies the bounded native integer-grid box subset of a parsed exchange value. */
export function certifyBox(value: unknown): Coordinates | null {
  try { return certifyValidatedBox(readTopology(value)); } catch { return null; }
}

/** 📦️ Certifies topology returned by readTopology, provided it has not since been mutated. */
export function certifyValidatedBox(b: SolidTopology): Coordinates | null {
  try {
    if (b.vertices.length !== 8 || b.edges.length !== 12 || b.faces.length !== 6 || b.shells.length !== 1 || b.solids.length !== 1) return null;
    const records = b as unknown as { vertices: { label: string }[]; edges: { label: string }[]; faces: { label: string; tolerance: number }[]; shells: { label: string }[]; solids: { label: string }[] };
    if ([...records.vertices, ...records.edges, ...records.faces, ...records.shells, ...records.solids].some(v => v.label === "18446744073709551615")) return null;
    if ([...b.vertices, ...b.edges, ...records.faces].some(v => v.tolerance > 1e-9)) return null;
    const points = b.vertices.map(v => v.position);
    if (points.some(p => p.some(n => !integer(n) || n < 0))) return null;
    const size: Coordinates = [0, 1, 2].map(i => Math.max(...points.map(p => p[i]))) as Coordinates;
    if (size.some(n => n < 1)) return null;
    const corners = new Set<number>();
    for (const p of points) {
      let mask = 0;
      for (let i = 0; i < 3; i++) {
        if (p[i] === size[i]) mask |= 1 << i;
        else if (p[i] !== 0) return null;
      }
      if (corners.has(mask)) return null;
      corners.add(mask);
    }
    for (const edge of b.edges) {
      const a = points[edge.start]!, d = subtract(points[edge.end]!, a), curve = b.curves3[edge.curve]!;
      if (!equal(edge.range, [0, 1]) || d.filter(n => n !== 0).length !== 1 || curve.kind !== "line" || !equal(curve.origin, a) || !equal(curve.direction, d)) return null;
    }
    const sides = new Set<string>();
    for (const face of b.faces) {
      const surface = b.surfaces[face.surface]!;
      if (face.flipped || face.inners.length || surface.kind !== "plane") return null;
      const { origin, x, y, z } = surface.frame;
      if (!axis(x) || !axis(y) || !axis(z) || !equal(cross(x, y), z) || !origin.every(integer)) return null;
      const n = z.findIndex(v => v !== 0), side = z[n] < 0 ? 0 : size[n], key = `${n}:${z[n]}`;
      if (sides.has(key)) return null;
      sides.add(key);
      const ring = b.loops[face.outer]!.coedges;
      if (ring.length !== 4) return null;
      const poly: Coordinates[] = [];
      for (const c of ring) {
        const edge = b.edges[c.edge]!, pcurve = b.curves2[c.pcurve]!;
        if (!equal(c.range, [0, 1]) || pcurve.kind !== "line" || ![...pcurve.origin, ...pcurve.direction].every(integer)) return null;
        for (const t of [0, 1]) {
          const u = pcurve.origin[0]+pcurve.direction[0]*t, v = pcurve.origin[1]+pcurve.direction[1]*t;
          const actual = origin.map((a, i) => a+x[i]*u+y[i]*v);
          if (!equal(actual, points[t ? edge.end : edge.start]!)) return null;
        }
        const q = points[c.forward ? edge.start : edge.end]!;
        if (q[n] !== side || poly.some(p => equal(p, q))) return null;
        poly.push(q);
      }
      for (let i = 0; i < 4; i++) if (dot(cross(subtract(poly[(i+1)%4]!, poly[i]!), subtract(poly[(i+2)%4]!, poly[(i+1)%4]!)), z) <= 0) return null;
    }
    return sides.size === 6 ? size : null;
  } catch { return null; }
}
