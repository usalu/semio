import assert from "node:assert/strict";
import { validateBytes } from "gltf-validator";
import sharp from "sharp";
import { fixtureGlb } from "./glb-fixture.mjs";

export type OptionalWebpInput = {
  name: string;
  bytes: Buffer;
  dominant: "red" | "green";
  core: Buffer;
  preferred: Buffer;
  corrupt: boolean;
};

const pad4 = (bytes: Uint8Array) => Buffer.concat([bytes, Buffer.alloc((4 - bytes.length % 4) % 4)]);

async function largeCorePng(): Promise<Buffer> {
  const width = 320;
  const height = 256;
  const raw = Buffer.alloc(width * height * 3);
  let seed = 0x6a09e667;
  for (let at = 0; at < raw.length; at++) {
    seed ^= seed << 13;
    seed ^= seed >>> 17;
    seed ^= seed << 5;
    raw[at] = seed & 255;
  }
  for (let y = height / 2 - 40; y < height / 2 + 40; y++) {
    for (let x = width / 2 - 50; x < width / 2 + 50; x++) {
      raw.set([0, 255, 0], (y * width + x) * 3);
    }
  }
  const png = await sharp(raw, { raw: { width, height, channels: 3 } }).png().toBuffer();
  assert.ok(png.toString("base64").length > 2 * 128 * 1024);
  assert.deepEqual(await sharp(png).removeAlpha().raw().toBuffer(), raw);
  return png;
}

export async function optionalWebpInputs(): Promise<OptionalWebpInput[]> {
  const smallCore = await sharp({ create: { width: 4, height: 4, channels: 3, background: "#00ff00" } }).png().toBuffer();
  const red = await sharp({ create: { width: 4, height: 4, channels: 3, background: "#ff0000" } }).webp({ lossless: true }).toBuffer();
  const broken = Buffer.from(red.subarray(0, 20));
  assert.equal(broken.subarray(0, 4).toString("ascii"), "RIFF");
  assert.equal(broken.subarray(8, 12).toString("ascii"), "WEBP");
  const [greenPixel, redPixel] = await Promise.all([sharp(smallCore).raw().toBuffer(), sharp(red).raw().toBuffer()]);
  assert.deepEqual([...greenPixel.subarray(0, 3)], [0, 255, 0]);
  assert.deepEqual([...redPixel.subarray(0, 3)], [255, 0, 0]);
  await assert.rejects(sharp(broken).raw().toBuffer());

  const largeCore = await largeCorePng();
  const cases: OptionalWebpInput[] = [];
  for (const [name, core, preferred, dominant, corrupt] of [
    ["Optional WebP preferred", smallCore, red, "red", false],
    ["Optional WebP core fallback", smallCore, broken, "green", true],
    ["Large optional WebP core fallback", largeCore, broken, "green", true],
  ] as const) {
    const geometry = Buffer.alloc(120);
    const positions = [-1,-1,0, 1,-1,0, 1,1,0, -1,-1,0, 1,1,0, -1,1,0];
    const uv = [0,0, 1,0, 1,1, 0,0, 1,1, 0,1];
    positions.forEach((value, i) => geometry.writeFloatLE(value, i * 4));
    uv.forEach((value, i) => geometry.writeFloatLE(value, 72 + i * 4));
    const webpOffset = geometry.length + pad4(core).length;
    const bin = Buffer.concat([geometry, pad4(core), pad4(preferred)]);
    const document = {
      asset: { version: "2.0" },
      extensionsUsed: ["EXT_texture_webp", "KHR_materials_unlit"],
      scene: 0, scenes: [{ nodes: [0] }], nodes: [{ name, mesh: 0 }],
      meshes: [{ primitives: [{ attributes: { POSITION: 0, TEXCOORD_0: 1 }, material: 0 }] }],
      materials: [{ doubleSided: true, pbrMetallicRoughness: { baseColorTexture: { index: 0 } }, extensions: { KHR_materials_unlit: {} } }],
      textures: [{ source: 0, extensions: { EXT_texture_webp: { source: 1 } } }],
      images: [{ bufferView: 2, mimeType: "image/png" }, { bufferView: 3, mimeType: "image/webp" }],
      buffers: [{ byteLength: bin.length }],
      bufferViews: [
        { buffer: 0, byteLength: 72, target: 34962 },
        { buffer: 0, byteOffset: 72, byteLength: 48, target: 34962 },
        { buffer: 0, byteOffset: geometry.length, byteLength: core.length },
        { buffer: 0, byteOffset: webpOffset, byteLength: preferred.length },
      ],
      accessors: [
        { bufferView: 0, componentType: 5126, count: 6, type: "VEC3", min: [-1,-1,0], max: [1,1,0] },
        { bufferView: 1, componentType: 5126, count: 6, type: "VEC2" },
      ],
    };
    const input = { name, bytes: fixtureGlb(document, bin), dominant, core, preferred, corrupt };
    await verifyOptionalWebpExport(input.bytes, input);
    cases.push(input);
  }
  return cases;
}

