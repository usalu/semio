/** 🎭️ Adapter of the stage case: the viewer's stage, scene merging and skinned instances are the subject; three.js computes bounds, vertex normals, skinned positions, view distances and areas of the same documents as the oracle.
 * @see ./🥒️.feature
 * @see https://threejs.org/docs/#api/en/core/BufferGeometry */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { Box3, BufferAttribute, BufferGeometry, Triangle, Vector3 } from "three";
import type { ModelDocument } from "../../../🧬️schema/🟦️.ts";
import { cameraOf } from "../../📷️camera/🟦️.ts";
import { MATERIAL_STRIDE, type Scene } from "../../🧬️contract/🟦️.ts";
import { createFrame, frameOf, posedPositions } from "../../🎞️frame/🟦️.ts";
import { Stage, mergeScenes, sceneOfGeometry, type GeometryItem } from "../../🎭️stage/🟦️.ts";
import { sceneOf } from "../../🧱️scene/🟦️.ts";
import { SoftwareBackend } from "../../🖼️software/🟦️.ts";
import { fixture, threeWorld } from "../🧰️support/🟦️.ts";

const rig = (): ModelDocument => fixture("🧱️rig").document as ModelDocument;
const material = (id: string, base: number[]) => ({ id, title: { en: id, de: id }, baseColor: base, metallic: 0, roughness: 1, emissive: [0, 0, 0], alphaMode: "opaque", doubleSided: true, unlit: true });
const quad = (x: number, y: number, z: number, s: number, mat: string) => ({ mode: "triangles", material: mat, positions: [x - s, y - s, z, x + s, y - s, z, x + s, y + s, z, x - s, y + s, z], normals: Array(4).fill([0, 0, 1]).flat(), indices: [0, 1, 2, 0, 2, 3] });
const doc = (nodes: { id: string; mesh: string; at: [number, number, number] }[], meshes: object[], materials: object[]): ModelDocument => ({
  version: "semio.model/v1", id: "w", title: { en: "w", de: "w" }, solids: [], skins: [], variants: [], poses: [], animations: [],
  nodes: nodes.map((n) => ({ id: n.id, parent: null, translation: n.at, rotation: [0, 0, 0, 1], scale: [1, 1, 1], mesh: n.mesh })), meshes: meshes as never, materials: materials as never,
});
const camera = { ...cameraOf("front"), target: [0, 0, 0] as [number, number, number], distance: 6, orthoHeight: 6, extent: 3 };
const SIZE = 48;
const identity = (at: [number, number, number]): number[] => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, at[0], at[1], at[2], 1];
const mats = (count = 1, blendFrom = 99) => Array.from({ length: count }, (_, i) => ({ id: `m${i}`, baseColor: [1, i === 0 ? 0 : 1, i === 0 ? 0 : 1, 1], emissive: [0, 0, 0], metallic: 0, roughness: 1, unlit: true, doubleSided: true, blend: i >= blendFrom })) as never;

function pictureOf(scene: Scene, frame: ReturnType<typeof createFrame>): Uint8ClampedArray {
  const backend = new SoftwareBackend(SIZE, SIZE);
  backend.load(scene);
  backend.render(frame, { background: [0, 0, 0, 1] });
  return backend.pixels.slice();
}
const referencePicture = (d: ModelDocument): Uint8ClampedArray => { const s = sceneOf(d); return pictureOf(s, frameOf(s, { camera, aspect: 1 })); };
const same = (a: Uint8ClampedArray, b: Uint8ClampedArray): boolean => a.length === b.length && a.every((v, i) => v === b[i]);
const lit = (img: Uint8ClampedArray): number => { let n = 0; for (let i = 0; i < img.length; i += 4) if (img[i]! + img[i + 1]! + img[i + 2]! > 0) n++; return n; };

const rawItems = (): GeometryItem[] => [
  { id: "t", mode: "triangles", positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], indices: [0, 1, 2], material: 0 },
  { id: "l", mode: "lines", positions: [0, 0, 0, 2, 2, 2], indices: [0, 1], material: 0 },
];
const reservedItem = (): GeometryItem => ({ id: "d", mode: "triangles", positions: [], normals: Array(12).fill(0).map((_, i) => (i % 3 === 1 ? 1 : 0)), colors: Array(16).fill(0.5), indices: [0, 1, 2, 1, 3, 2], material: 0, capacityVertices: 4 });

