import type { Coordinates, Edge, Face, Frame, SolidTopology } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";

/** 🪈️ A closed, complete cylindrical band with flat end caps in its authored frame. */
export interface CylinderBand {
  readonly frame: Frame;
  readonly radius: number;
  readonly lower: number;
  readonly upper: number;
}

const TURN = 2 * Math.PI;
const ANGLE_ERROR = 1e-9;
const fractions = [0, 0.25, 0.5, 0.75, 1];
const dot = (a: Coordinates, b: Coordinates) => a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const minus = (a: Coordinates, b: Coordinates): Coordinates => [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
const at = ([start, end]: readonly [number, number], t: number) => start + (end - start) * t;
function place(frame: Frame, u: number, v: number, w = 0): Coordinates {
  return [
    frame.origin[0] + frame.x[0]*u + frame.y[0]*v + frame.z[0]*w,
    frame.origin[1] + frame.x[1]*u + frame.y[1]*v + frame.z[1]*w,
    frame.origin[2] + frame.x[2]*u + frame.y[2]*v + frame.z[2]*w,
  ];
}

function edgePoint(topology: SolidTopology, edge: Edge, t: number): Coordinates | undefined {
  const curve = topology.curves3[edge.curve]!;
  const parameter = at(edge.range, t);
  if (curve.kind === "circle") return place(curve.frame, curve.radius * Math.cos(parameter), curve.radius * Math.sin(parameter));
  if (curve.kind === "line") return curve.origin.map((origin, axis) => origin + parameter * curve.direction[axis]!) as Coordinates;
  return undefined;
}

/** 🔍️ Recognizes this analytic boundary only when the side and both caps describe the same closed cylinder. */
export function recognizeCylinder(topology: SolidTopology): CylinderBand | undefined {
  const solid = topology.solids[0];
  if (topology.solids.length !== 1 || !solid || solid.inners.length || topology.edges.length !== 3 || topology.vertices.length !== 2) return;
  const faces = topology.shells[solid.outer]!.faces.map((face) => topology.faces[face]!);
  if (faces.length !== 3 || faces.some((face) => face.inners.length)) return;
  const side = faces.find((face) => topology.surfaces[face.surface]!.kind === "cylinder");
  if (!side || side.flipped) return;
  const surface = topology.surfaces[side.surface]!;
  if (surface.kind !== "cylinder") return;
  const { frame, radius } = surface;
  const lengthError = Math.max(radius * 1e-9, ...frame.origin.map((x) => Math.abs(x) * 32 * Number.EPSILON));
  if (!(radius > lengthError)) return;
  const near = (a: number, b: number) => Math.abs(a-b) <= lengthError;
  const agrees = (a: Coordinates | undefined, b: Coordinates) => !!a && Math.hypot(...minus(a, b)) <= lengthError;
  if (!topology.edges.every((edge) => agrees(edgePoint(topology, edge, 0), topology.vertices[edge.start]!.position) && agrees(edgePoint(topology, edge, 1), topology.vertices[edge.end]!.position))) return;
  const level = (point: Coordinates) => dot(frame.z, minus(point, frame.origin));
  function cap(face: Face): { edge: number; height: number; axisSign: number } | undefined {
    const plane = topology.surfaces[face.surface]!;
    const { coedges } = topology.loops[face.outer]!;
    if (plane.kind !== "plane" || coedges.length !== 1) return;
    const coedge = coedges[0]!;
    const edge = topology.edges[coedge.edge]!, curve = topology.curves3[edge.curve]!, pcurve = topology.curves2[coedge.pcurve]!;
    if (curve.kind !== "circle" || pcurve.kind !== "circle" || edge.start !== edge.end || !near(curve.radius, radius) || !near(pcurve.radius, radius)) return;
    const span = edge.range[1] - edge.range[0], trim = coedge.range[1] - coedge.range[0];
    if (Math.abs(Math.abs(span) - TURN) > ANGLE_ERROR || Math.abs(Math.abs(trim) - TURN) > ANGLE_ERROR) return;
    const height = level(curve.frame.origin);
    const normal = dot(frame.z, plane.frame.z) * (face.flipped ? -1 : 1);
    const winding = dot(plane.frame.z, curve.frame.z) * Math.sign(span) * (coedge.forward ? 1 : -1) * (face.flipped ? -1 : 1);
    if (Math.abs(Math.abs(normal) - 1) > ANGLE_ERROR || Math.abs(winding - 1) > ANGLE_ERROR || !agrees(curve.frame.origin, place(frame, 0, 0, height))) return;
    if (!fractions.every((t) => {
      const p = at(coedge.range, t);
      return agrees(edgePoint(topology, edge, t), place(plane.frame, pcurve.center[0] + pcurve.radius * Math.cos(p), pcurve.center[1] + pcurve.radius * Math.sin(p)));
    })) return;
    return { edge: coedge.edge, height, axisSign: Math.sign(normal) };
  }
  const caps = faces.filter((face) => face !== side).flatMap((face) => { const result = cap(face); return result ? [result] : []; }).sort((a, b) => a.height - b.height);
  if (caps.length !== 2 || caps[0]!.axisSign !== -1 || caps[1]!.axisSign !== 1) return;
  const [low, high] = caps as [typeof caps[number], typeof caps[number]];
  const lower = low.height, upper = high.height;
  if (!(upper - lower > lengthError)) return;
  const { coedges } = topology.loops[side.outer]!;
  if (coedges.length !== 4) return;
  const seams: { angle: number; edge: number }[] = [];
  const rings: { min: number; max: number; edge: number }[] = [];
  for (const coedge of coedges) {
    const edge = topology.edges[coedge.edge]!, geometry = topology.curves3[edge.curve]!, trim = topology.curves2[coedge.pcurve]!;
    if (trim.kind !== "line") return;
    const uv = (t: number): [number, number] => {
      const p = at(coedge.range, t);
      return [trim.origin[0] + p * trim.direction[0], trim.origin[1] + p * trim.direction[1]];
    };
    const [u0, v0] = uv(0), [u1, v1] = uv(1);
    const ring = caps.find(({ edge: index }) => index === coedge.edge);
    if (ring) {
      if (geometry.kind !== "circle" || Math.abs(Math.abs(u1 - u0) - TURN) > ANGLE_ERROR || !near(v0, ring.height) || !near(v1, ring.height)) return;
      rings.push({ min: Math.min(u0, u1), max: Math.max(u0, u1), edge: ring.edge });
    } else {
      if (geometry.kind !== "line" || Math.abs(u1 - u0) > ANGLE_ERROR || !near(Math.min(v0, v1), lower) || !near(Math.max(v0, v1), upper)) return;
      seams.push({ angle: u0, edge: coedge.edge });
    }
    if (!fractions.every((t) => {
      const [u, v] = uv(t);
      return agrees(edgePoint(topology, edge, t), place(frame, radius * Math.cos(u), radius * Math.sin(u), v));
    })) return;
  }
  if (rings.length !== 2 || rings[0]!.edge === rings[1]!.edge || seams.length !== 2 || seams[0]!.edge !== seams[1]!.edge) return;
  const min = Math.min(seams[0]!.angle, seams[1]!.angle), max = Math.max(seams[0]!.angle, seams[1]!.angle);
  if (Math.abs(max - min - TURN) > ANGLE_ERROR || !rings.every((ring) => Math.abs(ring.min - min) <= ANGLE_ERROR && Math.abs(ring.max - max) <= ANGLE_ERROR)) return;
  return { frame, radius, lower, upper };
}
