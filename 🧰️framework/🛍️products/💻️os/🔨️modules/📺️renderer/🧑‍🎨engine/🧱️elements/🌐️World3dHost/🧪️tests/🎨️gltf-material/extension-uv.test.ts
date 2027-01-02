import { expect, test } from "vitest";
import { LoadingManager, Mesh, MeshPhysicalMaterial, Texture, type BufferGeometry } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import fixture from "./extension-uv.json";
import { cloneWorldGlbSurface, disposeWorldGlbSurface } from "../../🧩️glb-surface/🟦️.tsx";

(globalThis as { self?: unknown }).self ??= globalThis;
(globalThis as { ProgressEvent?: unknown }).ProgressEvent ??= class extends Event {};

test(fixture.name, async () => {
  const bytes = Buffer.from(Float32Array.from([...fixture.positions, ...fixture.uv]).buffer);
  const input = {
    asset: { version: "2.0" }, extensionsUsed: [fixture.extension],
    scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0, TEXCOORD_4: 1 }, material: 0 }] }],
    materials: [{ extensions: { KHR_materials_clearcoat: { clearcoatFactor: 1, clearcoatTexture: { index: 0, texCoord: fixture.texCoord } } } }],
    textures: [{ source: 0 }], images: [{ uri: "image.png" }],
    accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] }, { bufferView: 1, componentType: 5126, count: 3, type: "VEC2" }],
    bufferViews: [{ buffer: 0, byteLength: 36 }, { buffer: 0, byteOffset: 36, byteLength: 24 }],
    buffers: [{ byteLength: bytes.length, uri: `data:application/octet-stream;base64,${bytes.toString("base64")}` }],
  };
  const manager = new LoadingManager();
  manager.addHandler(/image\.png$/, { load: (_url: string, resolve: (texture: Texture) => void) => resolve(new Texture({ width: 1, height: 1 })) } as never);
  const gltf = await new GLTFLoader(manager).parseAsync(JSON.stringify(input), "");
  const oracle = gltf.scene.getObjectByProperty("isMesh", true) as Mesh<BufferGeometry, MeshPhysicalMaterial>;
  expect(oracle.material.clearcoatMap?.channel).toBe(fixture.texCoord);
  const copy = cloneWorldGlbSurface(gltf.scene, "neutral", { meshColor: "#808080", emissiveIntensity: 0, opacity: 1 });
  try {
    const mesh = copy.getObjectByProperty("isMesh", true) as Mesh<BufferGeometry, MeshPhysicalMaterial>;
    expect(mesh.material).not.toBe(oracle.material);
    expect(mesh.material.clearcoatMap).not.toBe(oracle.material.clearcoatMap);
    expect(mesh.material.clearcoatMap?.colorSpace).toBe(oracle.material.clearcoatMap?.colorSpace);
    expect(mesh.material.clearcoatMap?.channel).toBe(oracle.material.clearcoatMap?.channel);
    expect(oracle.geometry.getAttribute("texcoord_4")).toBeDefined();
    expect(mesh.geometry.getAttribute("uv4")).toBeDefined();
    expect(mesh.geometry.getAttribute("uv4")).toEqual(oracle.geometry.getAttribute("texcoord_4"));
    const shader = { vertexShader: "void main() {}", fragmentShader: "", uniforms: {} };
    mesh.material.onBeforeCompile(shader as never, {} as never);
    expect(shader.vertexShader).toContain("attribute vec2 uv4;");
  } finally { disposeWorldGlbSurface(copy); }
});