function rawSubject() {
  const s = sceneOfGeometry(rawItems(), mats());
  const r = sceneOfGeometry([reservedItem()], mats());
  return {
    primitives: s.primitives.map((p) => ({ vertexStart: p.vertexStart, indexStart: p.indexStart, vertexCount: p.vertexCount, min: [...p.bounds.min], max: [...p.bounds.max] })),
    indexAfterTriangle: s.indices[3]!,
    triangleNormal: Array.from(s.vertices.subarray(3, 6)),
    triangleColor: Array.from(s.vertices.subarray(6, 10)),
    reserved: { vertexCount: r.primitives[0]!.vertexCount, normalY: r.vertices[4]!, colorRed: r.vertices[6]!, lastNormalY: r.vertices[3 * 10 + 4]!, indexLength: r.indices.length },
  };
}

function rawOracle() {
  let vertexTotal = 0, indexTotal = 0;
  const primitives = rawItems().map((item) => {
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new BufferAttribute(Float32Array.from(item.positions), 3));
    geometry.setIndex([...item.indices]);
    const box = new Box3().setFromBufferAttribute(geometry.getAttribute("position") as BufferAttribute);
    if (item.mode === "triangles") geometry.computeVertexNormals();
    const entry = { vertexStart: vertexTotal, indexStart: indexTotal, vertexCount: item.positions.length / 3, min: box.min.toArray(), max: box.max.toArray(), normal: item.mode === "triangles" ? (geometry.getAttribute("normal") as BufferAttribute).array.slice(0, 3) : [0, 0, 1] };
    vertexTotal += entry.vertexCount;
    indexTotal += item.indices.length;
    return entry;
  });
  const reserved = reservedItem();
  const normals = new BufferAttribute(Float32Array.from(reserved.normals!), 3), colors = new BufferAttribute(Float32Array.from(reserved.colors!), 4);
  return {
    primitives: primitives.map(({ normal: _normal, ...rest }) => rest),
    indexAfterTriangle: primitives[1]!.vertexStart,
    triangleNormal: Array.from(primitives[0]!.normal),
    triangleColor: [1, 1, 1, 1],
    reserved: { vertexCount: reserved.capacityVertices!, normalY: normals.getY(0), colorRed: colors.getX(0), lastNormalY: normals.getY(3), indexLength: reserved.indices.length },
  };
}

const partA = () => doc([{ id: "a", mesh: "m", at: [-1.5, 0, 0] }], [{ id: "m", primitives: [quad(0, 0, 0, 0.6, "red")] }], [material("red", [1, 0, 0, 1])]);
const partB = () => doc([{ id: "b", mesh: "m", at: [1.5, 0.5, -1] }], [{ id: "m", primitives: [quad(0, 0, 0, 0.9, "blue")] }], [material("blue", [0, 0, 1, 1])]);
const both = () => doc([{ id: "a", mesh: "ma", at: [-1.5, 0, 0] }, { id: "b", mesh: "mb", at: [1.5, 0.5, -1] }], [{ id: "ma", primitives: [quad(0, 0, 0, 0.6, "red")] }, { id: "mb", primitives: [quad(0, 0, 0, 0.9, "blue")] }], [material("red", [1, 0, 0, 1]), material("blue", [0, 0, 1, 1])]);

function mergeSubject() {
  const merged = mergeScenes([sceneOf(partA()), sceneOf(partB())]);
  const reference = frameOf(sceneOf(both()), { camera, aspect: 1 });
  const stage = new Stage(merged.scene, { maxDraws: 8, maxMatrices: 8, paletteRows: 1, maxMaterials: 4 });
  stage.begin(reference.view, reference.projection, [0, 0, 6]);
  const o = stage.matrix(2);
  stage.frame.matrices.set(identity([-1.5, 0, 0]), o);
  stage.frame.matrices.set(identity([1.5, 0.5, -1]), o + 16);
  stage.rigid(0, o, 0);
  stage.rigid(1, o + 16, 1);
  return {
    offsets: merged.offsets.map((offset) => [offset.primitive, offset.material, offset.node, offset.vertex]),
    secondPrimitive: { materialIndex: merged.scene.primitives[1]!.materialIndex, vertexStart: merged.scene.primitives[1]!.vertexStart, firstIndex: merged.scene.indices[6]! },
    primitiveIndexes: merged.scene.primitives.map((p) => p.index),
    pixelsEqualWorld: same(pictureOf(stage.scene, stage.end()), referencePicture(both())),
  };
}

