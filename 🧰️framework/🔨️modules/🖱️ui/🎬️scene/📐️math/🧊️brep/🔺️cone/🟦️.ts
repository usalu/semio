import type { Coordinates, Edge, Frame, SolidTopology } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";

/** 🔺️ A complete capped cone in an apex frame with its z axis toward the base. */
export interface ConeBand {
  readonly frame: Frame;
  readonly height: number;
  readonly radius: number;
}

const TURN = 2 * Math.PI;
const ANGLE_ERROR = 1e-9;
const fractions = [0, 0.25, 0.5, 0.75, 1];
const dot = (a: Coordinates, b: Coordinates) => a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const minus = (a: Coordinates, b: Coordinates): Coordinates => [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
const at = ([a, b]: readonly [number, number], t: number) => a + (b-a)*t;
function place(f: Frame, x: number, y: number, z = 0): Coordinates {
  return f.origin.map((o, i) => o + f.x[i]!*x + f.y[i]!*y + f.z[i]!*z) as Coordinates;
}
function edgePoint(topology: SolidTopology, edge: Edge, t: number): Coordinates | undefined {
  const curve = topology.curves3[edge.curve]!;
  const p = at(edge.range, t);
  if (curve.kind === "circle") return place(curve.frame, curve.radius*Math.cos(p), curve.radius*Math.sin(p));
  if (curve.kind === "line") return curve.origin.map((o, i) => o + p*curve.direction[i]!) as Coordinates;
}

/** 🔍️ Certifies the authored cone side, seam, and planar base before exposing analytic dimensions. */
export function recognizeCone(topology: SolidTopology): ConeBand | undefined {
  const solid = topology.solids[0];
  if (topology.solids.length !== 1 || topology.shells.length !== 1 || topology.faces.length !== 2 || topology.edges.length !== 2 || topology.vertices.length !== 2 || !solid || solid.inners.length) return;
  const faces = topology.shells[solid.outer]!.faces.map(i => topology.faces[i]!);
  if (faces.length !== 2 || faces[0] === faces[1] || faces.some(f => f.inners.length)) return;
  const side = faces.find(f => topology.surfaces[f.surface]!.kind === "cone");
  const cap = faces.find(f => f !== side);
  if (!side || !cap || side.flipped) return;
  const surface = topology.surfaces[side.surface]!, plane = topology.surfaces[cap.surface]!;
  if (surface.kind !== "cone" || plane.kind !== "plane" || !(surface.halfAngle > 0 && surface.halfAngle < Math.PI/2)) return;
  const frame = surface.frame, capLoop = topology.loops[cap.outer]!.coedges;
  if (capLoop.length !== 1) return;
  const capUse = capLoop[0]!, ring = topology.edges[capUse.edge]!, circle = topology.curves3[ring.curve]!, pc = topology.curves2[capUse.pcurve]!;
  if (circle.kind !== "circle" || pc.kind !== "circle" || ring.start !== ring.end) return;
  const height = dot(frame.z, minus(circle.frame.origin, frame.origin)), radius = circle.radius;
  const error = Math.max(radius*1e-9, Math.abs(height)*1e-9, ...frame.origin.map(x => Math.abs(x)*32*Number.EPSILON));
  const near = (a: number, b: number) => Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) <= error;
  const agrees = (a: Coordinates | undefined, b: Coordinates) => !!a && Math.hypot(...minus(a,b)) <= error;
  const span = ring.range[1]-ring.range[0], trim = capUse.range[1]-capUse.range[0];
  const normal = dot(frame.z, plane.frame.z)*(cap.flipped ? -1 : 1);
  const winding = dot(plane.frame.z, circle.frame.z)*Math.sign(span)*(capUse.forward ? 1 : -1)*(cap.flipped ? -1 : 1);
  if (!(height > error && radius > error) || !near(radius, height*Math.tan(surface.halfAngle)) || !near(pc.radius, radius) || Math.abs(Math.abs(span)-TURN) > ANGLE_ERROR || Math.abs(Math.abs(trim)-TURN) > ANGLE_ERROR || Math.abs(normal-1) > ANGLE_ERROR || Math.abs(winding-1) > ANGLE_ERROR || !agrees(circle.frame.origin, place(frame,0,0,height))) return;
  if (!fractions.every(t => { const p = at(capUse.range,t); return agrees(edgePoint(topology,ring,t), place(plane.frame,pc.center[0]+pc.radius*Math.cos(p),pc.center[1]+pc.radius*Math.sin(p))); })) return;
  const uses = topology.loops[side.outer]!.coedges;
  if (uses.length !== 3) return;
  const rings: { min: number; max: number; forward: boolean }[] = [];
  const seams: { angle: number; edge: number; forward: boolean }[] = [];
  for (const use of uses) {
    const edge = topology.edges[use.edge]!, geometry = topology.curves3[edge.curve]!, curve = topology.curves2[use.pcurve]!;
    if (curve.kind !== "line") return;
    const uv = (t: number): [number,number] => { const p = at(use.range,t); return [curve.origin[0]+p*curve.direction[0],curve.origin[1]+p*curve.direction[1]]; };
    const [u0,v0] = uv(0), [u1,v1] = uv(1);
    if (use.edge === capUse.edge) {
      if (geometry.kind !== "circle" || Math.abs(Math.abs(u1-u0)-TURN) > ANGLE_ERROR || !near(v0,height) || !near(v1,height) || use.forward === capUse.forward) return;
      rings.push({ min: Math.min(u0,u1), max: Math.max(u0,u1), forward: use.forward });
    } else {
      if (geometry.kind !== "line" || Math.abs(u1-u0) > ANGLE_ERROR || !near(Math.min(v0,v1),0) || !near(Math.max(v0,v1),height)) return;
      seams.push({ angle: u0, edge: use.edge, forward: use.forward });
    }
    if (!fractions.every(t => { const [u,v] = uv(t); return agrees(edgePoint(topology,edge,t),place(frame,v*Math.tan(surface.halfAngle)*Math.cos(u),v*Math.tan(surface.halfAngle)*Math.sin(u),v)); })) return;
    if (!agrees(edgePoint(topology,edge,0),topology.vertices[edge.start]!.position) || !agrees(edgePoint(topology,edge,1),topology.vertices[edge.end]!.position)) return;
  }
  if (rings.length !== 1 || seams.length !== 2 || seams[0]!.edge !== seams[1]!.edge || seams[0]!.forward === seams[1]!.forward) return;
  const min = Math.min(seams[0]!.angle,seams[1]!.angle), max = Math.max(seams[0]!.angle,seams[1]!.angle);
  if (Math.abs(max-min-TURN) > ANGLE_ERROR || Math.abs(rings[0]!.min-min) > ANGLE_ERROR || Math.abs(rings[0]!.max-max) > ANGLE_ERROR) return;
  return { frame, height, radius };
}
