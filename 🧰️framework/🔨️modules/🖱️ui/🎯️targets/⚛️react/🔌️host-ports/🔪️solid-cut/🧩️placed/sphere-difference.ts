/** 🌐️ Reconstructs a validated native sphere cut in the original stock frame. */
import * as THREE from "three";
import type { ExactCutWorkerResult } from "../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";
import { ICON_CUTTER_SOURCE, ICON_SOURCE_LAYER, ICON_SOURCE_NODE, ICON_SOURCE_ROOT } from "../../🖋️drawing/🗂️layers/🟦️.ts";
import { registerGeneratedSphereSection } from "../../🖋️drawing/✂️section/🌐️sphere/cavities.ts";
import type { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import { verifySphereSource, type VerifiedSphereSource } from "../🌐️sphere-source/🟦️.ts";
import { exactCutFraction } from "./exact-progress.ts";
import { captureSpherePreview, validateSpherePreview } from "./sphere-preview-validation.ts";
import type { PlacedCutModel, RenderExactCut } from "./🟦️.ts";

function stockLocal(source: VerifiedSphereSource, inverse: THREE.Matrix4, scale: number) {
  const point = new THREE.Vector3(...source.center).applyMatrix4(inverse);
  return { center: [point.x, point.y, point.z] as const, radius: source.radius / scale };
}

function sourceRim(preview: ExactCutWorkerResult, source: VerifiedSphereSource) {
  const rim = preview.sphereRim!;
  const normal = new THREE.Vector3(...rim.normal);
  const first = new THREE.Vector3(Math.abs(normal.x) < 0.9 ? 1 : 0, Math.abs(normal.x) < 0.9 ? 0 : 1, 0).cross(normal).normalize();
  const second = normal.clone().cross(first);
  const label = preview.labels.edges.find(({ id }) => id === rim.edgeId)!.label;
  return {
    id: `native-${label}`,
    layer: source.object.userData[ICON_SOURCE_LAYER],
    curve: {
      kind: "ellipse" as const,
      center: new THREE.Vector3(...rim.center).toArray(),
      majorAxis: first.multiplyScalar(rim.radius).toArray(),
      minorAxis: second.multiplyScalar(rim.radius).toArray(),
      range: [0, 2 * Math.PI] as [number, number],
    },
  };
}

export async function nativeSphereDifference(stock: PlacedCutModel, cutter: PlacedCutModel, sourceIndex: number, slices: Slices, progress?: (completed: number) => void, render?: RenderExactCut): Promise<PlacedCutModel | undefined> {
  if (!render || !stock.sphere || !cutter.sphere || !stock.exactGlb || !cutter.exactGlb) return;
  const stockSphere = stock.sphere, cutterSphere = cutter.sphere;
  const stockBytes = stock.exactGlb, cutterBytes = cutter.exactGlb;
  const placement = stockSphere.frame.matrixWorld.clone(), cutterPlacement = cutterSphere.frame.matrixWorld.clone();
  if (!(placement.determinant() > 0) || !(cutterPlacement.determinant() > 0)) return;
  const originalPlacements = () => stock.sphere === stockSphere && cutter.sphere === cutterSphere
    && stock.exactGlb === stockBytes && cutter.exactGlb === cutterBytes
    && stockSphere.frame.matrixWorld.equals(placement) && cutterSphere.frame.matrixWorld.equals(cutterPlacement);
  const stockSource = await slices.drain(verifySphereSource(stock));
  const cutterSource = await slices.drain(verifySphereSource(cutter));
  if (!stockSource || !cutterSource || !originalPlacements()) return;
  const scale = new THREE.Vector3().setFromMatrixColumn(placement, 0).length();
  if (!(scale > 0) || !Number.isFinite(scale)) return;
  const inverse = placement.clone().invert();
  const relative = inverse.clone().multiply(cutterPlacement).elements;
  if (!relative.every(Number.isFinite)) return;
  const sources = [stockSource, cutterSource] as const;
  const local = [stockLocal(stockSource, inverse, scale), stockLocal(cutterSource, inverse, scale)] as const;
  let preview: ExactCutWorkerResult;
  let reported = 0;
  try {
    const result = await render({ stock: stockBytes, cutters: [{ bytes: cutterBytes, relativeTransform: Float64Array.from([0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14], index => relative[index]!) }], tolerance: 0.001 }, {
      signal: slices.signal,
      onProgress: progress && (event => {
        const fraction = exactCutFraction(event, 1);
        if (fraction > reported) { reported = fraction; progress(fraction); }
      }),
    });
    slices.signal?.throwIfAborted();
    if (!originalPlacements()) return;
    const captured = captureSpherePreview(result);
    if (!captured || !await validateSpherePreview(captured, ...local, slices)) return;
    preview = captured;
  } catch (error) {
    if (slices.signal?.aborted || error instanceof Error && (error.name === "AbortError" || error.message === "geometry.exact-solid-cancelled")) throw error;
    return;
  }
  const model = new THREE.Group();
  model.userData[ICON_SOURCE_ROOT] = true;
  model.matrixAutoUpdate = false;
  model.matrix.copy(placement);
  const geometries: THREE.BufferGeometry[] = [];
  const dispose = () => { for (const geometry of geometries) geometry.dispose(); };
  let minimumCosine = 1;
  try {
    for (const [ordinal, source] of sources.entries()) {
      const sphere = local[ordinal]!;
      const positions: number[] = [], normals: number[] = [], indices: number[] = [];
      const remapped = new Map<number, number>();
      for (const [face, triangleSource] of preview.triangleSources.entries()) {
        if (slices.due()) await slices.pause();
        if (triangleSource !== ordinal) continue;
        const first = indices.length;
        for (let corner = 0; corner < 3; corner++) {
          const vertex = preview.indices[face * 3 + corner]!;
          let index = remapped.get(vertex);
          if (index === undefined) {
            index = positions.length / 3;
            remapped.set(vertex, index);
            const x = preview.positions[vertex * 3]!, y = preview.positions[vertex * 3 + 1]!, z = preview.positions[vertex * 3 + 2]!;
            positions.push(x, y, z);
            const sign = ordinal === 0 ? 1 : -1;
            const normal = new THREE.Vector3(x - sphere.center[0], y - sphere.center[1], z - sphere.center[2]).normalize().multiplyScalar(sign);
            normals.push(normal.x, normal.y, normal.z);
          }
          indices.push(index);
        }
        for (let corner = 0; corner < 3; corner++) {
          const a = indices[first + corner]! * 3, b = indices[first + (corner + 1) % 3]! * 3;
          minimumCosine = Math.min(minimumCosine, normals[a]! * normals[b]! + normals[a + 1]! * normals[b + 1]! + normals[a + 2]! * normals[b + 2]!);
        }
      }
      const geometry = new THREE.BufferGeometry();
      geometries.push(geometry);
      geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
      geometry.setAttribute("normal", new THREE.Float32BufferAttribute(normals, 3));
      geometry.setIndex(new THREE.Uint32BufferAttribute(indices, 1));
      const mesh = new THREE.Mesh(geometry, source.material);
      mesh.castShadow = source.object.castShadow;
      mesh.receiveShadow = source.object.receiveShadow;
      mesh.userData[ICON_SOURCE_NODE] = source.object.userData[ICON_SOURCE_NODE];
      mesh.userData[ICON_SOURCE_LAYER] = source.object.userData[ICON_SOURCE_LAYER];
      if (ordinal !== 0) mesh.userData[ICON_CUTTER_SOURCE] = sourceIndex;
      model.add(mesh);
    }
    if (!originalPlacements()) { dispose(); return; }
    const maxAngle = Math.acos(Math.max(-1, Math.min(1, minimumCosine)));
    const sphereCavities = registerGeneratedSphereSection({ shells: [stockSource], crossings: [cutterSource], maxAngle });
    return { model, dispose, cutLinework: { version: 1, edges: [sourceRim(preview, cutterSource)] }, sphereCavities };
  } catch (error) {
    dispose();
    throw error;
  }
}
