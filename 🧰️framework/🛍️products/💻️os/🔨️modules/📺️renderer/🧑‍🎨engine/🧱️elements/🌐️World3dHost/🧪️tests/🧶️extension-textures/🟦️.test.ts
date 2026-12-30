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


test("optional image fallback waits for the preferred decode and preserves texture settings", async () => {
  const fixture = (await import("./🧫️fallback.json")).default;
  const sharp = (await import("sharp")).default;
  for (const row of fixture.cases) {
    const values: Record<string, string> = { png: fixture.png, webp: fixture.webp, corruptWebp: fixture.corruptWebp };
    const primary = values[row.primary]!;
    const fallback = row.fallback ? values[row.fallback]! : undefined;
    const decode = async (bytes: Uint8Array, mime: string) => {
      const { data: pixels, info } = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      return { width: info.width, height: info.height, pixels, mime } as never;
    };
    const store = createWorldImageStore(decode);
    const images = new Map([["preferred", { mime: "image/webp", base64: primary, key: row.primary }], ...(fallback ? [["core", { mime: "image/png", base64: fallback, key: "png" }] as const] : [])]);
    const material = { baseColorTexture: "preferred", textureFallbacks: row.fallback ? { baseColorTexture: "core" } : {}, textureCoordinates: { baseColorTexture: 1 }, textureTransforms: { baseColorTexture: { scale: [2, 3] } } };
    const visuals = buildMeshVisuals({ id: "mesh", data, material }, images, undefined, store);
    for (let turn = 0; turn < 100 && visuals.appearance!.pending; turn++) await Bun.sleep(5);
    const map = (visuals.appearance!.materials[0] as unknown as MeshPhysicalMaterial).map;
    expect(visuals.appearance!.pending).toBe(0);
    if (row.expected) {
      const expected = await decode(Buffer.from(values[row.expected]!, "base64"), row.expected === "png" ? "image/png" : "image/webp") as any;
      expect((map?.image as any)?.pixels).toEqual(expected.pixels);
      expect([map?.channel, map?.repeat.toArray(), visuals.appearance!.fault]).toEqual([1, [2, 3], undefined]);
    } else {
      expect(map).toBeNull();
      expect(visuals.appearance!.fault).toBeDefined();
    }
    disposeMeshVisuals(visuals);
  }
});


test("fallback slot contract accepts scene references and rejects invalid members", async () => {
  const Ajv = (await import("ajv")).default;
  const schema = (await import("../../🎨️mesh-render/🧶️surface-material/🧬️texture-fallbacks.json")).default;
  const validate = new Ajv().compile(schema);
  expect(validate({ baseColorTexture: "image-0" })).toBe(true);
  expect(validate({ baseColorTexture: "" })).toBe(false);
  expect(validate({ unknownTexture: "image-0" })).toBe(false);
});


test("retiring an appearance before a failed decode never starts its fallback", async () => {
  let reject!: (error: Error) => void;
  const calls: string[] = [];
  const decoder = (_bytes: Uint8Array, mime: string) => { calls.push(mime); return new Promise<never>((_resolve, fail) => { reject = fail; }); };
  const store = createWorldImageStore(decoder, sweep => sweep());
  const images = new Map([["preferred", { mime: "image/webp", base64: "AAAA", key: "preferred" }], ["core", { mime: "image/png", base64: "AAAA", key: "core" }]]);
  const visuals = buildMeshVisuals({ id: "mesh", data, material: { baseColorTexture: "preferred", textureFallbacks: { baseColorTexture: "core" } } }, images, undefined, store);
  disposeMeshVisuals(visuals);
  reject(new Error("unreadable"));
  await Bun.sleep(1);
  expect(calls).toEqual(["image/webp"]);
  expect(store.size).toBe(0);
});
