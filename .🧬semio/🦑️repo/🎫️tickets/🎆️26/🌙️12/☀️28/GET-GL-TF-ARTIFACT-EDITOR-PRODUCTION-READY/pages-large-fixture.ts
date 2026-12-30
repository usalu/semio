import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { NodeIO } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";
import sharp from "sharp";
import { fixtureGlb } from "./glb-fixture.mjs";
import cases from "./pages-large-input.json" with { type: "json" };

const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

export async function* largeReopenInputs() {
  for (const { name, width, seed } of cases) {
    const pixels = Buffer.allocUnsafe(width * width * 3);
    let sample = seed;
    for (let i = 0; i < pixels.length; i++) {
      sample ^= sample << 13;
      sample ^= sample >>> 17;
      sample ^= sample << 5;
      pixels[i] = sample >>> 24;
    }
    const png = await sharp(pixels, { raw: { width, height: width, channels: 3 } }).png({ compressionLevel: 0 }).toBuffer();
    const geometry = Buffer.alloc(60);
    [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1].forEach((value, i) => geometry.writeFloatLE(value, 4 * i));
    const padding = Buffer.alloc((4 - png.length % 4) % 4);
    const bin = Buffer.concat([geometry, png, padding]);
    const document = {
      asset: { version: "2.0" },
      scene: 0,
      scenes: [{ nodes: [0] }],
      nodes: [{ name, mesh: 0 }],
      meshes: [{ primitives: [{ attributes: { POSITION: 0, TEXCOORD_0: 1 }, material: 0 }] }],
      materials: [{ pbrMetallicRoughness: { baseColorTexture: { index: 0 } } }],
      textures: [{ source: 0 }],
      images: [{ bufferView: 2, mimeType: "image/png" }],
      buffers: [{ byteLength: bin.length }],
      bufferViews: [
        { buffer: 0, byteLength: 36, target: 34962 },
        { buffer: 0, byteOffset: 36, byteLength: 24, target: 34962 },
        { buffer: 0, byteOffset: 60, byteLength: png.length },
      ],
      accessors: [
        { bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] },
        { bufferView: 1, componentType: 5126, count: 3, type: "VEC2" },
      ],
    };
    const bytes = fixtureGlb(document, bin);
    const withNodeName = (nodeName: string) => fixtureGlb({
      ...document,
      nodes: [{ ...document.nodes[0], name: nodeName }],
    }, bin);
    const imageDigest = digest(png);
    await verifyLargeReopenExport(bytes, name, imageDigest);
    yield { name, bytes, imageDigest, width, withNodeName };
  }
}

export async function verifyLargeReopenExport(bytes: Uint8Array, name: string, imageDigest: string) {
  const report = await validateBytes(bytes, { format: "glb" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const root = (await new NodeIO().readBinary(bytes)).getRoot();
  assert.ok(root.listNodes().some(node => node.getName() === name && node.getMesh()));
  assert.equal(root.listTextures().length, 1);
  const texture = root.listTextures()[0]?.getImage();
  assert.ok(texture, "The reopened model lost its embedded texture");
  assert.equal(digest(texture), imageDigest, "The embedded image differs after export");
}
