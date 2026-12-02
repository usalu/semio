/** 🎭️ Stage: raw geometry scenes, merged libraries and instance lists render pixel-for-pixel what the one-document `frameOf` path renders for the same world; skinned instances read their own palette rows; prefix draws, dynamic vertices, ordering and capacities behave as documented.
 * @see ./🥒️.feature — the language-agnostic specification */
import { Vector3 } from "three";
import { describe, expect, it } from "vitest";
import type { ModelDocument } from "../../../🧬️schema/🟦️.ts";
import { cameraOf } from "../../📷️camera/🟦️.ts";
import { MATERIAL_STRIDE, type Scene } from "../../🧬️contract/🟦️.ts";
import { createFrame, frameOf, posedPositions } from "../../🎞️frame/🟦️.ts";
import { Stage, mergeScenes, sceneOfGeometry, type GeometryItem } from "../../🎭️stage/🟦️.ts";
import { sceneOf } from "../../🧱️scene/🟦️.ts";
import { SoftwareBackend } from "../../🖼️software/🟦️.ts";
import { fixture, threeWorld } from "../🧰️support/🟦️.ts";

const rig = fixture("🧱️rig").document as ModelDocument;
const material = (id: string, base: number[], extra: object = {}) => ({ id, title: { en: id, de: id }, baseColor: base, metallic: 0, roughness: 1, emissive: [0, 0, 0], alphaMode: "opaque", doubleSided: true, unlit: true, ...extra });
const quad = (x: number, y: number, z: number, s: number, mat: string, extra: object = {}) => ({ mode: "triangles", material: mat, positions: [x - s, y - s, z, x + s, y - s, z, x + s, y + s, z, x - s, y + s, z], normals: Array(4).fill([0, 0, 1]).flat(), indices: [0, 1, 2, 0, 2, 3], ...extra });
const doc = (nodes: { id: string; mesh: string; at: [number, number, number] }[], meshes: object[], materials: object[]): ModelDocument => ({
  version: "semio.model/v1", id: "w", title: { en: "w", de: "w" }, solids: [], skins: [], variants: [], poses: [], animations: [],
  nodes: nodes.map((n) => ({ id: n.id, parent: null, translation: n.at, rotation: [0, 0, 0, 1], scale: [1, 1, 1], mesh: n.mesh })), meshes: meshes as never, materials: materials as never,
});
const camera = { ...cameraOf("front"), target: [0, 0, 0] as [number, number, number], distance: 6, orthoHeight: 6, extent: 3 };
const SIZE = 48;
const identity = (at: [number, number, number]): number[] => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, at[0], at[1], at[2], 1];

function pictureOf(scene: Scene, frame: ReturnType<typeof createFrame>): Uint8ClampedArray {
  const b = new SoftwareBackend(SIZE, SIZE);
  b.load(scene);
  b.render(frame, { background: [0, 0, 0, 1] });
  return b.pixels.slice();
}
const referencePicture = (d: ModelDocument): Uint8ClampedArray => { const s = sceneOf(d); return pictureOf(s, frameOf(s, { camera, aspect: 1 })); };
const same = (a: Uint8ClampedArray, b: Uint8ClampedArray): boolean => a.length === b.length && a.every((v, i) => v === b[i]);
const lit = (img: Uint8ClampedArray): number => { let n = 0; for (let i = 0; i < img.length; i += 4) if (img[i]! + img[i + 1]! + img[i + 2]! > 0) n++; return n; };

