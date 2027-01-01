import { expect, test } from "bun:test";
import { Document, NodeIO, TextureInfo } from "@gltf-transform/core";
import { PNG } from "pngjs";
import { Texture, Vector2, MirroredRepeatWrapping, RepeatWrapping } from "three";
import { meshSurfaceTexturesV1 } from "../🖼️texture-pixels.ts";
import { writeMeshPartsV1, type MeshPartV1 } from "../🟦️.ts";
import texturePng from "./png-texture.json";
import transparency from "./png-transparency.json";

test("paints an authored base colour texture in the exported PNG", async () => {
  const { width, height, pixels, vertices, uvs, indices, dominance } = texturePng;
  const imageBytes = PNG.sync.write({ width, height, data: Buffer.from(pixels) });
  const doc = new Document();
  const buffer = doc.createBuffer();
  const material = doc.createMaterial().setMetallicFactor(0)
    .setBaseColorTexture(doc.createTexture().setImage(imageBytes).setMimeType("image/png"));
  material.getBaseColorTextureInfo()!.setMagFilter(TextureInfo.MagFilter.NEAREST);
  const quad = doc.createPrimitive().setMaterial(material)
    .setAttribute("POSITION", doc.createAccessor().setBuffer(buffer).setType("VEC3").setArray(Float32Array.from(vertices)))
    .setAttribute("TEXCOORD_0", doc.createAccessor().setBuffer(buffer).setType("VEC2").setArray(Float32Array.from(uvs)))
    .setIndices(doc.createAccessor().setBuffer(buffer).setType("SCALAR").setArray(Uint16Array.from(indices)));
  doc.createScene().addChild(doc.createNode().setMesh(doc.createMesh().addPrimitive(quad)));
  const input = await new NodeIO().writeBinary(doc);
  const parts: MeshPartV1[] = [{ name: "textured", url: "textured-plane", translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }];
  let decoded = 0;
  const source = {
    signal: new AbortController().signal,
    progress() {},
    paint: { surface: "#808080", edge: "#1a1a1a" },
    read: async () => input,
    readTexturePixels: async (bytes: Uint8Array) => {
      decoded++;
      const image = PNG.sync.read(Buffer.from(bytes));
      expect([...image.data]).toEqual(pixels);
      return { width: image.width, height: image.height, rgba: new Uint8Array(image.data) };
    },
  };
  const file = await writeMeshPartsV1({ format: "png", parts }, source);
  const output = PNG.sync.read(Buffer.from(await file.arrayBuffer()));
  const found = [0, 0, 0];
  for (let at = 0; at < output.data.length; at += 4) {
    if (output.data[at + 3] !== 255) continue;
    for (let channel = 0; channel < 3; channel++) {
      const value = output.data[at + channel]!;
      if (value > 40 && value > 3 * output.data[at + (channel + 1) % 3]!
          && value > 3 * output.data[at + (channel + 2) % 3]!) found[channel]!++;
    }
  }
  for (const { maximumChannel, minimumPixels } of dominance) expect(found[maximumChannel]).toBeGreaterThan(minimumPixels);
  expect(decoded).toBe(1);
});


