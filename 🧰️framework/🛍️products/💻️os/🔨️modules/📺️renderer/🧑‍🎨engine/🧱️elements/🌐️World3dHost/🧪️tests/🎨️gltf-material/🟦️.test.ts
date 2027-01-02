/** 🎨️ Unauthored glTF surfaces take the theme surface and lent metal light is withdrawn, with materials as three's GLTFLoader reads them. */
import { expect, test } from "bun:test";
import { type Mesh, MeshStandardMaterial, Texture } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { lightWorldMetalsV1, worldGltfMaterialUnauthoredV1, worldMetalMaterialsV1, worldNeutralGltfMaterialV1 } from "../../🧩️glb-surface/🎨️material/🟦️.ts";
import { cloneWorldGlbSurface, disposeWorldGlbSurface, markWorldGlbOpaqueAlpha } from "../../🧩️glb-surface/🟦️.tsx";
import alphaModes from "../🧫️fixtures/🌫️gltf-alpha-mode.json";
import { worldHasMaskAlpha, worldHasUniformOpaqueFade } from "../../🎨️mesh-render/🌫️instance-opacity/opaque-alpha.ts";
import opacityCases from "../🧫️fixtures/🌫️instance-opacity.json";
import { worldInstanceOpacityV1, applyWorldMaterialOpacityV1 } from "../../🎨️mesh-render/🌫️instance-opacity/🟦️.ts";
import fixture from "../🧫️fixtures/🎨️gltf-material.json";

(globalThis as any).self ??= globalThis;
(globalThis as any).ProgressEvent ??= class extends Event {};

async function read(material?: object, vertexColors = false) {
  const bytes = Buffer.from(Float32Array.from([0, 0, 0, 1, 0, 0, 0, 1, 0]).buffer);
  const json = {
    asset: { version: "2.0" },
    scene: 0,
    scenes: [{ nodes: [0] }],
    nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0, ...(vertexColors ? { COLOR_0: 0 } : {}) }, ...(material ? { material: 0 } : {}) }] }],
    ...(material ? { materials: [material] } : {}),
    accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] }],
    bufferViews: [{ buffer: 0, byteLength: bytes.length }],
    buffers: [{ byteLength: bytes.length, uri: `data:application/octet-stream;base64,${bytes.toString("base64")}` }],
  };
  const gltf = await new GLTFLoader().parseAsync(JSON.stringify(json), "");
  markWorldGlbOpaqueAlpha(gltf);
  return { scene: gltf.scene, material: (gltf.scene.getObjectByProperty("isMesh", true) as Mesh).material as MeshStandardMaterial };
}

for (const entry of fixture.cases) {
  test(entry.name, async () => {
    const { scene, material } = await read(entry.material, "vertexColors" in entry);
    expect(worldGltfMaterialUnauthoredV1(material)).toBe(entry.unauthored);
    expect(worldMetalMaterialsV1(scene).length).toBe(entry.metal ? 1 : 0);
  });
}

test("the stand-in is a matte surface in the theme paint", async () => {
  const { material } = await read(fixture.cases[0]!.material);
  const neutral = worldNeutralGltfMaterialV1(material, { meshColor: "#808080", emissive: "#000000", emissiveIntensity: 0, opacity: 1 });
  expect([neutral.color.getHexString(), neutral.metalness, neutral.roughness, neutral.transparent]).toEqual(["808080", 0, 1, false]);
});

test("a world with an environment keeps authored environment maps and takes none of its own", async () => {
  const { scene } = await read(fixture.cases[4]!.material);
  const metals = worldMetalMaterialsV1(scene);
  const own = new Texture();
  metals[0]!.envMap = own;
  lightWorldMetalsV1(metals, new Texture(), undefined as never);
  expect(metals[0]!.envMap).toBe(own);
});