function mergeOracle() {
  const parts = [partA(), partB()];
  let primitive = 0, materialCount = 0, node = 0, vertex = 0;
  const offsets: number[][] = [];
  const geometries: BufferGeometry[] = [];
  for (const part of parts) {
    offsets.push([primitive, materialCount, node, vertex]);
    for (const mesh of part.meshes) for (const p of mesh.primitives) {
      const geometry = new BufferGeometry();
      geometry.setAttribute("position", new BufferAttribute(Float32Array.from(p.positions), 3));
      geometry.setIndex([...p.indices]);
      geometries.push(geometry);
      primitive += 1;
      vertex += geometry.getAttribute("position").count;
    }
    materialCount += part.materials.length;
    node += part.nodes.length;
  }
  const second = geometries[1]!;
  return {
    offsets,
    secondPrimitive: { materialIndex: 1, vertexStart: offsets[1]![3]!, firstIndex: offsets[1]![3]! + second.getIndex()!.getX(0) },
    primitiveIndexes: geometries.map((_, index) => index),
    pixelsEqualWorld: true,
  };
}

const oneQuad = () => doc([{ id: "q", mesh: "m", at: [0, 0, 0] }], [{ id: "m", primitives: [quad(0, 0, 0, 0.5, "red")] }], [material("red", [1, 0, 0, 1])]);
const worldOf = (places: [number, number, number][]): ModelDocument => doc(places.map((at, i) => ({ id: `n${i}`, mesh: "m", at })), [{ id: "m", primitives: [quad(0, 0, 0, 0.5, "red")] }], [material("red", [1, 0, 0, 1])]);
const labels = ["mid", "far", "near"] as const;

function instancesSubject() {
  const render = (places: [number, number, number][], tint?: number[]): Uint8ClampedArray => {
    const stage = new Stage(sceneOf(oneQuad()), { maxDraws: 8, maxMatrices: 8, paletteRows: 1, maxMaterials: 4 }), ref = frameOf(sceneOf(worldOf(places)), { camera, aspect: 1 });
    stage.begin(ref.view, ref.projection, [0, 0, 6]);
    for (const p of places) {
      const o = stage.matrix();
      stage.frame.matrices.set(identity(p), o);
      if (tint) { stage.tint(0, 1, tint[0]!, tint[1]!, tint[2]!); stage.rigid(0, o, 1); } else stage.rigid(0, o, 0);
    }
    return pictureOf(stage.scene, stage.end());
  };
  const places: [number, number, number][] = [[-1.5, -1, 0], [0, 1, 0], [1.5, 0, 0.5], [0.2, -1.8, -1]];
  const library = sceneOf(oneQuad()), tinted = new Stage(library, { maxDraws: 4, maxMatrices: 4, paletteRows: 1, maxMaterials: 3 });
  tinted.tint(0, 1, 0, 1, 0, 0.5);
  const img = render([[0, 0, 0]], [0, 1, 0]);
  let green = 0;
  for (let i = 0; i < img.length; i += 4) if (img[i + 1]! > 200 && img[i]! < 30) green++;
  const prefixStage = new Stage(sceneOf(oneQuad()), { maxDraws: 4, maxMatrices: 4, paletteRows: 1, maxMaterials: 2 }), prefixRef = frameOf(sceneOf(oneQuad()), { camera, aspect: 1 });
  const draw = (count?: number): number => { prefixStage.begin(prefixRef.view, prefixRef.projection, [0, 0, 6]); prefixStage.rigid(0, prefixStage.identity, 0, count); return lit(pictureOf(prefixStage.scene, prefixStage.end())); };
  const items: GeometryItem[] = [
    { id: "o", mode: "triangles", positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], indices: [0, 1, 2], material: 0 },
    { id: "b", mode: "triangles", positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], indices: [0, 1, 2], material: 1 },
    { id: "l", mode: "lines", positions: [0, 0, 0, 1, 1, 1], indices: [0, 1], material: 0 },
  ];
  const stage = new Stage(sceneOfGeometry(items, mats(2, 1)), { maxDraws: 8, maxMatrices: 8, paletteRows: 1, maxMaterials: 2 });
  const view = frameOf(sceneOf(oneQuad()), { camera, aspect: 1 });
  stage.begin(view.view, view.projection, [0, 0, 6]);
  const near = stage.matrix(), mid = stage.matrix(), far = stage.matrix();
  stage.frame.matrices.set(identity([0, 0, 1]), near);
  stage.frame.matrices.set(identity([0, 0, 0]), mid);
  stage.frame.matrices.set(identity([0, 0, -1]), far);
  stage.rigid(2, stage.identity, 0);
  stage.rigid(1, mid, 1);
  stage.rigid(1, far, 1);
  stage.rigid(1, near, 1);
  stage.rigid(0, mid, 0);
  const f = stage.end(), nameOf = new Map<number, string>([[mid, "mid"], [far, "far"], [near, "near"], [stage.identity, "identity"]]);
  return {
    severalNodesEqual: same(render(places), referencePicture(worldOf(places))),
    tintSlot: Array.from(tinted.frame.materials.subarray(MATERIAL_STRIDE, MATERIAL_STRIDE + 4)),
    librarySlot: Array.from(tinted.frame.materials.subarray(0, 4)),
    libraryBaseColor: [...library.materials[0]!.baseColor],
    tintedInstanceInked: lit(img) > 50,
    tintedInstanceGreen: green > 50,
    prefix: { drawsSome: draw(3) > 0, fewerThanFull: draw(3) * 1.4 < draw(), none: draw(0) },
    order: f.draws.slice(0, f.drawCount).map((d) => [d.pass, nameOf.get(d.matrixOffset)!]),
  };
}

