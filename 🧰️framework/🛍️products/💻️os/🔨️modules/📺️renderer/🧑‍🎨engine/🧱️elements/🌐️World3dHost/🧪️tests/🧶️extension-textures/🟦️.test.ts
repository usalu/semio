/** 🧶️ The extension texture members and coefficients, their colour spaces, UV sets and transforms, and unknown members. */
import { expect, test } from "bun:test";
import { NoColorSpace, SRGBColorSpace, type MeshPhysicalMaterial, type Texture } from "three";
import { buildMeshVisuals, disposeMeshVisuals } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { createWorldImageStore } from "../../🎨️mesh-render/🖼️image-store/🟦️.ts";
import { WORLD_EXTENSION_TEXTURE_SLOTS, WORLD_TEXTURE_ROLES, worldSurfaceMaterial } from "../../🎨️mesh-render/🧶️surface-material/🟦️.ts";

const data = { positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], normals: [0, 0, 1, 0, 0, 1, 0, 0, 1], indices: [0, 1, 2], uvs: [0, 0, 1, 0, 0, 1], uvSets: [[0, 0, 1, 0, 0, 1]] };
const store = createWorldImageStore(() => Promise.resolve({ width: 1, height: 1 } as never));
const images = new Map([["image-0", { mime: "image/png", base64: "AAAA", key: "a" }]]);
const draw = async (material: Record<string, unknown>) => {
  const visuals = buildMeshVisuals({ id: "mesh-0-0", data, material }, images, undefined, store);
  await Bun.sleep(1);
  return visuals;
};

test("every extension member binds its map in the specified colour space", async () => {
  for (const slot of WORLD_EXTENSION_TEXTURE_SLOTS) {
    const visuals = await draw({ [slot]: "image-0", textureCoordinates: { [slot]: 1 }, textureTransforms: { [slot]: { scale: [2, 3] } } });
    const material = visuals.appearance!.materials[0] as unknown as MeshPhysicalMaterial & Record<string, Texture>;
    const [[role], srgb] = WORLD_TEXTURE_ROLES[slot];
    expect(material.isMeshPhysicalMaterial).toBe(true);
    expect([material[role!]!.colorSpace, material[role!]!.channel, material[role!]!.repeat.toArray()]).toEqual([srgb ? SRGBColorSpace : NoColorSpace, 1, [2, 3]]);
    disposeMeshVisuals(visuals);
  }
});

test("the three coefficients and their defaults", () => {
  const plain = worldSurfaceMaterial("a", { clearcoat: 1 }, false) as unknown as MeshPhysicalMaterial;
  expect([plain.clearcoatNormalScale.toArray(), plain.iridescenceThicknessRange]).toEqual([[1, 1], [100, 400]]);
  const set = worldSurfaceMaterial("b", { clearcoat: 1, clearcoatNormalScale: 0.5, iridescenceThicknessMinimum: 10, iridescenceThicknessMaximum: 20 }, false) as unknown as MeshPhysicalMaterial;
  expect([set.clearcoatNormalScale.toArray(), set.iridescenceThicknessRange]).toEqual([[0.5, 0.5], [10, 20]]);
});

test("unknown members and unusable extension maps never lose the material", async () => {
  const visuals = await draw({ baseColor: [1, 0, 0, 1], futureTexture: "image-9", textureCoordinates: { futureTexture: 1 }, textureSamplers: { baseColorTexture: { anisotropy: 4 } }, baseColorTexture: "image-0", sheenColorTexture: "image-9", specularTexture: "image-0", textureTransforms: {} });
  expect([visuals.fault, visuals.appearance!.materials.length]).toEqual([undefined, 1]);
  disposeMeshVisuals(visuals);
});

test("no more maps than the texture units allow", async () => {
  const visuals = await draw(Object.fromEntries(Object.keys(WORLD_TEXTURE_ROLES).map((slot) => [slot, "image-0"])));
  const material = visuals.appearance!.materials[0] as unknown as Record<string, unknown>;
  const bound = Object.values(WORLD_TEXTURE_ROLES).flatMap(([roles]) => roles).filter((role) => material[role]);
  expect(bound.length).toBe(13);
  disposeMeshVisuals(visuals);
});
