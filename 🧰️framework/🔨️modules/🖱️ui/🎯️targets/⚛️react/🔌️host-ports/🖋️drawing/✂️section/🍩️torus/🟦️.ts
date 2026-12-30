/** 🍩️ Exact annular sections of a certified torus, with a conservative mesh fallback for other cuts. */
import { Matrix4, Vector3 } from "three";
import type { TorusBand } from "../../../../../../🎬️scene/📐️math/🧊️brep/🍩️torus/🟦️.ts";
import type { SectionBody } from "../../../✂️section-cut/🟦️.ts";
import { annularCap, matchingLoop, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";

/** 🪡️ Replaces a corroborated, plane-parallel torus section with an exact sampled annulus. */
export async function sectionTorus(view: SectionView, projection: Matrix4, body: CutModelBody, torus: TorusBand, matrix: Matrix4): Promise<SectionBody | undefined> {
  const plane = view.section;
  const { frame, major, minor } = torus;
  if (!plane || !view.model.section || body.open.length || body.loops.length !== 2 || body.loops.some(loop => loop.length < 3 || loop.length > 4096) || ![major, minor, view.width, view.height, ...plane.origin, ...plane.normal, ...frame.origin, ...frame.x, ...frame.y, ...frame.z, ...matrix.elements, ...projection.elements].every(Number.isFinite) || !(major > minor && minor > 0 && view.width > 0 && view.height > 0) || matrix.elements[3] !== 0 || matrix.elements[7] !== 0 || matrix.elements[11] !== 0 || matrix.elements[15] !== 1) return;
  const origin = new Vector3(...frame.origin).applyMatrix4(matrix);
  const axis = (values: readonly number[]) => new Vector3(frame.origin[0] + values[0]!, frame.origin[1] + values[1]!, frame.origin[2] + values[2]!).applyMatrix4(matrix).sub(origin);
  const x = axis(frame.x), y = axis(frame.y), z = axis(frame.z), volume = x.length() * y.length() * z.length();
  if (!(volume > 0) || Math.abs(x.dot(y.clone().cross(z))) <= volume * 1e-12) return;
  const normal = new Vector3(...plane.normal), magnitude = normal.length();
  if (!(magnitude > 0) || Math.hypot(normal.dot(x), normal.dot(y)) > 64 * Number.EPSILON * magnitude * Math.max(x.length(), y.length())) return;
  const axial = normal.dot(z);
  if (Math.abs(axial) <= magnitude * z.length() * 1e-12) return;
  const height = normal.dot(new Vector3(...plane.origin).sub(origin)) / axial;
  if (!(Math.abs(height) < minor)) return;
  const width = Math.sqrt((minor - height) * (minor + height)), outer = major + width, inner = major - width;
  const centre = origin.clone().addScaledVector(z, height), u = x.clone().multiplyScalar(outer), v = y.clone().multiplyScalar(outer), boundary = (1 + inner / outer) / 2;
  const matches = (loop: typeof body.loops[number], inside: boolean) => matchingLoop(loop, centre, u, v, [0, 0], (a, b) => {
    const radial = Math.hypot(a, b);
    return inside ? radial >= 0.49 * inner / outer && radial < boundary : radial >= boundary && radial <= 1.00001;
  });
  if (!((matches(body.loops[0]!, true) && matches(body.loops[1]!, false)) || (matches(body.loops[1]!, true) && matches(body.loops[0]!, false)))) return;
  return annularCap(view, projection, body, centre, u, v, inner / outer);
}
