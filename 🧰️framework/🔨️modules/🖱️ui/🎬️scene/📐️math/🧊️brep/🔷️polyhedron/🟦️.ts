import type { Coordinates, SolidTopology } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.cjs";

export interface ConvexPolyhedron {
  readonly faces: readonly { readonly ring: readonly Coordinates[]; readonly normal: Coordinates }[];
  readonly min: Coordinates;
  readonly max: Coordinates;
  readonly tolerance: number;
}

const sub = (a: Coordinates, b: Coordinates): Coordinates => [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
const dot = (a: Coordinates, b: Coordinates) => a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const cross = (a: Coordinates, b: Coordinates): Coordinates => [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
const length = (a: Coordinates) => Math.hypot(...a);
const frozen = (a: Coordinates): Coordinates => Object.freeze([...a]) as unknown as Coordinates;

/** 🔷️ Certifies the convex planar subset of an immutable readTopology graph. */
export function recognizeConvexPolyhedron(b: SolidTopology): ConvexPolyhedron | undefined {
  try {
    if (b.solids.length !== 1 || b.shells.length !== 1 || b.solids[0]!.outer !== 0 || b.solids[0]!.inners.length || b.faces.length < 4 || b.faces.length > 256 || b.vertices.length < 4 || b.vertices.length > 256 || b.edges.length > 512) return;
    const points = b.vertices.map(v => v.position);
    if (points.some(p => p.some(x => !Number.isFinite(x) || Math.abs(x) > 1e12))) return;
    const min = [0,1,2].map(i => Math.min(...points.map(p => p[i]!))) as Coordinates;
    const max = [0,1,2].map(i => Math.max(...points.map(p => p[i]!))) as Coordinates;
    const scale = length(sub(max, min));
    if (!(scale > 0) || !Number.isFinite(scale)) return;
    const faceTolerances = b.faces.map(f => (f as typeof f & { tolerance: number }).tolerance);
    const tolerances = [...b.vertices.map(v => v.tolerance), ...b.edges.map(e => e.tolerance), ...faceTolerances];
    if (tolerances.some(t => !Number.isFinite(t) || t < 0 || t > scale * 1e-7)) return;
    const magnitude = Math.max(scale, ...points.flatMap(p => p.map(Math.abs)));
    const tolerance = Math.max(scale * 1e-10, magnitude * 64 * Number.EPSILON, ...tolerances);
    if (tolerance > scale * 1e-7) return;
    const near = (a: Coordinates, c: Coordinates) => length(sub(a,c)) <= tolerance;
    for (let i=0; i<points.length; i++) for (let j=0; j<i; j++) if (near(points[i]!, points[j]!)) return;
    for (const edge of b.edges) {
      const curve = b.curves3[edge.curve];
      if (edge.kind || !curve || curve.kind !== "line" || edge.start === edge.end) return;
      for (let i=0; i<2; i++) {
        const t = edge.range[i]!, actual = curve.origin.map((x, k) => x + curve.direction[k]! * t) as Coordinates;
        if (!actual.every(Number.isFinite) || !near(actual, points[i ? edge.end : edge.start]!)) return;
      }
    }
    const faces: { ring: readonly Coordinates[]; normal: Coordinates }[] = [];
    for (const face of b.faces) {
      const surface = b.surfaces[face.surface], loop = b.loops[face.outer];
      if (!surface || surface.kind !== "plane" || !loop || face.inners.length || loop.coedges.length < 3 || loop.coedges.length > 256) return;
      const { origin, x, y, z } = surface.frame;
      const normal = (face.flipped ? z.map(v => -v) : [...z]) as Coordinates;
      const indices: number[] = [];
      for (const c of loop.coedges) {
        const edge = b.edges[c.edge]!, curve = b.curves2[c.pcurve];
        if (!curve || curve.kind !== "line") return;
        for (let i=0; i<2; i++) {
          const t = c.range[i]!, u = curve.origin[0]+curve.direction[0]*t, v = curve.origin[1]+curve.direction[1]*t;
          const actual = origin.map((n,k) => n+x[k]!*u+y[k]!*v) as Coordinates;
          if (!actual.every(Number.isFinite) || !near(actual, points[i ? edge.end : edge.start]!)) return;
        }
        indices.push(c.forward ? edge.start : edge.end);
      }
      if (new Set(indices).size !== indices.length) return;
      const ring = indices.map(i => points[i]!);
      for (const p of ring) if (Math.abs(dot(normal, sub(p,ring[0]!))) > tolerance) return;
      for (let i=0; i<ring.length; i++) {
        const a = ring[i]!, edge = sub(ring[(i+1)%ring.length]!, a), n = length(edge);
        if (!(n > tolerance)) return;
        for (let j=0; j<ring.length; j++) {
          if (j === i || j === (i+1)%ring.length) continue;
          if (!(dot(cross(edge, sub(ring[j]!, a)), normal) > tolerance*n)) return;
        }
      }
      const members = new Set(indices);
      for (let i=0; i<points.length; i++) if (!members.has(i) && !(dot(normal,sub(points[i]!,ring[0]!)) < -tolerance)) return;
      if (faces.some(f => Math.abs(dot(f.normal,normal)-1) < 1e-10 && Math.abs(dot(normal,sub(f.ring[0]!,ring[0]!))) <= tolerance)) return;
      faces.push(Object.freeze({ ring: Object.freeze(ring.map(frozen)), normal: frozen(normal) }));
    }
    return Object.freeze({ faces: Object.freeze(faces), min: frozen(min), max: frozen(max), tolerance });
  } catch { return; }
}
