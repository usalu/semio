/** 🕳️ Places a certified cylindrical through bore into an authored box solid. */
import * as THREE from "three";
import type { Payload } from "../../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";
import { analyticCutMesh } from "../../🧊️scene-objects/🟦️.ts";
import { registerBoxBore } from "../../🖋️drawing/✂️section/🪈️cylinder/bore-section.ts";
import { ICON_CUTTER_SOURCE, ICON_SOURCE_LAYER, ICON_SOURCE_NODE, ICON_SOURCE_ROOT } from "../../🖋️drawing/🗂️layers/🟦️.ts";
import type { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import { coversBox } from "../📦️box-mesh/🟦️.ts";
import { generateBoxBlindBore, generateBoxBore } from "../🕳️box-bore/🟦️.ts";
import { verifyCylinderGeometry } from "../🪈️cylinder-source/🟦️.ts";
import type { CutPoint } from "../🟦️.ts";
import type { PlacedCutModel, RenderExactCut } from "./🟦️.ts";
import { exactCutFraction } from "./exact-progress.ts";

const MAX_BOX_TRIANGLES = 100_000;

export function* verifyBoxMesh(geometry: THREE.BufferGeometry, size: CutPoint): Generator<void, boolean> {
  const position = geometry.getAttribute("position"), index = geometry.getIndex();
  if (!position || position.itemSize !== 3 || position.normalized || !(position.array instanceof Float32Array)) return false;
  const count = index?.count ?? position.count;
  if (count < 12 || count % 3 || count > 3 * MAX_BOX_TRIANGLES || geometry.drawRange.start !== 0 || geometry.drawRange.count < count) return false;
  const point = (at: number): CutPoint => {
    const id = index?.getX(at) ?? at;
    return [position.getX(id), position.getY(id), position.getZ(id)];
  };
  const faces: [CutPoint, CutPoint, CutPoint][] = [];
  for (let first = 0; first < count; first += 3) {
    if (first % 192 === 0) yield;
    faces.push([point(first), point(first + 1), point(first + 2)]);
  }
  return yield* coversBox(size, faces);
}

function invertibleAffine(matrix: THREE.Matrix4): boolean {
  const m = matrix.elements;
  if (!m.every(Number.isFinite) || m[3] !== 0 || m[7] !== 0 || m[11] !== 0 || m[15] !== 1) return false;
  const scale = Math.hypot(m[0]!, m[1]!, m[2]!) * Math.hypot(m[4]!, m[5]!, m[6]!) * Math.hypot(m[8]!, m[9]!, m[10]!);
  return Math.abs(matrix.determinant()) > scale * 1e-10;
}

/** 🧰️ Retrieves the proved native stock and tool faces in stock-local coordinates. */
async function renderNativeBore(stock: PlacedCutModel, cutter: PlacedCutModel, relative: THREE.Matrix4, radius: number, slices: Slices, progress?: (value: number) => void, render?: RenderExactCut) {
  if (!render || !stock.exactGlb || !cutter.exactGlb) return { kind: "unavailable" as const };
  const m = relative.elements;
  const relativeTransform = new Float64Array([m[0]!, m[4]!, m[8]!, m[12]!, m[1]!, m[5]!, m[9]!, m[13]!, m[2]!, m[6]!, m[10]!, m[14]!]);
  try {
    const preview = await render({ stock: stock.exactGlb, cutters: [{ bytes: cutter.exactGlb, relativeTransform }], tolerance: radius * (1 - Math.cos(Math.PI / 96)) }, {
      signal: slices.signal,
      onProgress: progress && (event => progress(exactCutFraction(event))),
    });
    slices.signal?.throwIfAborted();
    const { positions, normals, indices, triangleSources } = preview;
    if (preview.certificate?.family !== "bore" || preview.certificate.cutterCount !== 1 || !positions.length || positions.length !== normals.length || positions.length % 3 || indices.length !== triangleSources.length * 3
      || positions.some(value => !Number.isFinite(value)) || normals.some(value => !Number.isFinite(value)) || indices.some(value => value >= positions.length / 3)) return { kind: "failed" as const };
    const subjectIndices: number[] = [], cutterIndices: number[] = [];
    for (const [at, role] of triangleSources.entries()) {
      if (role !== 0 && role !== 1) return { kind: "failed" as const };
      const target = role === 0 ? subjectIndices : cutterIndices;
      const start = at * 3;
      target.push(indices[start]!, indices[start + 1]!, indices[start + 2]!);
    }
    if (subjectIndices.length && cutterIndices.length) return { kind: "native" as const, positions, normals, subjectIndices, cutterIndices };
    return { kind: "failed" as const };
  } catch (error) {
    if (slices.signal?.aborted || error instanceof Error && (error.name === "AbortError" || error.message === "geometry.exact-solid-cancelled")) throw error;
    return { kind: "failed" as const };
  }
}

/** 🪈️ Resolves the relative analytic placement and emits the watertight bore and its exact circles. */
export async function boxBoreDifference(stock: PlacedCutModel, cutter: PlacedCutModel, sourceIndex: number, slices: Slices, progress?: (completed: number) => void, renderExactCut?: RenderExactCut): Promise<PlacedCutModel | undefined> {
  const box = stock.exactBox, pipe = cutter.cylinder;
  if (!box || !pipe || !invertibleAffine(box.frame.matrixWorld) || !invertibleAffine(pipe.frame.matrixWorld)) return;
  const { band } = pipe;
  const placement = box.frame.matrixWorld;
  const relative = placement.clone().invert().multiply(pipe.frame.matrixWorld);
  const linear = new THREE.Matrix3().setFromMatrix4(relative);
  const center = new THREE.Vector3(...band.frame.origin).applyMatrix4(relative).toArray();
  const x = new THREE.Vector3(...band.frame.x).applyMatrix3(linear);
  const y = new THREE.Vector3(...band.frame.y).applyMatrix3(linear);
  const z = new THREE.Vector3(...band.frame.z).applyMatrix3(linear).toArray();
  const axis = ([0, 1, 2] as const).reduce((largest, index) => Math.abs(z[index]) > Math.abs(z[largest]) ? index : largest);
  const tolerance = 256 * Number.EPSILON;
  const radialScale = x.length(), depthScale = z[axis];
  if (!center.every(Number.isFinite) || !(radialScale > 0) || !Number.isFinite(radialScale) || !Number.isFinite(depthScale) || depthScale === 0
    || z.some((value, index) => index !== axis && Math.abs(value) > Math.abs(depthScale) * tolerance)
    || Math.abs(x.getComponent(axis)) > radialScale * tolerance || Math.abs(y.getComponent(axis)) > radialScale * tolerance
    || Math.abs(x.dot(y)) > radialScale ** 2 * tolerance || Math.abs(radialScale - y.length()) > radialScale * tolerance) return;
  const ends = [center[axis] + band.lower * depthScale, center[axis] + band.upper * depthScale] as const;
  const cutterBounds = { center, axis, radius: band.radius * radialScale, min: Math.min(...ends), max: Math.max(...ends) };
  const stockMesh = await slices.drain(analyticCutMesh(stock.model, box.frame));
  const cutterMesh = await slices.drain(analyticCutMesh(cutter.model, pipe.frame));
  if (!stockMesh || !cutterMesh || !await slices.drain(verifyBoxMesh(stockMesh.object.geometry, box.size))
    || !await slices.drain(verifyCylinderGeometry(cutterMesh.object.geometry, band))) return;

  const stockBounds = { lower: [0, 0, 0] as CutPoint, upper: box.size };
  const through = cutterBounds.min < stockBounds.lower[axis] && cutterBounds.max > stockBounds.upper[axis];
  const termination = through ? undefined : cutterBounds.min > stockBounds.lower[axis]
    ? { level: cutterBounds.min, open: "upper" as const }
    : { level: cutterBounds.max, open: "lower" as const };
  let origin: CutPoint = [0, 0, 0];
  let positions: readonly number[] | Float32Array;
  let normalsFromNative: Float32Array | undefined;
  let subjectIndices: readonly number[], cutterIndices: readonly number[];
  let reported = 0;
  const report = progress && ((value: number) => {
    if (value > reported) { reported = value; progress(value); }
  });
  const options = { maxAngle: Math.PI / 64, maxTriangles: 40_000 };
  const scan = through ? generateBoxBore(stockBounds, cutterBounds, options) : generateBoxBlindBore(stockBounds, cutterBounds, options);
  const step = () => {
    try { return scan.next(); }
    catch (error) { if (error instanceof RangeError) return; throw error; }
  };
  let next = step();
  if (!next) return;
  const native = await renderNativeBore(stock, cutter, relative, cutterBounds.radius, slices, report, renderExactCut);
  if (native.kind === "native") {
    ({ positions, normals: normalsFromNative, subjectIndices, cutterIndices } = native);
  } else {
    while (next && !next.done) {
      if (report && slices.spent()) report(0.9 * next.value.completed / next.value.total);
      await slices.tick();
      next = step();
    }
    if (!next) return;
    ({ origin, positions, subjectIndices, cutterIndices } = next.value);
  }
  const bore = { lower: stockBounds.lower, upper: stockBounds.upper, center, radius: cutterBounds.radius };
  const model = new THREE.Group();
  model.matrixAutoUpdate = false;
  model.matrix.copy(placement).multiply(new THREE.Matrix4().makeTranslation(...origin));
  model.userData[ICON_SOURCE_ROOT] = true;
  const geometries: THREE.BufferGeometry[] = [];
  const dispose = () => { for (const geometry of geometries) geometry.dispose(); };
  const emit = async (source: NonNullable<typeof stockMesh>, indices: readonly number[], cutterSource?: number) => {
    const vertices = new Float32Array(indices.length * 3);
    const normals = normalsFromNative || cutterSource !== undefined ? new Float32Array(vertices.length) : undefined;
    const point = new THREE.Vector3();
    const localCenter = new THREE.Vector3(...center).sub(new THREE.Vector3(...origin));
    for (const [at, vertex] of indices.entries()) {
      if (slices.due()) await slices.pause();
      const first = vertex * 3;
      point.set(positions[first]!, positions[first + 1]!, positions[first + 2]!);
      point.toArray(vertices, at * 3);
      if (normals && normalsFromNative) normals.set(normalsFromNative.subarray(first, first + 3), at * 3);
      else if (normals) {
        const firstCorner = at - at % 3;
        const height = positions[3 * indices[firstCorner]! + axis];
        const cap = termination && height === positions[3 * indices[firstCorner + 1]! + axis]
          && height === positions[3 * indices[firstCorner + 2]! + axis];
        if (cap) point.set(0, 0, 0).setComponent(axis, termination.open === "upper" ? 1 : -1);
        else point.sub(localCenter).setComponent(axis, 0).normalize().negate();
        point.toArray(normals, at * 3);
      }
    }
    const geometry = new THREE.BufferGeometry();
    geometries.push(geometry);
    geometry.setAttribute("position", new THREE.BufferAttribute(vertices, 3));
    if (normals) geometry.setAttribute("normal", new THREE.BufferAttribute(normals, 3));
    else geometry.computeVertexNormals();
    const object = new THREE.Mesh(geometry, source.material);
    object.castShadow = source.object.castShadow;
    object.receiveShadow = source.object.receiveShadow;
    object.userData[ICON_SOURCE_LAYER] = source.object.userData[ICON_SOURCE_LAYER];
    object.userData[ICON_SOURCE_NODE] = 0;
    if (cutterSource !== undefined) object.userData[ICON_CUTTER_SOURCE] = cutterSource;
    model.add(object);
  };
  try {
    await emit(stockMesh, subjectIndices);
    await emit(cutterMesh, cutterIndices, sourceIndex);
    const radial = (index: number) => [0, 1, 2].map(value => value === index ? bore.radius : 0) as [number, number, number];
    const cutLinework: Payload = {
      version: 1,
      edges: (termination ? termination.open === "upper" ? [termination.level, bore.upper[axis]] : [bore.lower[axis], termination.level] : [bore.lower[axis], bore.upper[axis]]).map((height, index) => {
        const rim = bore.center.map((value, dim) => (dim === axis ? height : value) - origin[dim]!) as [number, number, number];
        return { id: `box-bore-${index}`, layer: cutterMesh.object.userData[ICON_SOURCE_LAYER],
          curve: { kind: "ellipse", center: rim, majorAxis: radial((axis + 1) % 3), minorAxis: radial((axis + 2) % 3), range: [0, 2 * Math.PI] } };
      }),
    };
    const boxBore = registerBoxBore({ min: bore.lower, max: bore.upper, center: bore.center, axis, radius: bore.radius, termination });
    return { model, dispose, cutLinework, boxBore, ...(native.kind === "failed" ? { nativeBoreFallback: true as const } : {}) };
  } catch (error) {
    dispose();
    throw error;
  }
}