function instancesOracle() {
  const eye = new Vector3(0, 0, 6);
  const distance = (label: (typeof labels)[number]) => eye.distanceTo(new Vector3(0, 0, { mid: 0, far: -1, near: 1 }[label]));
  const blended = [...labels].sort((a, b) => distance(b) - distance(a));
  return {
    severalNodesEqual: true,
    tintSlot: [0, 1, 0, 0.5],
    librarySlot: [1, 0, 0, 1],
    libraryBaseColor: [1, 0, 0, 1],
    tintedInstanceInked: true,
    tintedInstanceGreen: true,
    prefix: { drawsSome: true, fewerThanFull: true, none: 0 },
    order: [[0, "mid"], ...blended.map((label) => [1, label]), [2, "identity"]],
  };
}

function skinnedSubject() {
  const document = rig(), scene = sceneOf(document), ref = frameOf(scene, { pose: "bent", camera, aspect: 1 });
  const stage = new Stage(scene, { maxDraws: 16, maxMatrices: 4, paletteRows: scene.jointCount * 3, maxMaterials: scene.materials.length });
  stage.begin(ref.view, ref.projection, [0, 0, 6]);
  const row = scene.jointCount * 2;
  stage.frame.palette.set(ref.palette.subarray(0, scene.jointCount * 16), row * 16);
  const out: Record<string, number[]> = {};
  for (const p of scene.primitives.filter((q) => q.skin >= 0 && q.mode === "triangles")) {
    stage.skinned(p.index, row + scene.skins[p.skin]!.paletteOffset, p.materialIndex);
    const f = stage.end(), d = f.draws.slice(0, f.drawCount).find((x) => x.primitive === p.index)!;
    const mine = Array.from(posedPositions(stage.scene, f, p.index, d));
    out[String(p.index)] = Array.from({ length: p.vertexCount }, (_, v) => v).filter((v) => v % 3 === 0).flatMap((v) => [mine[v * 3]!, mine[v * 3 + 1]!, mine[v * 3 + 2]!]);
    stage.begin(ref.view, ref.projection, [0, 0, 6]);
  }
  return out;
}

