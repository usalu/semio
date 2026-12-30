/** 🔷️ Exact planar sections of certified convex B-reps. */
import { Matrix3, Matrix4, Vector3 } from "three";
import type { SectionBody, SectionPoint } from "../../../✂️section-cut/🟦️.ts";
import type { IconBrepLinework } from "../../🔭️view/🟦️.ts";
import { makeCap, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";

/** ✂️ Replaces a corroborating mesh loop with the exact convex section polygon. */
export async function polyhedralCap(view: SectionView, source: IconBrepLinework, body: CutModelBody): Promise<SectionBody | undefined> {
  const polyhedron = source.payload.polyhedron, section = view.model.section, plane = view.section;
  const mesh = body.loops[0];
  if (!polyhedron || !section || !plane || body.open.length || body.loops.length !== 1 || !mesh || mesh.length < 3 || mesh.length > 4096) return;
  const values = source.matrixWorld();
  if (values.length !== 16 || !values.every(Number.isFinite) || values[3] !== 0 || values[7] !== 0 || values[11] !== 0 || values[15] !== 1) return;
  const world = new Matrix4().fromArray(values), linear = new Matrix3().setFromMatrix4(world);
  const columns = [new Vector3(values[0],values[1],values[2]), new Vector3(values[4],values[5],values[6]), new Vector3(values[8],values[9],values[10])];
  const lengths = columns.map(c => c.length()), determinant = linear.determinant(), product = lengths[0]! * lengths[1]! * lengths[2]!;
  if (!(product > 0) || !Number.isFinite(product) || !(Math.abs(determinant) > product * 1e-12)) return;
  const tolerance = Math.max(section.tolerance, polyhedron.tolerance * Math.hypot(...lengths));
  if (!(tolerance > 0) || !Number.isFinite(tolerance)) return;
  const frame = section.frame, normal = new Vector3(...frame.normal), origin = new Vector3(...plane.origin);
  const points: Vector3[] = [];
  let above = false, below = false;
  for (const face of polyhedron.faces) {
    const ring = face.ring.map(point => new Vector3(...point).applyMatrix4(world));
    const distances = ring.map(point => normal.dot(point.clone().sub(origin)));
    if (ring.some(point => !Number.isFinite(point.lengthSq())) || distances.some(d => !Number.isFinite(d) || Math.abs(d) <= tolerance)) return;
    for (let i=0; i<ring.length; i++) {
      if (view.slices.due()) await view.slices.pause();
      const a = ring[i]!, b = ring[(i+1)%ring.length]!, da = distances[i]!, db = distances[(i+1)%ring.length]!;
      above ||= da > 0; below ||= da < 0;
      if ((da > 0) === (db > 0)) continue;
      const point = a.clone().lerp(b, da / (da - db));
      if (!Number.isFinite(point.lengthSq())) return;
      if (!points.some(p => p.distanceTo(point) <= tolerance)) points.push(point);
      if (points.length > 256) return;
    }
  }
  if (!above || !below || points.length < 3) return;
  const centre = points.reduce((a,p) => a.add(p), new Vector3()).multiplyScalar(1 / points.length);
  const u = new Vector3(...frame.u), v = new Vector3(...frame.v);
  points.sort((a,b) => Math.atan2(a.clone().sub(centre).dot(v), a.clone().sub(centre).dot(u)) - Math.atan2(b.clone().sub(centre).dot(v), b.clone().sub(centre).dot(u)));
  for (let i=0; i<points.length; i++) {
    const a=points[i]!, b=points[(i+1)%points.length]!, c=points[(i+2)%points.length]!;
    const edge=b.clone().sub(a), next=c.clone().sub(b);
    if (!(edge.length() > tolerance) || !(edge.cross(next).dot(normal) > tolerance * Math.max(b.distanceTo(a),c.distanceTo(b)))) return;
  }
  const meshPoints = mesh.map(p => new Vector3(...p));
  if (meshPoints.some(p => !Number.isFinite(p.lengthSq()) || Math.abs(normal.dot(p.clone().sub(origin))) > tolerance * 8)) return;
  const closeToBoundary = (point: Vector3, ring: readonly Vector3[]) => ring.some((a,i) => {
    const edge=ring[(i+1)%ring.length]!.clone().sub(a), span=edge.lengthSq();
    if (!(span > 0)) return false;
    const t=Math.max(0,Math.min(1,point.clone().sub(a).dot(edge)/span));
    return point.distanceTo(a.clone().addScaledVector(edge,t)) <= tolerance * 8;
  });
  let turning = 0, direction = 0;
  for (let i=0; i<meshPoints.length; i++) {
    if (view.slices.due()) await view.slices.pause();
    const a=meshPoints[i]!.clone().sub(centre), b=meshPoints[(i+1)%meshPoints.length]!.clone().sub(centre);
    if (!closeToBoundary(meshPoints[i]!, points)) return;
    const angle=Math.atan2(a.clone().cross(b).dot(normal), a.dot(b));
    if (Math.abs(angle) > 1e-10) {
      if (direction && direction !== Math.sign(angle)) return;
      direction=Math.sign(angle); turning+=angle;
    }
  }
  if (Math.abs(Math.abs(turning)-2*Math.PI) > 1e-6) return;
  for (const point of points) {
    if (view.slices.due()) await view.slices.pause();
    if (!closeToBoundary(point, meshPoints)) return;
  }
  return makeCap(body, points.map(p => p.toArray() as SectionPoint), centre.toArray() as SectionPoint, view.slices);
}