describe("sceneOfGeometry", () => {
  const mats = [{ id: "a", baseColor: [1, 0, 0, 1], emissive: [0, 0, 0], metallic: 0, roughness: 1, unlit: true, doubleSided: true, blend: false }] as never;
  it("lays items out one after the other with bounds, flat-smooth normals and white default colours", () => {
    const items: GeometryItem[] = [
      { id: "t", mode: "triangles", positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], indices: [0, 1, 2], material: 0 },
      { id: "l", mode: "lines", positions: [0, 0, 0, 2, 2, 2], indices: [0, 1], material: 0 },
    ];
    const s = sceneOfGeometry(items, mats);
    expect(s.primitives.length).toBe(2);
    expect(s.primitives[1]!.vertexStart).toBe(3);
    expect(s.primitives[1]!.indexStart).toBe(3);
    expect(s.indices[3]).toBe(3);
    expect(s.primitives[0]!.bounds).toEqual({ min: [0, 0, 0], max: [1, 1, 0] });
    expect(Array.from(s.vertices.subarray(3, 6))).toEqual([0, 0, 1]);
    expect(Array.from(s.vertices.subarray(6, 10))).toEqual([1, 1, 1, 1]);
  });
  it("reserves capacity and fills the reserved vertices with the given colours and normals", () => {
    const s = sceneOfGeometry([{ id: "d", mode: "triangles", positions: [], normals: Array(12).fill(0).map((_, i) => (i % 3 === 1 ? 1 : 0)), colors: Array(16).fill(0.5), indices: [0, 1, 2, 1, 3, 2], material: 0, capacityVertices: 4 }], mats);
    expect(s.primitives[0]!.vertexCount).toBe(4);
    expect(s.vertices[4]).toBe(1);
    expect(s.vertices[6]).toBe(0.5);
    expect(s.vertices[3 * 10 + 4]).toBe(1);
    expect(s.indices.length).toBe(6);
  });
});

describe("mergeScenes", () => {
  const a = doc([{ id: "a", mesh: "m", at: [-1.5, 0, 0] }], [{ id: "m", primitives: [quad(0, 0, 0, 0.6, "red")] }], [material("red", [1, 0, 0, 1])]);
  const b = doc([{ id: "b", mesh: "m", at: [1.5, 0.5, -1] }], [{ id: "m", primitives: [quad(0, 0, 0, 0.9, "blue")] }], [material("blue", [0, 0, 1, 1])]);
  const both = doc([{ id: "a", mesh: "ma", at: [-1.5, 0, 0] }, { id: "b", mesh: "mb", at: [1.5, 0.5, -1] }], [{ id: "ma", primitives: [quad(0, 0, 0, 0.6, "red")] }, { id: "mb", primitives: [quad(0, 0, 0, 0.9, "blue")] }], [material("red", [1, 0, 0, 1]), material("blue", [0, 0, 1, 1])]);
  it("re-indexes primitives, materials, nodes and vertices of the parts", () => {
    const m = mergeScenes([sceneOf(a), sceneOf(b)]);
    expect(m.offsets.map((o) => o.primitive)).toEqual([0, 1]);
    expect(m.offsets[1]).toMatchObject({ material: 1, node: 1, vertex: 4 });
    expect(m.scene.primitives[1]!.materialIndex).toBe(1);
    expect(m.scene.primitives[1]!.vertexStart).toBe(4);
    expect(m.scene.indices[6]).toBe(4);
    expect(m.scene.primitives.map((p) => p.index)).toEqual([0, 1]);
  });
  it("draws as the one-document world does, pixel for pixel", () => {
    const m = mergeScenes([sceneOf(a), sceneOf(b)]);
    const stage = new Stage(m.scene, { maxDraws: 8, maxMatrices: 8, paletteRows: 1, maxMaterials: 4 });
    stage.begin(frameOf(sceneOf(both), { camera, aspect: 1 }).view, frameOf(sceneOf(both), { camera, aspect: 1 }).projection, [0, 0, 6]);
    const o = stage.matrix(2);
    stage.frame.matrices.set(identity([-1.5, 0, 0]), o);
    stage.frame.matrices.set(identity([1.5, 0.5, -1]), o + 16);
    stage.rigid(0, o, 0);
    stage.rigid(1, o + 16, 1);
    expect(same(pictureOf(stage.scene, stage.end()), referencePicture(both))).toBe(true);
  });
});

