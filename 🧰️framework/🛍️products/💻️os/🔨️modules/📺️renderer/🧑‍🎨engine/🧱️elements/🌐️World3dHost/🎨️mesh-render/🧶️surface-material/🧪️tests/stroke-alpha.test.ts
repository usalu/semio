import { expect, test } from "bun:test";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { buildMeshVisuals, disposeMeshVisuals } from "../../🔺️mesh-geometry-and-appearance/🟦️.ts";
import fixture from "./stroke-alpha.json";

(globalThis as any).self ??= globalThis;
(globalThis as any).ProgressEvent ??= class extends Event {};

for (const row of fixture) test(row.name, async () => {
  const bytes = Buffer.from(Float32Array.from([0, 0, 0, 1, 0, 0]).buffer);
  const gltf = { asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }], meshes: [{ primitives: [{ attributes: { POSITION: 0 }, mode: row.mode, material: 0 }] }], materials: [{ pbrMetallicRoughness: { baseColorFactor: [1, 1, 1, row.alpha] }, alphaMode: row.alphaMode, ...(row.cutoff === undefined ? {} : { alphaCutoff: row.cutoff }) }], accessors: [{ bufferView: 0, componentType: 5126, count: 2, type: "VEC3", min: [0, 0, 0], max: [1, 0, 0] }], bufferViews: [{ buffer: 0, byteLength: bytes.length }], buffers: [{ byteLength: bytes.length, uri: `data:application/octet-stream;base64,${bytes.toString("base64")}` }] };
  const oracle = await new GLTFLoader().parseAsync(JSON.stringify(gltf), "");
  const object = oracle.scene.children[0] as unknown as { material: { opacity: number; alphaTest: number; transparent: boolean; depthWrite: boolean } };
  const visuals = buildMeshVisuals({ id: "sample", material: { baseColor: [1, 1, 1, row.alpha], alphaMode: row.alphaMode, alphaCutoff: row.cutoff }, data: { positions: [0, 0, 0, 1, 0, 0], indices: [0, 1], mode: row.mode === 0 ? "points" : "lines" } } as never);
  try {
    const actual = visuals.appearance!.materials[0]!;
    expect([actual.opacity, actual.alphaTest, actual.transparent, actual.depthWrite]).toEqual([object.material.opacity, object.material.alphaTest, object.material.transparent, object.material.depthWrite]);
  } finally { disposeMeshVisuals(visuals); }
});
