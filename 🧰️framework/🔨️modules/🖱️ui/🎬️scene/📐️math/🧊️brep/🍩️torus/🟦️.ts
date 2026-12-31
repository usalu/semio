import type { Coordinates, Frame, SolidTopology } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";

/** 🍩️ A complete outward-facing ring torus in its authored frame. */
export interface TorusBand {
  readonly frame: Frame;
  readonly major: number;
  readonly minor: number;
}

const TURN = 2 * Math.PI;
const ANGLE_ERROR = 1e-9;
const fractions = [0, 0.25, 0.5, 0.75, 1];

/** 🔍️ Certifies the canonical complete torus boundary and its two periodic seam pairs. */
export function recognizeTorus(topology: SolidTopology): TorusBand | undefined {
  const solid = topology.solids[0];
  if (topology.solids.length !== 1 || !solid || solid.inners.length || topology.shells.length !== 1 || topology.faces.length !== 1 || topology.loops.length !== 1 || topology.vertices.length !== 1 || topology.edges.length !== 2 || topology.curves3.length !== 2 || topology.curves2.length !== 4 || topology.surfaces.length !== 1) return;
  const shell = topology.shells[solid.outer];
  if (!shell || shell.faces.length !== 1) return;
  const face = topology.faces[shell.faces[0]!];
  if (!face || face.flipped || face.inners.length) return;
  const surface = topology.surfaces[face.surface];
  if (!surface || surface.kind !== "torus") return;
  const { frame, majorRadius: major, minorRadius: minor } = surface;
  const error = Math.max(major * 1e-9, ...frame.origin.map((x) => Math.abs(x) * 32 * Number.EPSILON));
  if (!(Number.isFinite(error) && minor > error && major - minor > error)) return;
  const near = (a: number, b: number, tolerance = ANGLE_ERROR) => Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) <= tolerance;
  const agrees = (a: Coordinates, b: Coordinates) => Math.hypot(...a.map((v, i) => v - b[i]!)) <= error;
  const point = (u: number, v: number): Coordinates => {
    const radial = major + minor * Math.cos(v);
    return frame.origin.map((x, i) => x + radial * (frame.x[i]! * Math.cos(u) + frame.y[i]! * Math.sin(u)) + minor * Math.sin(v) * frame.z[i]!) as Coordinates;
  };
  const vertex = topology.vertices[0]!.position;
  if (!agrees(vertex, point(0, 0))) return;
  const coedges = topology.loops[face.outer]?.coedges;
  if (!coedges || coedges.length !== 4) return;
  const start = coedges.findIndex((c) => {
    const p = topology.curves2[c.pcurve];
    return c.forward && p?.kind === "line" && near(p.origin[0], 0) && near(p.origin[1], 0) && near(p.direction[0], 1) && near(p.direction[1], 0);
  });
  if (start < 0) return;
  const ordered = Array.from({ length: 4 }, (_, i) => coedges[(start + i) % 4]!);
  if (!ordered[0]!.forward || !ordered[1]!.forward || ordered[2]!.forward || ordered[3]!.forward || ordered[0]!.edge !== ordered[2]!.edge || ordered[1]!.edge !== ordered[3]!.edge || ordered[0]!.edge === ordered[1]!.edge) return;
  const expected = [[0, 0, 1, 0], [TURN, 0, 0, 1], [0, TURN, 1, 0], [0, 0, 0, 1]];
  for (const [i, coedge] of ordered.entries()) {
    const edge = topology.edges[coedge.edge];
    const trim = topology.curves2[coedge.pcurve];
    if (!edge || edge.start !== 0 || edge.end !== 0 || trim?.kind !== "line" || !near(coedge.range[0], 0) || !near(coedge.range[1], TURN) || !near(edge.range[0], 0) || !near(edge.range[1], TURN)) return;
    if (![...trim.origin, ...trim.direction].every((n, k) => near(n, expected[i]![k]!))) return;
    const curve = topology.curves3[edge.curve];
    if (!curve || curve.kind !== "circle") return;
    for (const t of fractions) {
      const p = t * TURN, u = trim.origin[0] + p * trim.direction[0], v = trim.origin[1] + p * trim.direction[1];
      const onEdge = curve.frame.origin.map((x, axis) => x + curve.radius * (curve.frame.x[axis]! * Math.cos(p) + curve.frame.y[axis]! * Math.sin(p))) as Coordinates;
      if (!agrees(onEdge, point(u, v))) return;
    }
  }
  return { frame, major, minor };
}