describe("instances", () => {
  const one = doc([{ id: "q", mesh: "m", at: [0, 0, 0] }], [{ id: "m", primitives: [quad(0, 0, 0, 0.5, "red")] }], [material("red", [1, 0, 0, 1])]);
  const world = (places: [number, number, number][]): ModelDocument => doc(places.map((at, i) => ({ id: `n${i}`, mesh: "m", at })), [{ id: "m", primitives: [quad(0, 0, 0, 0.5, "red")] }], [material("red", [1, 0, 0, 1])]);
  const render = (places: [number, number, number][], tint?: number[]): Uint8ClampedArray => {
    const lib = sceneOf(one), stage = new Stage(lib, { maxDraws: 8, maxMatrices: 8, paletteRows: 1, maxMaterials: 4 }), ref = frameOf(sceneOf(world(places)), { camera, aspect: 1 });
    stage.begin(ref.view, ref.projection, [0, 0, 6]);
    for (const p of places) {
      const o = stage.matrix();
      stage.frame.matrices.set(identity(p), o);
      if (tint) { stage.tint(0, 1, tint[0]!, tint[1]!, tint[2]!); stage.rigid(0, o, 1); } else stage.rigid(0, o, 0);
    }
    return pictureOf(stage.scene, stage.end());
  };
  it("one primitive drawn at several matrices equals several nodes", () => {
    const places: [number, number, number][] = [[-1.5, -1, 0], [0, 1, 0], [1.5, 0, 0.5], [0.2, -1.8, -1]];
    expect(same(render(places), referencePicture(world(places)))).toBe(true);
  });
  it("a copied material slot recolours one instance without touching the library", () => {
    const lib = sceneOf(one), stage = new Stage(lib, { maxDraws: 4, maxMatrices: 4, paletteRows: 1, maxMaterials: 3 }), f = stage.frame;
    stage.tint(0, 1, 0, 1, 0, 0.5);
    expect(Array.from(f.materials.subarray(MATERIAL_STRIDE, MATERIAL_STRIDE + 4))).toEqual([0, 1, 0, 0.5]);
    expect(Array.from(f.materials.subarray(0, 4))).toEqual([0.25 * 4, 0, 0, 1].map((v, i) => (i === 0 ? 1 : v)));
    expect(lib.materials[0]!.baseColor).toEqual([1, 0, 0, 1]);
    const img = render([[0, 0, 0]], [0, 1, 0]);
    expect(lit(img)).toBeGreaterThan(50);
    let green = 0;
    for (let i = 0; i < img.length; i += 4) if (img[i + 1]! > 200 && img[i]! < 30) green++;
    expect(green).toBeGreaterThan(50);
  });
  it("draws only the first indices of a primitive when asked", () => {
    const lib = sceneOf(one), stage = new Stage(lib, { maxDraws: 4, maxMatrices: 4, paletteRows: 1, maxMaterials: 2 }), ref = frameOf(sceneOf(one), { camera, aspect: 1 });
    const draw = (count?: number): number => {
      stage.begin(ref.view, ref.projection, [0, 0, 6]);
      stage.rigid(0, stage.identity, 0, count);
      return lit(pictureOf(stage.scene, stage.end()));
    };
    expect(draw(3)).toBeGreaterThan(0);
    expect(draw(3) * 1.4).toBeLessThan(draw());
    expect(draw(0)).toBe(0);
  });
  it("sorts blended draws back to front after the opaque ones and lines last", () => {
    const items: GeometryItem[] = [
      { id: "o", mode: "triangles", positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], indices: [0, 1, 2], material: 0 },
      { id: "b", mode: "triangles", positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], indices: [0, 1, 2], material: 1 },
      { id: "l", mode: "lines", positions: [0, 0, 0, 1, 1, 1], indices: [0, 1], material: 0 },
    ];
    const mats = [0, 1].map((i) => ({ id: `m${i}`, baseColor: [1, 1, 1, 1], emissive: [0, 0, 0], metallic: 0, roughness: 1, unlit: true, doubleSided: true, blend: i === 1 })) as never;
    const stage = new Stage(sceneOfGeometry(items, mats), { maxDraws: 8, maxMatrices: 8, paletteRows: 1, maxMaterials: 2 });
    const view = frameOf(sceneOf(one), { camera, aspect: 1 });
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
    const f = stage.end(), order = f.draws.slice(0, f.drawCount).map((d) => [d.pass, d.matrixOffset]);
    expect(order).toEqual([[0, mid], [1, far], [1, mid], [1, near], [2, stage.identity]]);
  });
  it("refuses beyond its capacity instead of overwriting", () => {
    const stage = new Stage(sceneOf(one), { maxDraws: 1, maxMatrices: 1, paletteRows: 1, maxMaterials: 2 });
    stage.begin(new Float32Array(16), new Float32Array(16), [0, 0, 0]);
    stage.rigid(0, stage.matrix(), 0);
    expect(() => stage.rigid(0, 0, 0)).toThrow(RangeError);
    expect(() => stage.matrix()).toThrow(RangeError);
    stage.begin(new Float32Array(16), new Float32Array(16), [0, 0, 0]);
    expect(() => stage.rigid(0, stage.matrix(), 0)).not.toThrow();
  });
});