test("PNG texture sampling follows the viewport UV transform and wrap modes", async () => {
  const { width, height, pixels } = texturePng;
  const image = new Uint8Array(PNG.sync.write({ width, height, data: Buffer.from(pixels) }));
  const alphaImage = new Uint8Array(PNG.sync.write({ width, height, data: Buffer.from(pixels.map((value, index) => index === 3 ? 64 : value)) }));
  const document = {
    buffers: [{ byteLength: image.length }, { byteLength: alphaImage.length }],
    bufferViews: [{ buffer: 0, byteLength: image.length }, { buffer: 1, byteLength: alphaImage.length }],
    images: [{ bufferView: 0, mimeType: "image/png" }, { bufferView: 1, mimeType: "image/png" }],
    samplers: [{ wrapS: 33648, wrapT: 10497, magFilter: 9728 }],
    textures: [{ source: 0, sampler: 0 }, { source: 0 }, { source: 1, sampler: 0 }],
  };
  let imagesDecoded = 0;
  const bind = meshSurfaceTexturesV1(new AbortController().signal, async bytes => {
    imagesDecoded++;
    const png = PNG.sync.read(Buffer.from(bytes));
    return { width: png.width, height: png.height, rgba: new Uint8Array(png.data) };
  })({ document, buffers: [image, alphaImage] });
  const transform = { offset: [0.3, 0.55], scale: [1.7, 0.6], rotation: 0.46, texCoord: 1 };
  const nearest = (await bind({ pbrMetallicRoughness: { baseColorTexture: { index: 0, extensions: { KHR_texture_transform: transform } } } }))!;
  const expected = new Texture();
  expected.flipY = false;
  expected.offset.set(transform.offset[0]!, transform.offset[1]!);
  expected.repeat.set(transform.scale[0]!, transform.scale[1]!);
  expected.rotation = transform.rotation;
  expected.wrapS = MirroredRepeatWrapping;
  expected.wrapT = RepeatWrapping;
  expected.updateMatrix();
  expect(nearest.channel).toBe(1);
  const output = new Float32Array(3);
  for (const [u, v] of [[2.12, -0.7], [-1.17, 0.3], [0.23, 1.71]] as const) {
    const mapped = nearest.coordinate(u, v);
    const uv = expected.transformUv(new Vector2(u, v));
    const at = (Math.floor(uv.y * height) * width + Math.floor(uv.x * width)) * 4;
    expect(nearest.sample(...mapped, output)).toBe(true);
    expect([...output]).toEqual(pixels.slice(at, at + 3).map(byte => byte / 255));
  }
  const interpolated = (await bind({ pbrMetallicRoughness: { baseColorTexture: { index: 1 } } }))!;
  expect(interpolated.sample(0.5, 0.5, output)).toBe(true);
  expect([...output]).toEqual([0.5, 0.5, 0.25]);
  expect(imagesDecoded).toBe(1);
  const mask = (await bind({ alphaMode: "MASK", pbrMetallicRoughness: { baseColorTexture: { index: 2 } } }))!;
  expect(mask.sample(0.25, 0.25, output)).toBe(false);
  expect(mask.sample(0.75, 0.25, output)).toBe(true);
  expect(imagesDecoded).toBe(2);
});

test("cancelled PNG texture decode closes a late native bitmap", async () => {
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, "createImageBitmap");
  const started = Promise.withResolvers<void>();
  const bitmap = Promise.withResolvers<{ width: number; height: number; close: () => void }>();
  Object.defineProperty(globalThis, "createImageBitmap", { configurable: true, value: () => {
    started.resolve();
    return bitmap.promise;
  } });
  const cancelled = new AbortController();
  const reason = new Error("cancel textured PNG");
  const { width, height, pixels } = texturePng;
  const png = new Uint8Array(PNG.sync.write({ width, height, data: Buffer.from(pixels) }));
  const document = {
    buffers: [{ byteLength: png.length }], bufferViews: [{ buffer: 0, byteLength: png.length }],
    images: [{ bufferView: 0, mimeType: "image/png" }], textures: [{ source: 0 }],
  };
  let closes = 0;
  try {
    const decode = meshSurfaceTexturesV1(cancelled.signal)({ document, buffers: [png] })({
      pbrMetallicRoughness: { baseColorTexture: { index: 0 } },
    }).then(() => undefined, error => error);
    expect(await Promise.race([started.promise.then(() => "decode pending"), decode])).toBe("decode pending");
    cancelled.abort(reason);
    expect(await Promise.race([decode, new Promise(resolve => setTimeout(() => resolve("decode pending"), 0))])).toBe(reason);
    bitmap.resolve({ width, height, close: () => { closes++; } });
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(closes).toBe(1);
  } finally {
    if (descriptor) Object.defineProperty(globalThis, "createImageBitmap", descriptor);
    else Reflect.deleteProperty(globalThis, "createImageBitmap");
  }
});


