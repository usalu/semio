import assert from "node:assert/strict";
import { Document, NodeIO } from "@gltf-transform/core";
import { EXTTextureWebP } from "@gltf-transform/extensions";
import { validateBytes } from "gltf-validator";
import sharp from "sharp";

export async function makeLargeThumbnailInputs() {
  const side = 256;
  const pixels = new Uint8Array(side * side * 3);
  let state = 1;
  for (let index = 0; index < pixels.length; index += 1) {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    pixels[index] = state;
  }
  const encode = () => sharp(pixels, { raw: { width: side, height: side, channels: 3 } });
  const sources = [
    { format: "jpeg", mime: "image/jpeg", bytes: await encode().jpeg({ quality: 100 }).toBuffer() },
    { format: "webp", mime: "image/webp", bytes: await encode().webp({ lossless: true }).toBuffer() },
  ];
  const io = new NodeIO().registerExtensions([EXTTextureWebP]);
  return Promise.all(sources.map(async ({ format, mime, bytes }) => {
    const decoded = await sharp(bytes).metadata();
    assert.equal(decoded.format, format);
    assert.equal(decoded.width, side);
    assert.equal(decoded.height, side);
    assert.ok(bytes.length > 48 * 1024);
    const document = new Document();
    if (format === "webp") document.createExtension(EXTTextureWebP).setRequired(true);
    const name = `Large ${format} marker`, imageName = `Large ${format} picture`;
    const texture = document.createTexture(imageName).setImage(bytes).setMimeType(mime);
    const material = document.createMaterial().setBaseColorTexture(texture);
    const buffer = document.createBuffer();
    const positions = document.createAccessor().setBuffer(buffer).setType("VEC3").setArray(Float32Array.from([-1, -1, 0, 1, -1, 0, 0, 1, 0]));
    const coordinates = document.createAccessor().setBuffer(buffer).setType("VEC2").setArray(Float32Array.from([0, 0, 1, 0, 0.5, 1]));
    const triangle = document.createPrimitive().setAttribute("POSITION", positions).setAttribute("TEXCOORD_0", coordinates).setMaterial(material);
    const node = document.createNode(name).setMesh(document.createMesh().addPrimitive(triangle));
    document.getRoot().setDefaultScene(document.createScene().addChild(node));
    const glb = await io.writeBinary(document);
    const validated = await validateBytes(glb, { format: "glb" });
    assert.equal(validated.issues.numErrors, 0, JSON.stringify(validated.issues.messages));
    const restored = (await io.readBinary(glb)).getRoot().listTextures()[0];
    assert.equal(restored?.getMimeType(), mime);
    assert.deepEqual(restored?.getImage(), Uint8Array.from(bytes));
    return { name, imageName, glb, format, bytes, side };
  }));
}

if (import.meta.main) {
  for (const { format, bytes, glb } of await makeLargeThumbnailInputs()) {
    console.log(JSON.stringify({ format, bytes: bytes.length, glbBytes: glb.length }));
  }
}
