import { expect, test } from "bun:test";
import sharp from "sharp";
import { ClampToEdgeWrapping, type MeshStandardMaterial } from "three";
import { buildMeshVisuals, disposeMeshVisuals, worldMeshImageSignature } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { createWorldImageStore } from "../../🎨️mesh-render/🖼️image-store/🟦️.ts";
import fixture from "./progressive-fallback.json";
import pictures from "./🧫️fallback.json";

test(fixture.name, async () => {
  const decode = async (bytes: Uint8Array) => {
    const { data: pixels, info } = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    return { width: info.width, height: info.height, pixels } as never;
  };
  const expected = async (base64: string) => (await decode(Buffer.from(base64, "base64")) as { pixels: Uint8Array }).pixels;
  const store = createWorldImageStore(decode, sweep => sweep());
  const images = new Map([[fixture.fallback, { mime: "image/png", base64: pictures.png, key: "png" }]]);
  const data = { positions: [0,0,0,1,0,0,0,1,0], normals: [0,0,1,0,0,1,0,0,1], indices: [0,1,2], uvs: [0,0,1,0,0,1], uvSets: [[0,0,1,0,0,1]] };
  const material = { baseColorTexture: fixture.preferred, textureFallbacks: { baseColorTexture: fixture.fallback }, textureCoordinates: { baseColorTexture: fixture.uvSet }, textureTransforms: { baseColorTexture: { scale: fixture.scale } }, textureSamplers: { baseColorTexture: { wrapS: fixture.wrapS } } };
  const record = { id: "mesh", data, material };
  const before = worldMeshImageSignature(record, images);
  const first = buildMeshVisuals(record, images, undefined, store);
  let second: typeof first | undefined;
  try {
    for (let turn = 0; turn < 100 && first.appearance!.pending; turn++) await Bun.sleep(5);
    const fallback = (first.appearance!.materials[0] as MeshStandardMaterial).map;
    expect(first.appearance!.fault).toBeUndefined();
    expect((fallback?.image as { pixels: Uint8Array })?.pixels).toEqual(await expected(pictures.png));
    expect(fallback?.channel).toBe(fixture.uvSet);
    expect(fallback?.repeat.toArray()).toEqual(fixture.scale);
    expect(fallback?.wrapS).toBe(ClampToEdgeWrapping);
    images.set(fixture.preferred, { mime: "image/webp", base64: pictures.webp, key: "webp" });
    expect(worldMeshImageSignature(record, images)).not.toBe(before);
    second = buildMeshVisuals(record, images, first, store);
    for (let turn = 0; turn < 100 && second.appearance!.pending; turn++) await Bun.sleep(5);
    expect(second.geometry).toBe(first.geometry);
    expect(second.appearance!.fault).toBeUndefined();
    expect(((second.appearance!.materials[0] as MeshStandardMaterial).map?.image as { pixels: Uint8Array })?.pixels).toEqual(await expected(pictures.webp));
  } finally { disposeMeshVisuals(first); if (second) disposeMeshVisuals(second); }
});