test("PNG preserves layered transparency and opaque occlusion", async () => {
  const fixtures = new Map<string, Uint8Array>();
  const { vertices, uvs, indices } = texturePng;
  for (const [name, { color, textureAlpha }] of Object.entries({
    front: transparency.front, back: transparency.back, opaque: transparency.opaque,
  })) {
    const doc = new Document(), buffer = doc.createBuffer();
    const material = doc.createMaterial().setMetallicFactor(0)
      .setBaseColorFactor(color as [number, number, number, number]).setAlphaMode(name === "opaque" ? "OPAQUE" : "BLEND");
    if (textureAlpha !== 255) {
      const image = PNG.sync.write({ width: 1, height: 1, data: Buffer.from([255, 255, 255, textureAlpha]) });
      material.setBaseColorTexture(doc.createTexture().setImage(image).setMimeType("image/png"));
    }
    const quad = doc.createPrimitive().setMaterial(material)
      .setAttribute("POSITION", doc.createAccessor().setBuffer(buffer).setType("VEC3").setArray(Float32Array.from(vertices)))
      .setAttribute("TEXCOORD_0", doc.createAccessor().setBuffer(buffer).setType("VEC2").setArray(Float32Array.from(uvs)))
      .setIndices(doc.createAccessor().setBuffer(buffer).setType("SCALAR").setArray(Uint16Array.from(indices)));
    doc.createScene().addChild(doc.createNode().setMesh(doc.createMesh().addPrimitive(quad)));
    fixtures.set(name, await new NodeIO().writeBinary(doc));
  }
  async function render(...names: ("front" | "back" | "opaque")[]) {
    const parts: MeshPartV1[] = names.map(name => ({
      name, url: name, translation: transparency.view.map(axis => axis * transparency[name].depth) as [number, number, number],
      rotation: [0, 0, 0, 1], scale: [1, 1, 1],
    }));
    const file = await writeMeshPartsV1({ format: "png", parts }, {
      signal: new AbortController().signal,
      progress() {},
      paint: { surface: "#808080", edge: "#1a1a1a" },
      read: async url => fixtures.get(url)!,
      readTexturePixels: async bytes => {
        const { width, height, data } = PNG.sync.read(Buffer.from(bytes));
        return { width, height, rgba: new Uint8Array(data) };
      },
    });
    const output = PNG.sync.read(Buffer.from(await file.arrayBuffer()));
    const center = 4 * (Math.floor(output.height / 2) * output.width + Math.floor(output.width / 2));
    return [...output.data.subarray(center, center + 4)];
  }
  const frontOpacity = transparency.front.color[3]! * transparency.front.textureAlpha / 255;
  const backOpacity = transparency.back.color[3]!;
  const front = await render("front");
  expect(front[3]).toBe(Math.round(255 * frontOpacity));
  const pair = await render("front", "back");
  expect(pair[3]).toBe(Math.round(255 * (frontOpacity + backOpacity * (1 - frontOpacity))));
  expect(pair[0]).toBeGreaterThan(0);
  expect(pair[2]).toBeGreaterThan(pair[0]!);
  expect(await render("back", "front")).toEqual(pair);
  const solid = await render("back", "opaque", "front");
  expect(solid[0]).toBeGreaterThan(0);
  expect(solid[1]).toBeGreaterThan(solid[0]!);
  expect(solid[2]).toBe(0);
  expect(solid[3]).toBe(255);
}, 30_000);

test("PNG cancels while a large opaque face is still being painted", async () => {
  const { vertices, indices } = texturePng;
  const doc = new Document(), buffer = doc.createBuffer();
  const quad = doc.createPrimitive()
    .setAttribute("POSITION", doc.createAccessor().setBuffer(buffer).setType("VEC3").setArray(Float32Array.from(vertices)))
    .setIndices(doc.createAccessor().setBuffer(buffer).setType("SCALAR").setArray(Uint16Array.from(indices)));
  doc.createScene().addChild(doc.createNode().setMesh(doc.createMesh().addPrimitive(quad)));
  const input = await new NodeIO().writeBinary(doc);
  const controller = new AbortController(), reason = Error("cancel during opaque raster");
  const part: MeshPartV1 = { name: "opaque", url: "opaque", translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] };
  const now = Object.getOwnPropertyDescriptor(performance, "now");
  let time = 0;
  Object.defineProperty(performance, "now", { configurable: true, value: () => (time += 20) });
  try {
    await expect(writeMeshPartsV1({ format: "png", parts: [part] }, {
      signal: controller.signal,
      progress(done, total) {
        if (done / total > 0.6 && done / total < 0.85) controller.abort(reason);
      },
      paint: { surface: "#808080", edge: "#1a1a1a" },
      read: async () => input,
    })).rejects.toBe(reason);
  } finally {
    if (now) Object.defineProperty(performance, "now", now);
    else Reflect.deleteProperty(performance, "now");
  }
});
