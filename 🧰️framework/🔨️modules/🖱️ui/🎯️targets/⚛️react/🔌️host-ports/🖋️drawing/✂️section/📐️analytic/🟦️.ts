import * as THREE from "three";
import { isIconInstancedMesh, isIconMesh } from "../../../🧊️scene-objects/🟦️.ts";
import type { SectionBody, SectionPoint, SectionSegment, SectionTriangle } from "../../../✂️section-cut/🟦️.ts";
import type { DrawingModel } from "../../🧊️model/🟦️.ts";
import { generatedSphereCap } from "../🌐️sphere/cavities.ts";
import { boreSection, isCertifiedBoxBore } from "../🪈️cylinder/bore-section.ts";
import type { View } from "../../🔭️view/🟦️.ts";
import { sectionCylinder } from "../🪈️cylinder/🟦️.ts";
import { sphericalCap } from "../🌐️sphere/🟦️.ts";
import { sectionTorus } from "../🍩️torus/🟦️.ts";
import { sectionCone } from "../🔺️cone/🟦️.ts";

/** 🔍️ Checks the mesh contour against a certified boundary before replacing it. */
async function corroborates(view: View, body: SectionBody, exact: readonly SectionPoint[]): Promise<boolean> {
  if (body.open.length || body.loops.length !== 1 || body.loops[0]!.length < 3 || body.loops[0]!.length > 4096 || exact.length < 3) return false;
  const coarse = body.loops[0]!;
  let extent = 0;
  for (let i = 0; i < coarse.length; i++) {
    if (view.slices.due()) await view.slices.pause();
    extent = Math.max(extent, new THREE.Vector3(...coarse[i]!).distanceTo(new THREE.Vector3(...coarse[(i + 1) % coarse.length]!)));
  }
  const tolerance = extent + view.model.section!.tolerance * 4;
  if (!(tolerance > 0) || !Number.isFinite(tolerance)) return false;
  const vertices = exact.map(point => new THREE.Vector3(...point)), segment = new THREE.Line3(), nearest = new THREE.Vector3();
  for (const point of coarse) {
    const value = new THREE.Vector3(...point);
    let matches = false;
    for (let i = 0; i < vertices.length; i++) {
      if (view.slices.due()) await view.slices.pause();
      segment.set(vertices[i]!, vertices[(i + 1) % vertices.length]!);
      if (segment.closestPointToPoint(value, true, nearest).distanceTo(value) <= tolerance) { matches = true; break; }
    }
    if (!matches) return false;
  }
  return true;
}

/** 🧩️ Refines section bodies that belong to one certified authored solid. */
export async function analyticSectionBodies(view: View, whole: DrawingModel = view.model): Promise<ReadonlyMap<number, SectionBody>> {
  const result = new Map<number, SectionBody>();
  if (!view.section || !view.model.section) return result;
  const breps = view.breps ?? [];
  const sourceCounts = new Map<THREE.Object3D, number>();
  for (const { source } of breps) sourceCounts.set(source, (sourceCounts.get(source) ?? 0) + 1);
  view.camera.updateMatrixWorld();
  const projection = new THREE.Matrix4().multiplyMatrices(view.camera.projectionMatrix, view.camera.matrixWorldInverse);
  for (const brep of breps) {
    await view.slices.tick();
    const { cylinder, sphere, torus, cone } = brep.payload;
    if ((!cylinder && !sphere && !torus && !cone && !brep.sphereCavities && !brep.boxBore) || sourceCounts.get(brep.source) !== 1) continue;
    const belongs = (object: THREE.Object3D) => {
      for (let node: THREE.Object3D | null = object; node; node = node.parent) if (node === brep.source) return true;
      return false;
    };
    const slots = new Set<number>();
    for (const [index, primitive] of view.primitives.entries()) {
      if (!belongs(primitive.object) || !isIconMesh(primitive.object)) continue;
      if (isIconInstancedMesh(primitive.object) || ("isSkinnedMesh" in primitive.object && primitive.object.isSkinnedMesh === true) || primitive.object.morphTargetInfluences?.some((value) => value !== 0)) { slots.clear(); break; }
      slots.add(index);
    }
    if (!slots.size) continue;
    const owners: number[] = [];
    let mixed = false;
    for (const [index, body] of whole.bodies.entries()) {
      let owned = false, foreign = false;
      for (const face of body.faces) {
        if (view.slices.due()) await view.slices.pause();
        if (slots.has(whole.slots[face]!)) owned = true;
        else foreign = true;
      }
      if (owned) { owners.push(index); mixed ||= foreign; }
    }
    if (owners.length !== 1 || mixed) continue;
    const section = view.model.section.bodies.find((entry) => entry.body === owners[0]);
    if (!section || section.open.length) continue;
    const matrix = new THREE.Matrix4().fromArray(brep.matrixWorld());
    if (brep.boxBore && isCertifiedBoxBore(brep.boxBore)) {
      const refined = await boreSection(view, projection, section, brep.boxBore, matrix);
      if (refined) result.set(section.body, refined);
      continue;
    }
    if (brep.sphereCavities) {
      const refined = await generatedSphereCap(view, projection, section, brep.sphereCavities);
      if (refined) result.set(section.body, refined);
      continue;
    }
    if (sphere || torus || cone) {
      let refined: SectionBody | undefined;
      if (sphere) refined = await sphericalCap(view, projection, brep, section);
      else if (torus) refined = await sectionTorus(view, projection, section, torus, matrix);
      else if (cone) refined = await sectionCone(view, projection, section, cone, matrix);
      if (refined && (torus || await corroborates(view, section, refined.loops[0] ?? []))) result.set(section.body, refined);
      continue;
    }
    const loop = cylinder && sectionCylinder(cylinder, matrix, view.section, view.camera, view.width, view.height);
    if (!loop || !await corroborates(view, section, loop)) continue;
    const center = loop.reduce((sum, p) => sum.add(new THREE.Vector3(...p)), new THREE.Vector3()).multiplyScalar(1 / loop.length).toArray() as SectionPoint;
    const lines: SectionSegment[] = loop.map((p, index) => [p, loop[(index + 1) % loop.length]!]);
    const triangles: SectionTriangle[] = lines.map(([a, b]) => [center, a, b]);
    result.set(section.body, { body: section.body, face: section.face, lines, open: [], loops: [loop], triangles });
  }
  return result;
}
