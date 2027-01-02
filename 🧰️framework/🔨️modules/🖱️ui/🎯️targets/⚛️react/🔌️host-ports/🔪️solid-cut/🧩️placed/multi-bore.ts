/** 🕳️ Displays a certified set of disjoint parallel through bores. */
import * as THREE from "three";
import { MAX_EXACT_CUTTERS, MAX_EXACT_PREVIEW_SCALARS } from "../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";
import { analyticCutMesh, snapshotMesh } from "../../🧊️scene-objects/🟦️.ts";
import { ICON_CUTTER_SOURCE, ICON_SOURCE_LAYER, ICON_SOURCE_NODE, ICON_SOURCE_ROOT } from "../../🖋️drawing/🗂️layers/🟦️.ts";
import type { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import { verifyCylinderGeometry } from "../🪈️cylinder-source/🟦️.ts";
import { verifyBoxMesh } from "./box-bore.ts";
import { snapshot, valid } from "./box-difference.ts";
import { exactCutFraction } from "./exact-progress.ts";
import type { PlacedCutModel, RenderExactCut } from "./🟦️.ts";

/** 🧰️ Dispatches only corroborated, bounded through bores and retains their source attribution. */
export async function multiBoreDifference(stock: PlacedCutModel, cutters: readonly { source: PlacedCutModel; sourceIndex: number }[], slices: Slices, progress?: (value: number) => void, render?: RenderExactCut): Promise<PlacedCutModel | undefined> {
  const box = stock.exactBox;
  if (!render || !box || !stock.exactGlb || cutters.length < 2 || cutters.length > MAX_EXACT_CUTTERS || cutters.some(({ source }) => !source.exactGlb || !source.cylinder)) return;
  const inputs = [stock, ...cutters.map(({ source }) => source)];
  if (inputs.reduce((total, source) => total + source.exactGlb!.byteLength, 0) > (32 << 20)) return;
  const models = inputs.map(source => source.model), descriptions = JSON.stringify([box.size, ...cutters.map(({ source }) => source.cylinder!.band)]);
  const frames = [box.frame, ...cutters.map(({ source }) => source.cylinder!.frame)];
  const matrices = frames.map(frame => frame.matrixWorld.clone());
  if (matrices.some(matrix => !matrix.elements.every(Number.isFinite) || matrix.elements[3] !== 0 || matrix.elements[7] !== 0 || matrix.elements[11] !== 0 || matrix.elements[15] !== 1 || matrix.determinant() <= 0)) return;
  const bytes = inputs.map(source => source.exactGlb!.slice());
  const originalBytes = inputs.map(source => source.exactGlb!);
  const meshes: NonNullable<ReturnType<typeof analyticCutMesh> extends Generator<unknown, infer T, unknown> ? T : never>[] = [], sourceGeometries: THREE.BufferGeometry[] = [];
  const evidence: NonNullable<ReturnType<typeof snapshotMesh>>[] = [];
  for (const [index, source] of inputs.entries()) {
    const mesh = await slices.drain(analyticCutMesh(source.model, frames[index]!));
    if (!mesh) return;
    const proof = snapshotMesh(mesh.object.geometry, 4 << 20);
    if (!proof || !(index === 0 ? await slices.drain(verifyBoxMesh(mesh.object.geometry, box.size)) : await slices.drain(verifyCylinderGeometry(mesh.object.geometry, source.cylinder!.band)))) return;
    meshes.push(mesh); sourceGeometries.push(mesh.object.geometry); evidence.push(proof);
  }
  const inverse = matrices[0]!.clone().invert(), tools = [], bores: { axis: number; center: number[]; radius: number }[] = [];
  for (const [index, { source }] of cutters.entries()) {
    const band = source.cylinder!.band, relative = inverse.clone().multiply(matrices[index + 1]!);
    const linear = new THREE.Matrix3().setFromMatrix4(relative);
    const center = new THREE.Vector3(...band.frame.origin).applyMatrix4(relative).toArray();
    const x = new THREE.Vector3(...band.frame.x).applyMatrix3(linear), y = new THREE.Vector3(...band.frame.y).applyMatrix3(linear), z = new THREE.Vector3(...band.frame.z).applyMatrix3(linear).toArray();
    const axis = [0, 1, 2].reduce((a, b) => Math.abs(z[b]!) > Math.abs(z[a]!) ? b : a), scale = x.length(), depth = z[axis]!, tolerance = 256 * Number.EPSILON;
    const radius = band.radius * scale, ends = [center[axis]! + band.lower * depth, center[axis]! + band.upper * depth];
    if (!center.every(Number.isFinite) || !(radius > 0) || !Number.isFinite(radius) || !(scale > 0) || !Number.isFinite(depth) || depth === 0
      || z.some((value, dim) => dim !== axis && Math.abs(value) > Math.abs(depth) * tolerance)
      || Math.abs(x.getComponent(axis)) > scale * tolerance || Math.abs(y.getComponent(axis)) > scale * tolerance
      || Math.abs(x.dot(y)) > scale ** 2 * tolerance || Math.abs(scale - y.length()) > scale * tolerance
      || Math.min(...ends) >= 0 || Math.max(...ends) <= box.size[axis]!
      || center.some((value, dim) => dim !== axis && (value - radius <= 0 || value + radius >= box.size[dim]!))
      || bores.some(other => other.axis !== axis || Math.hypot(...center.filter((_, dim) => dim !== axis).map((value, i) => value - other.center.filter((_, dim) => dim !== axis)[i]!)) <= radius + other.radius)) return;
    bores.push({ axis, center, radius });
    const m = relative.elements;
    tools.push({ bytes: bytes[index + 1]!, relativeTransform: Float64Array.from([0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14], i => m[i]!) });
  }
  const current = async () => {
    for (const [index, source] of inputs.entries()) {
      if (source.model !== models[index] || source.exactGlb !== originalBytes[index] || source.exactGlb!.length !== bytes[index]!.length || source.exactGlb!.some((value, i) => value !== bytes[index]![i])) return false;
      frames[index]!.updateWorldMatrix(true, false);
      const mesh = await slices.drain(analyticCutMesh(source.model, frames[index]!));
      if (!mesh || !frames[index]!.matrixWorld.equals(matrices[index]!) || !evidence[index]!.current() || mesh.object !== meshes[index]!.object || mesh.object.geometry !== sourceGeometries[index] || mesh.material !== meshes[index]!.material) return false;
    }
    return stock.exactBox === box && box.frame === frames[0] && cutters.every(({ source }, index) => source.cylinder?.frame === frames[index + 1]) && descriptions === JSON.stringify([box.size, ...cutters.map(({ source }) => source.cylinder!.band)]);
  };
  if (!await current()) return;
  let preview;
  let reported = 0;
  try {
    const result = await render({ stock: bytes[0]!, cutters: tools, tolerance: Math.min(...bores.map(bore => bore.radius)) * (1 - Math.cos(Math.PI / 96)) }, { signal: slices.signal, onProgress: progress && (event => {
      const fraction = exactCutFraction(event, cutters.length);
      if (fraction > reported) { reported = fraction; progress(fraction); }
    }) });
    slices.signal?.throwIfAborted();
    preview = snapshot(result, MAX_EXACT_PREVIEW_SCALARS);
  } catch (error) {
    if (slices.signal?.aborted || error instanceof Error && (error.name === "AbortError" || error.message === "geometry.exact-solid-cancelled")) throw error;
    return;
  }
  if (!preview || !await valid(preview, slices, box.size, cutters.length, "multi-bore") || !await current()) return;
  const labels = new Map(preview.labels.edges.map(row => [row.id, row.label]));
  const edges: NonNullable<PlacedCutModel["cutLinework"]>["edges"][number][] = [];
  const fullTurn = 2 * Math.PI;
  const rimCaps = new Map<number, { cap: number; joinTolerance: number; arcs: [number, number][] }>();
  const witnessedCaps = new Set<number>();
  const floatTolerance = Math.max(...box.size) * 2 ** -21;
  for (const [index, id] of preview.edgeIds.entries()) {
    if (slices.due()) await slices.pause();
    if (preview.edgeFeatures![index] !== 1) continue;
    const source = preview.edgeSources![index]!, layer = meshes[source]!.object.userData[ICON_SOURCE_LAYER];
    const first = index * 6;
    const start = new THREE.Vector3().fromArray(preview.edgePositions, first);
    const end = new THREE.Vector3().fromArray(preview.edgePositions, first + 3);
    if (source === 0) {
      edges.push({ id: `native-${labels.get(id)}-${index}`, layer, curve: { kind: "line", origin: start.toArray(), direction: end.sub(start).toArray(), range: [0, 1] } });
      continue;
    }
    const { axis, center, radius } = bores[source - 1]!;
    const u = (axis + 1) % 3, v = (axis + 2) % 3;
    const cap = Number(start.getComponent(axis) > box.size[axis]! / 2);
    const plane = cap * box.size[axis]!;
    const tolerance = Math.min(floatTolerance, radius * 1e-3);
    if ([start, end].some(point => Math.abs(point.getComponent(axis) - plane) > tolerance
      || Math.abs(Math.hypot(point.getComponent(u) - center[u]!, point.getComponent(v) - center[v]!) - radius) > tolerance)) return;
    const angle = (point: THREE.Vector3) => {
      const radians = Math.atan2(point.getComponent(v) - center[v]!, point.getComponent(u) - center[u]!);
      return radians < 0 ? radians + fullTurn : radians;
    };
    const firstAngle = angle(start), lastAngle = angle(end);
    const low = Math.min(firstAngle, lastAngle), high = Math.max(firstAngle, lastAngle);
    if (low === high || high - low === Math.PI) return;
    const arc: [number, number] = high - low > Math.PI ? [high, low + fullTurn] : [low, high];
    const known = rimCaps.get(id);
    if (known) {
      if (known.cap !== cap) return;
      known.arcs.push(arc);
      continue;
    }
    const capKey = 2 * source + cap;
    if (witnessedCaps.has(capKey)) return;
    witnessedCaps.add(capKey);
    rimCaps.set(id, { cap, joinTolerance: 2 * tolerance / radius, arcs: [arc] });
    const rimCenter = new THREE.Vector3().fromArray(center).setComponent(axis, plane);
    const major = new THREE.Vector3().setComponent(u, radius), minor = new THREE.Vector3().setComponent(v, radius);
    edges.push({ id: `native-${labels.get(id)}`, layer, curve: { kind: "ellipse", center: rimCenter.toArray(), majorAxis: major.toArray(), minorAxis: minor.toArray(), range: [0, 2 * Math.PI] } });
  }
  if (witnessedCaps.size !== 2 * cutters.length) return;
  for (const { arcs, joinTolerance } of rimCaps.values()) {
    if (arcs.length < 3) return;
    arcs.sort((left, right) => left[0] - right[0]);
    for (const [index, [start, end]] of arcs.entries()) {
      if (slices.due()) await slices.pause();
      const next = arcs[(index + 1) % arcs.length]!;
      const nextStart = next[0] + (index + 1 === arcs.length ? fullTurn : 0);
      const tolerance = Math.min(joinTolerance, (end - start) / 8, (next[1] - next[0]) / 8);
      if (Math.abs(nextStart - end) > tolerance) return;
    }
  }
  const model = new THREE.Group(), geometries: THREE.BufferGeometry[] = [];
  model.matrixAutoUpdate = false; model.matrix.copy(matrices[0]!); model.userData[ICON_SOURCE_ROOT] = true;
  try {
    const pieces = inputs.map(() => ({ positions: [] as number[], normals: [] as number[], indices: [] as number[], vertices: new Map<number, number>() }));
    for (const [index, owner] of preview.triangleSources.entries()) {
      if (slices.due()) await slices.pause();
      const piece = pieces[owner]!;
      for (let corner = 0; corner < 3; corner++) {
        const vertex = preview.indices[3 * index + corner]!;
        let local = piece.vertices.get(vertex);
        if (local === undefined) {
          local = piece.positions.length / 3;
          piece.vertices.set(vertex, local);
          const offset = vertex * 3;
          piece.positions.push(preview.positions[offset]!, preview.positions[offset + 1]!, preview.positions[offset + 2]!);
          piece.normals.push(preview.normals[offset]!, preview.normals[offset + 1]!, preview.normals[offset + 2]!);
        }
        piece.indices.push(local);
      }
    }
    for (const [index, piece] of pieces.entries()) {
      if (!piece.positions.length) continue;
      const geometry = new THREE.BufferGeometry(); geometries.push(geometry);
      geometry.setIndex(piece.indices);
      geometry.setAttribute("position", new THREE.Float32BufferAttribute(piece.positions, 3));
      geometry.setAttribute("normal", new THREE.Float32BufferAttribute(piece.normals, 3));
      const source = meshes[index]!, mesh = new THREE.Mesh(geometry, source.material);
      mesh.castShadow = source.object.castShadow; mesh.receiveShadow = source.object.receiveShadow;
      mesh.userData[ICON_SOURCE_LAYER] = source.object.userData[ICON_SOURCE_LAYER];
      mesh.userData[ICON_SOURCE_NODE] = meshes[0]!.object.userData[ICON_SOURCE_NODE] ?? 0;
      if (index) mesh.userData[ICON_CUTTER_SOURCE] = cutters[index - 1]!.sourceIndex;
      model.add(mesh);
    }
    if (!await current()) { geometries.forEach(geometry => geometry.dispose()); return; }
    return { model, cutLinework: { version: 1, edges }, dispose: () => geometries.forEach(geometry => geometry.dispose()) };
  } catch (error) { geometries.forEach(geometry => geometry.dispose()); throw error; }
}