export async function verifyOptionalWebpExport(bytes: Uint8Array, input: OptionalWebpInput) {
  const report = await validateBytes(bytes, { format: "glb" });
  if (input.corrupt) {
    assert.deepEqual(report.issues.messages.filter(message => message.severity === 0).map(message => message.code), ["IMAGE_UNEXPECTED_EOS"]);
  } else {
    assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  }
  const source = Buffer.from(bytes);
  assert.equal(source.toString("ascii", 0, 4), "glTF");
  assert.equal(source.readUInt32LE(8), source.length);
  const jsonLength = source.readUInt32LE(12);
  assert.equal(source.toString("ascii", 16, 20), "JSON");
  const json = JSON.parse(source.subarray(20, 20 + jsonLength).toString());
  assert.ok(json.extensionsUsed.includes("EXT_texture_webp"));
  assert.ok(!(json.extensionsRequired ?? []).includes("EXT_texture_webp"));
  const binStart = 20 + jsonLength;
  const bin = source.toString("ascii", binStart + 4, binStart + 8) === "BIN\0"
    ? source.subarray(binStart + 8, binStart + 8 + source.readUInt32LE(binStart)) : undefined;
  const bufferBytes = (index: number): Buffer => {
    const buffer = json.buffers[index];
    if (buffer.uri) {
      assert.match(buffer.uri, /^data:[^,]*;base64,/);
      return Buffer.from(buffer.uri.split(",")[1], "base64");
    }
    assert.equal(index, 0);
    assert.ok(bin);
    return bin;
  };
  const imageBytes = (index: number): Buffer => {
    const image = json.images[index];
    if (image.uri) {
      assert.match(image.uri, /^data:[^,]*;base64,/);
      return Buffer.from(image.uri.split(",")[1], "base64");
    }
    const view = json.bufferViews[image.bufferView];
    const start = view.byteOffset ?? 0;
    const buffer = bufferBytes(view.buffer);
    assert.ok(start + view.byteLength <= buffer.length);
    return buffer.subarray(start, start + view.byteLength);
  };
  const node = json.nodes.find((value: { name?: string }) => value.name === input.name);
  assert.ok(node, "The textured node disappeared");
  const primitive = json.meshes[node.mesh].primitives[0];
  const material = json.materials[primitive.material];
  assert.deepEqual(material.extensions?.KHR_materials_unlit, {});
  const texture = json.textures[material.pbrMetallicRoughness.baseColorTexture.index];
  const coreImage = json.images[texture.source];
  const preferredIndex = texture.extensions?.EXT_texture_webp?.source;
  assert.equal(coreImage.mimeType, "image/png");
  assert.equal(json.images[preferredIndex]?.mimeType, "image/webp");
  assert.deepEqual(imageBytes(texture.source), input.core, "The original core PNG changed");
  assert.deepEqual(imageBytes(preferredIndex), input.preferred, "The original preferred WebP changed");
  return { validatorErrors: report.issues.numErrors, validatorMessages: report.issues.messages };
}

if (import.meta.main) {
  for (const input of await optionalWebpInputs()) {
    const result = await verifyOptionalWebpExport(input.bytes, input);
    console.log(`${input.name}: expected ${input.dominant}, Khronos errors ${result.validatorErrors}`);
  }
}