describe("skinned instances", () => {
  it("read their own palette rows: positions under a draw equal frameOf's and three's SkinnedMesh, wherever the rows sit", () => {
    const scene = sceneOf(rig), ref = frameOf(scene, { pose: "bent", camera, aspect: 1 }), oracle = threeWorld(rig, "bent").skinned[0]!;
    const skinned = scene.primitives.filter((p) => p.skin >= 0);
    expect(skinned.length).toBeGreaterThan(0);
    const stage = new Stage(scene, { maxDraws: 16, maxMatrices: 4, paletteRows: scene.jointCount * 3, maxMaterials: scene.materials.length });
    stage.begin(ref.view, ref.projection, [0, 0, 6]);
    const row = scene.jointCount * 2;
    stage.frame.palette.set(ref.palette.subarray(0, scene.jointCount * 16), row * 16);
    for (const p of skinned) {
      stage.skinned(p.index, row + scene.skins[p.skin]!.paletteOffset, p.materialIndex);
      const f = stage.end(), d = f.draws.slice(0, f.drawCount).find((x) => x.primitive === p.index)!;
      const mine = Array.from(posedPositions(stage.scene, f, p.index, d)), want = Array.from(posedPositions(scene, ref, p.index));
      for (let i = 0; i < p.vertexCount * 3; i++) expect(Math.abs(mine[i]! - want[i]!)).toBeLessThan(1e-12);
      if (p.mode === "triangles") for (let v = 0; v < p.vertexCount; v += 3) {
        const t = new Vector3();
        oracle.getVertexPosition(v, t);
        expect(t.distanceTo(new Vector3(mine[v * 3], mine[v * 3 + 1], mine[v * 3 + 2]))).toBeLessThan(2e-5);
      }
      stage.begin(ref.view, ref.projection, [0, 0, 6]);
    }
  });
});

describe("dynamic vertices", () => {
  it("writes into scene.vertices are seen by the next render", () => {
    const items: GeometryItem[] = [{ id: "d", mode: "triangles", positions: [-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0], indices: [0, 1, 2, 0, 2, 3], material: 0 }];
    const mats = [{ id: "m", baseColor: [1, 1, 1, 1], emissive: [0, 0, 0], metallic: 0, roughness: 1, unlit: true, doubleSided: true, blend: false }] as never;
    const scene = sceneOfGeometry(items, mats), stage = new Stage(scene, { maxDraws: 2, maxMatrices: 2, paletteRows: 1, maxMaterials: 1 }), ref = frameOf(sceneOf(doc([{ id: "q", mesh: "m", at: [0, 0, 0] }], [{ id: "m", primitives: [quad(0, 0, 0, 1, "r")] }], [material("r", [1, 1, 1, 1])])), { camera, aspect: 1 });
    const draw = (): number => {
      stage.begin(ref.view, ref.projection, [0, 0, 6]);
      stage.rigid(0, stage.identity, 0);
      return lit(pictureOf(stage.scene, stage.end()));
    };
    const before = draw();
    for (let v = 0; v < 4; v++) { stage.scene.vertices[v * 10]! *= 0.5; stage.scene.vertices[v * 10 + 1]! *= 0.5; }
    expect(draw()).toBeLessThan(before * 0.4);
  });
});
