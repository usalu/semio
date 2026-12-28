/** 🧶️ Normal-map direction and flat shading as GLTFLoader reads the same primitive, and material faults that keep geometry. */
import { expect, test } from "bun:test";
import { type BufferGeometry, type Mesh, type MeshPhysicalMaterial } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { buildMeshVisuals, disposeMeshVisuals } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";

(globalThis as any).self ??= globalThis;
(globalThis as any).ProgressEvent ??= class extends Event {};

const positions = [0, 0, 0, 1, 0, 0, 0, 1, 0];
const typed = () => ({ positions: new Float32Array(positions), normals: [], indices: new Uint32Array([0, 1, 2]) }) as never;
const extensions = { KHR_materials_clearcoat: { clearcoatFactor: 1 }, KHR_materials_ior: { ior: 0 } };

async function oracle() {
  const bytes = Buffer.from(Float32Array.from(positions).buffer);
  const json = {
    asset: { version: "2.0" },
    extensionsUsed: Object.keys(extensions),
    scene: 0,
    scenes: [{ nodes: [0] }],
    nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 }, material: 0 }] }],
    materials: [{ extensions }],
    accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] }],
    bufferViews: [{ buffer: 0, byteLength: bytes.length }],
    buffers: [{ byteLength: bytes.length, uri: `data:application/octet-stream;base64,${bytes.toString("base64")}` }],
  };
  const gltf = await new GLTFLoader().parseAsync(JSON.stringify(json), "");
  return (gltf.scene.getObjectByProperty("isMesh", true) as Mesh<BufferGeometry, MeshPhysicalMaterial>).material;
}

test("without tangents and normals the material matches GLTFLoader's", async () => {
  const expected = await oracle();
  const visuals = buildMeshVisuals({ id: "mesh-0-0", data: typed(), material: { clearcoat: 1, ior: 0 } });
  const actual = visuals.appearance!.materials[0] as unknown as MeshPhysicalMaterial;
  expect(actual.normalScale.toArray()).toEqual(expected.normalScale.toArray());
  expect(actual.clearcoatNormalScale.toArray()).toEqual(expected.clearcoatNormalScale.toArray());
  expect(actual.flatShading).toBe(expected.flatShading);
  const reflectance = (ior: number) => ((ior - 1) / (ior + 1)) ** 2;
  expect(reflectance(actual.ior)).toBeCloseTo(reflectance(expected.ior), 2);
  disposeMeshVisuals(visuals);
});

test("values outside their domain are clamped and the geometry stays", () => {
  const visuals = buildMeshVisuals({ id: "mesh-0-0", data: typed(), material: { specular: 1.2, ior: 0.5, baseColor: [2, -1, 0.5, 1], metallic: Number.NaN, alphaMode: "SOMETIMES" } });
  const material = visuals.appearance!.materials[0] as unknown as MeshPhysicalMaterial;
  expect([material.specularIntensity, material.ior, material.color.toArray(), material.metalness, material.transparent]).toEqual([1, 1, [1, 0, 0.5], 1, false]);
  disposeMeshVisuals(visuals);
});

test("a missing picture or an unusable material names a fault and still draws", () => {
  for (const record of [{ material: { baseColorTexture: "image-9" } }, { materials: { a: {} }, data: { positions, normals: positions, indices: [0, 1, 2], attributes: { material: { domain: "face", semantic: "material", interpolation: "constant", values: ["b"] } } } }]) {
    const visuals = buildMeshVisuals({ id: "mesh-0-0", data: typed(), ...record } as never);
    expect(visuals.geometry).not.toBeNull();
    expect(visuals.fault ?? visuals.appearance?.fault).toBeDefined();
    disposeMeshVisuals(visuals);
  }
});
