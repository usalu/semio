/** 🎞️ Bounds visible certified curves independently of their tessellated fallback. */
import { Box3, Matrix3, Matrix4, Vector3, type Object3D } from "three";
import type { IconBrepLinework } from "../🟦️.ts";
import { anchorLayer, ICON_SOURCE_LAYER } from "../../🗂️layers/🟦️.ts";
import { isIconMesh } from "../../../🧊️scene-objects/🟦️.ts";
import type { Slices } from "../../⏱️slices/🟦️.ts";

type Curve = IconBrepLinework["payload"]["edges"][number]["curve"];
const revolution = 2 * Math.PI;
const positiveAngle = (angle: number): number => (angle % revolution + revolution) % revolution;

function ellipseBounds(curve: Extract<Curve, { kind: "ellipse" }>, world: Matrix4, bounds: Box3): void {
  const linear = new Matrix3().setFromMatrix4(world);
  const centre = new Vector3(...curve.center).applyMatrix4(world);
  const major = new Vector3(...curve.majorAxis).applyMatrix3(linear);
  const minor = new Vector3(...curve.minorAxis).applyMatrix3(linear);
  const start = Math.min(...curve.range), end = Math.max(...curve.range);
  const span = end - start;
  const min = new Vector3(), max = new Vector3();
  for (let axis = 0; axis < 3; axis++) {
    const o = centre.getComponent(axis), a = major.getComponent(axis), b = minor.getComponent(axis);
    const first = a * Math.cos(start) + b * Math.sin(start), last = a * Math.cos(end) + b * Math.sin(end);
    const peak = Math.atan2(b, a), extent = Math.hypot(a, b);
    const low = positiveAngle(peak + Math.PI - start) <= span ? -extent : Math.min(first, last);
    const high = positiveAngle(peak - start) <= span ? extent : Math.max(first, last);
    min.setComponent(axis, o + low);
    max.setComponent(axis, o + high);
  }
  if ([...min, ...max].every(Number.isFinite)) bounds.expandByPoint(min).expandByPoint(max);
}

/** 📦️ Uses exact line and ellipse extrema, and the active positive-weight hull for spline trims. */
export async function certifiedEdgeBounds(sources: readonly IconBrepLinework[], excluded: ReadonlySet<string>, slices: Slices, includeEdges = true): Promise<Box3> {
  const bounds = new Box3(), point = new Vector3(), direction = new Vector3(), world = new Matrix4();
  const include = () => {
    point.applyMatrix4(world);
    if ([point.x, point.y, point.z].every(Number.isFinite)) bounds.expandByPoint(point);
  };
  for (const { source, payload, matrixWorld, assemblyPart } of sources) {
    let ancestor: Object3D | null = source;
    while (ancestor?.visible) ancestor = ancestor.parent;
    if (ancestor) continue;
    const ownedLayer = await anchorLayer(source, slices);
    if (ownedLayer === null || (ownedLayer !== undefined && excluded.has(ownedLayer))) continue;
    const layerOverride = assemblyPart ? ownedLayer : undefined;
    world.fromArray(matrixWorld());
    let surfaced = includeEdges;
    if (!surfaced && (payload.sphere || payload.torus)) {
      const pending = [source];
      while (pending.length && !surfaced) {
        if (slices.due()) await slices.pause();
        const object = pending.pop()!;
        if (!object.visible) continue;
        if (isIconMesh(object) && !excluded.has(layerOverride ?? object.userData[ICON_SOURCE_LAYER] ?? "")) {
          const material = object.material, geometry = object.geometry;
          const total = geometry.index?.count ?? geometry.getAttribute("position")?.count ?? 0;
          const start = geometry.drawRange.start, end = Math.min(total, start + geometry.drawRange.count);
          if (Array.isArray(material)) {
            for (const group of geometry.groups) {
              if (slices.due()) await slices.pause();
              if (material[group.materialIndex ?? 0]?.visible && Math.min(end, group.start + group.count) - Math.max(start, group.start) >= 3) { surfaced = true; break; }
            }
          } else surfaced = material.visible && end - start >= 3;
        }
        if (!surfaced) for (const child of object.children) {
          if (slices.due()) await slices.pause();
          pending.push(child);
        }
      }
    }
    const solid = surfaced && (payload.sphere ?? payload.torus);
    if (solid && !excluded.has(layerOverride ?? "") && world.elements[3] === 0 && world.elements[7] === 0 && world.elements[11] === 0 && world.elements[15] === 1) {
      const linear = new Matrix3().setFromMatrix4(world), frame = solid.frame;
      const centre = new Vector3(...frame.origin).applyMatrix4(world);
      const x = new Vector3(...frame.x).applyMatrix3(linear), y = new Vector3(...frame.y).applyMatrix3(linear), z = new Vector3(...frame.z).applyMatrix3(linear);
      const extent = new Vector3();
      for (let axis = 0; axis < 3; axis++) {
        const radial = Math.hypot(x.getComponent(axis), y.getComponent(axis));
        const spatial = Math.hypot(radial, z.getComponent(axis));
        extent.setComponent(axis, payload.sphere ? payload.sphere.radius * spatial : payload.torus!.major * radial + payload.torus!.minor * spatial);
      }
      if ([...centre, ...extent].every(Number.isFinite)) bounds.expandByPoint(centre.clone().sub(extent)).expandByPoint(centre.clone().add(extent));
    }
    if (!includeEdges) continue;
    for (const { layer, curve, periodicSeam } of payload.edges) {
      if (slices.due()) await slices.pause();
      if (periodicSeam || excluded.has(layerOverride ?? layer ?? "")) continue;
      if (curve.kind === "ellipse") ellipseBounds(curve, world, bounds);
      else if (curve.kind === "line") {
        direction.fromArray(curve.direction);
        for (const parameter of curve.range) {
          point.fromArray(curve.origin).addScaledVector(direction, parameter);
          include();
        }
      } else {
        const start = Math.min(...curve.range), end = Math.max(...curve.range);
        for (const [index, control] of curve.controlPoints.entries()) {
          if (slices.due()) await slices.pause();
          if (curve.knots[index]! >= end || curve.knots[index + curve.degree + 1]! <= start) continue;
          point.fromArray(control);
          include();
        }
      }
    }
  }
  return bounds;
}