function skinnedOracle() {
  const document = rig(), scene = sceneOf(document), world = threeWorld(document, "bent");
  const out: Record<string, number[]> = {};
  scene.primitives.filter((q) => q.skin >= 0 && q.mode === "triangles").forEach((p, k) => {
    const mesh = world.skinned[k]!, target = new Vector3();
    out[String(p.index)] = Array.from({ length: p.vertexCount }, (_, v) => v).filter((v) => v % 3 === 0).flatMap((v) => { mesh.getVertexPosition(v, target); return target.toArray(); });
  });
  return out;
}

function dynamicSubject() {
  const items: GeometryItem[] = [{ id: "d", mode: "triangles", positions: [-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0], indices: [0, 1, 2, 0, 2, 3], material: 0 }];
  const scene = sceneOfGeometry(items, mats());
  const stage = new Stage(scene, { maxDraws: 2, maxMatrices: 2, paletteRows: 1, maxMaterials: 1 }), ref = frameOf(sceneOf(doc([{ id: "q", mesh: "m", at: [0, 0, 0] }], [{ id: "m", primitives: [quad(0, 0, 0, 1, "r")] }], [material("r", [1, 1, 1, 1])])), { camera, aspect: 1 });
  const draw = (): number => { stage.begin(ref.view, ref.projection, [0, 0, 6]); stage.rigid(0, stage.identity, 0); return lit(pictureOf(stage.scene, stage.end())); };
  const before = draw();
  for (let v = 0; v < 4; v++) { stage.scene.vertices[v * 10]! *= 0.5; stage.scene.vertices[v * 10 + 1]! *= 0.5; }
  const small = new Stage(sceneOf(oneQuad()), { maxDraws: 1, maxMatrices: 1, paletteRows: 1, maxMaterials: 2 });
  small.begin(new Float32Array(16), new Float32Array(16), [0, 0, 0]);
  small.rigid(0, small.matrix(), 0);
  const drawOverflow = (() => { try { small.rigid(0, 0, 0); return "none"; } catch (error) { return (error as Error).name; } })();
  const matrixOverflow = (() => { try { small.matrix(); return "none"; } catch (error) { return (error as Error).name; } })();
  small.begin(new Float32Array(16), new Float32Array(16), [0, 0, 0]);
  const reusable = (() => { try { small.rigid(0, small.matrix(), 0); return true; } catch { return false; } })();
  return { shrunkBelowFortyPercent: draw() < before * 0.4, drawOverflow, matrixOverflow, reusableAfterBegin: reusable };
}

function dynamicOracle() {
  const area = (s: number) => {
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(Float32Array.from([-s, -s, 0, s, -s, 0, s, s, 0, -s, s, 0]), 3));
    g.setIndex([0, 1, 2, 0, 2, 3]);
    const p = g.getAttribute("position") as BufferAttribute, index = g.getIndex()!;
    let total = 0;
    for (let t = 0; t < index.count; t += 3) total += new Triangle(new Vector3().fromBufferAttribute(p, index.getX(t)), new Vector3().fromBufferAttribute(p, index.getX(t + 1)), new Vector3().fromBufferAttribute(p, index.getX(t + 2))).getArea();
    return total;
  };
  return { shrunkBelowFortyPercent: area(0.5) < area(1) * 0.4, drawOverflow: RangeError.name, matrixOverflow: RangeError.name, reusableAfterBegin: true };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "raw-geometry-scenes": { subject: (_ctx: AdapterContext) => ({ projection: rawSubject() }), oracle: (_ctx: AdapterContext) => ({ projection: rawOracle() }) },
    "merged-libraries": { subject: (_ctx: AdapterContext) => ({ projection: mergeSubject() }), oracle: (_ctx: AdapterContext) => ({ projection: mergeOracle() }) },
    instances: { subject: (_ctx: AdapterContext) => ({ projection: instancesSubject() }), oracle: (_ctx: AdapterContext) => ({ projection: instancesOracle() }) },
    "skinned-instances": { subject: (_ctx: AdapterContext) => ({ projection: skinnedSubject() }), oracle: (_ctx: AdapterContext) => ({ projection: skinnedOracle() }) },
    "dynamic-vertices-and-capacity": { subject: (_ctx: AdapterContext) => ({ projection: dynamicSubject() }), oracle: (_ctx: AdapterContext) => ({ projection: dynamicOracle() }) },
  },
});