test("a primitive without normals is shaded flat in every paint", async () => {
  const { scene } = await read(fixture.cases[0]!.material);
  for (const revision of ["neutral", "selected", "hovered"] as const) {
    const surface = cloneWorldGlbSurface(scene, revision, { meshColor: "#808080", emissiveIntensity: 0, opacity: 1 });
    expect((surface.getObjectByProperty("isMesh", true) as Mesh<never, MeshStandardMaterial>).material.flatShading).toBe(true);
    disposeWorldGlbSurface(surface);
  }
});

for (const entry of opacityCases) test(`instance alpha ${entry.instance} ${entry.shading}`, () => {
  const material = new MeshStandardMaterial({ opacity: entry.authored, transparent: entry.authored < 1 });
  const opacity = worldInstanceOpacityV1(entry.instance) * entry.shading * entry.style;
  applyWorldMaterialOpacityV1(material, opacity);
  expect(material.opacity).toBeCloseTo(entry.result); expect(material.transparent).toBe(entry.result < 1);
  if (opacity < 1) expect(material.depthWrite).toBe(false);
});

test("GLB authored alpha multiplies once under neutral and selected paint", async () => {
  const {scene}=await read({pbrMetallicRoughness:{baseColorFactor:[0.3,0.4,0.5,0.6]},alphaMode:"BLEND"});
  for (const style of ["neutral","selected"] as const) {
    const copy=cloneWorldGlbSurface(scene,style,{meshColor:"#808080",emissiveIntensity:0,opacity:0.35});
    const material=(copy.getObjectByProperty("isMesh",true) as Mesh<never,MeshStandardMaterial>).material;
    expect(material.opacity).toBeCloseTo(0.21); expect(material.transparent).toBe(true); expect(material.depthWrite).toBe(false);
    disposeWorldGlbSurface(copy);
  }
});

test("unpainted GLB uses instance alpha exactly once", async () => {
  const {scene}=await read();
  for (const style of ["neutral","selected"] as const) {
    const copy=cloneWorldGlbSurface(scene,style,{meshColor:"#808080",emissiveIntensity:0,opacity:0.35});
    const material=(copy.getObjectByProperty("isMesh",true) as Mesh<never,MeshStandardMaterial>).material;
    expect(material.opacity).toBeCloseTo(0.35); expect(material.transparent).toBe(true); expect(material.depthWrite).toBe(false);
    disposeWorldGlbSurface(copy);
  }
});

for (const entry of alphaModes) test(`loader alpha provenance: ${entry.name}`, async () => {
  const {scene, material: source} = await read(entry.material);
  const copy = cloneWorldGlbSurface(scene, "neutral", {meshColor:"#808080", emissiveIntensity:0, opacity:0.35});
  const material = (copy.getObjectByProperty("isMesh", true) as Mesh<never, MeshStandardMaterial>).material;
  const mask = "alphaMode" in entry.material && entry.material.alphaMode === "MASK";
  expect(worldHasUniformOpaqueFade(material)).toBe(entry.opaque || (mask && source.alphaTest === 0));
  expect(worldHasMaskAlpha(source)).toBe(mask);
  expect(worldHasMaskAlpha(material)).toBe(mask);
  expect(material.customProgramCacheKey().includes("world-mask-alpha-fade")).toBe(mask);
  expect(material.alphaTest).toBe(source.alphaTest);
  expect(material.transparent).toBe(true);
  expect(material.opacity).toBeCloseTo(entry.opaque || mask ? 0.35 : 0.35 * entry.material.pbrMetallicRoughness.baseColorFactor[3]!);
  if (mask) {
    const shader = { uniforms: {}, vertexShader: "", fragmentShader: "#include <map_fragment>\n#include <alphatest_fragment>" };
    material.onBeforeCompile(shader as never, {} as never);
    expect((shader.uniforms as Record<string, {value: number}>).worldMaskAuthoredOpacity?.value).toBeCloseTo(source.opacity);
  }
  disposeWorldGlbSurface(copy);
});
