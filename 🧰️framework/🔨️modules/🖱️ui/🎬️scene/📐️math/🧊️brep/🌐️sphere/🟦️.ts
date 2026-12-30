import { readTopology, type Coordinates, type SolidTopology } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.cjs";

/** 🌐️ A certified complete sphere in its authored coordinates. */
export interface CertifiedSphere {
  readonly center: readonly [number, number, number];
  readonly radius: number;
}

/** 🔍️ Certifies only a complete canonical sphere with validated poles and seam. */
export function recognizeSphere(input: SolidTopology): CertifiedSphere | undefined {
  let topology: SolidTopology;
  try {
    if (input.solids.length !== 1 || input.shells.length !== 1 || input.faces.length !== 1 || input.loops.length !== 1 || input.vertices.length !== 2 || input.edges.length !== 3 || input.curves3.length !== 3 || input.curves2.length !== 4 || input.surfaces.length !== 1) return;
    topology = readTopology(input);
  } catch { return; }
  const solid = topology.solids[0]!, shell = topology.shells[solid.outer]!, face = topology.faces[shell.faces[0]!]!;
  if (solid.inners.length || shell.faces.length !== 1 || face.inners.length || face.flipped) return;
  const surface = topology.surfaces[face.surface]!;
  if (surface.kind !== "sphere") return;
  const { frame, radius } = surface;
  const error = Math.max(radius * 1e-9, ...frame.origin.map(value => Math.abs(value) * 32 * Number.EPSILON));
  if (!Number.isFinite(error) || error > radius * 1e-6) return;
  const near = (a: Coordinates, b: Coordinates) => Math.hypot(a[0]-b[0], a[1]-b[1], a[2]-b[2]) <= error;
  const pole = (sign: number): Coordinates => [frame.origin[0]+sign*radius*frame.z[0], frame.origin[1]+sign*radius*frame.z[1], frame.origin[2]+sign*radius*frame.z[2]];
  const collapsed = topology.edges.filter(edge => "kind" in edge && edge.kind === "collapsed");
  if (collapsed.length !== 2 || !collapsed.some(edge => near(topology.vertices[edge.start]!.position, pole(-1))) || !collapsed.some(edge => near(topology.vertices[edge.start]!.position, pole(1)))) return;
  const seam = topology.edges.find(edge => !("kind" in edge && edge.kind === "collapsed"));
  if (!seam) return;
  const curve = topology.curves3[seam.curve]!;
  if (curve.kind !== "circle" || Math.abs(curve.radius-radius) > error || !near(curve.frame.origin,frame.origin)) return;
  return { center: [...frame.origin], radius };
}
