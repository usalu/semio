import { expect, test } from "bun:test";
import { LoadingManager, Mesh, MeshStandardMaterial, Texture, Vector2 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { buildMeshVisuals, disposeMeshVisuals } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { createWorldImageStore } from "../../🎨️mesh-render/🖼️image-store/🟦️.ts";
import fixture from "./mixed-transform.json";

(globalThis as any).self ??= globalThis;
(globalThis as any).ProgressEvent ??= class extends Event {};

test("mixed texture slots retain independent transforms and UV selections", async () => {
  const positions = [0,0,0,1,0,0,0,1,0];
  const uv = [0,0,1,0,0,1];
  const bytes = Buffer.from(Float32Array.from([...positions,...uv,...uv]).buffer);
  const info = (source: object) => ({ index: 0, ...source });
  const gltf = { asset: { version: "2.0" }, extensionsUsed: ["KHR_texture_transform"], scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }], meshes: [{ primitives: [{ attributes: { POSITION: 0, TEXCOORD_0: 1, TEXCOORD_1: 2 }, material: 0 }] }], materials: [{ pbrMetallicRoughness: { baseColorTexture: info(fixture.base), metallicRoughnessTexture: info(fixture.metal) }, normalTexture: info(fixture.normal) }], textures: [{ source: 0 }], images: [{ uri: "sample.png" }], accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0,0,0], max: [1,1,0] }, { bufferView: 1, componentType: 5126, count: 3, type: "VEC2" }, { bufferView: 2, componentType: 5126, count: 3, type: "VEC2" }], bufferViews: [{ buffer: 0, byteOffset: 0, byteLength: 36 }, { buffer: 0, byteOffset: 36, byteLength: 24 }, { buffer: 0, byteOffset: 60, byteLength: 24 }], buffers: [{ byteLength: bytes.length, uri: `data:application/octet-stream;base64,${bytes.toString("base64")}` }] };
  const manager = new LoadingManager();
  manager.addHandler(/sample\.png$/, { load: (_url: string, resolve: (texture: Texture) => void) => resolve(new Texture({ width: 1, height: 1 })) } as never);
  const oracle = await new GLTFLoader(manager).parseAsync(JSON.stringify(gltf), "");
  const expected = (oracle.scene.getObjectByProperty("isMesh", true) as Mesh).material as MeshStandardMaterial;
  const store = createWorldImageStore(async () => ({ width: 1, height: 1 } as never), sweep => sweep());
  const data = { positions, indices: [0,1,2], uvs: uv, uvSets: [uv] };
  const material = { baseColorTexture: "image", metallicRoughnessTexture: "image", normalTexture: "image", textureCoordinates: { baseColorTexture: 1, metallicRoughnessTexture: 0, normalTexture: 1 }, textureTransforms: { baseColorTexture: fixture.base.extensions.KHR_texture_transform, metallicRoughnessTexture: fixture.metal.extensions.KHR_texture_transform } };
  const visuals = buildMeshVisuals({ id: "mesh", data, material }, new Map([["image", { key: "image", mime: "image/png", base64: "AAAA" }]]), undefined, store);
  try {
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(visuals.appearance!.fault).toBeUndefined();
    const actual = visuals.appearance!.materials[0] as MeshStandardMaterial;
    for (const role of ["map", "metalnessMap", "roughnessMap", "normalMap"] as const) {
      const a = actual[role]!, b = expected[role]!;
      expect(a.channel).toBe(b.channel);
      a.updateMatrix(); b.updateMatrix();
      for (const point of [[0,0], [0.2,0.7], [1,1]]) {
        const x = new Vector2(...point as [number,number]).applyMatrix3(a.matrix);
        const y = new Vector2(...point as [number,number]).applyMatrix3(b.matrix);
        expect(x.distanceTo(y)).toBeLessThan(1e-10);
      }
    }
  } finally { disposeMeshVisuals(visuals); }
});
