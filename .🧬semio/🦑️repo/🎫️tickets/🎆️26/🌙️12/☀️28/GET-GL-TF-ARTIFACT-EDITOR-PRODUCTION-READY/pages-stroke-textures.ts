import assert from "node:assert/strict";
import { resolve } from "node:path";
import { Document, NodeIO } from "@gltf-transform/core";
import { KHRTextureTransform, type Transform } from "@gltf-transform/extensions";
import { validateBytes } from "gltf-validator";
import sharp from "sharp";

const fixturePath = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🧶️surface-material/🧫️fixtures/stroke-textures.json");
const textureTransform = "KHR_texture_transform";

export async function makeTexturedStrokes() {
  const fixture = await Bun.file(fixturePath).json() as {
    base: number[][];
    emissive: number[][];
    uvs: [number, number];
    uv1s: [number, number];
    offset: [number, number];
  };
  const doc = new Document();
  const io = new NodeIO().registerExtensions([KHRTextureTransform]);
  const buffer = doc.createBuffer();
  const png = async (samples: number[][]) => sharp(Buffer.from(samples.flat()), {
    raw: { width: samples.length, height: 1, channels: 4 },
  }).png().toBuffer();
  const [baseBytes, emissiveBytes] = await Promise.all([png(fixture.base), png(fixture.emissive)]);
  const base = doc.createTexture("Stroke base").setMimeType("image/png").setImage(baseBytes);
  const emissive = doc.createTexture("Stroke emissive").setMimeType("image/png").setImage(emissiveBytes);
  const material = doc.createMaterial("Stroke pigment").setBaseColorTexture(base).setEmissiveTexture(emissive).setEmissiveFactor([1, 1, 1]);
  const transform = doc.createExtension(KHRTextureTransform).createTransform().setTexCoord(1).setOffset(fixture.offset);
  const baseInfo = material.getBaseColorTextureInfo()!;
  baseInfo.setExtension(textureTransform, transform);
  const emissiveInfo = material.getEmissiveTextureInfo()!;
  for (const info of [baseInfo, emissiveInfo]) info.setMagFilter(9728).setMinFilter(9728);
  const primitive = (mode: 0 | 1, positions: number[]) => {
    const count = positions.length / 3;
    const accessor = (type: "VEC2" | "VEC3", values: number[]) =>
      doc.createAccessor().setBuffer(buffer).setType(type).setArray(Float32Array.from(values));
    return doc.createPrimitive().setMode(mode).setMaterial(material)
      .setAttribute("POSITION", accessor("VEC3", positions))
      .setAttribute("TEXCOORD_0", accessor("VEC2", Array.from({ length: count }, () => fixture.uvs).flat()))
      .setAttribute("TEXCOORD_1", accessor("VEC2", Array.from({ length: count }, () => fixture.uv1s).flat()));
  };
  const mesh = doc.createMesh("Textured strokes")
    .addPrimitive(primitive(0, [-0.7, 0.1, 0, -0.5, 0.2, 0, -0.35, 0.05, 0]))
    .addPrimitive(primitive(1, [0.1, -0.25, 0, 0.8, 0.25, 0]));
  const name = "Textured points and lines";
  const scene = doc.createScene().addChild(doc.createNode(name).setMesh(mesh));
  doc.getRoot().setDefaultScene(scene);

  const verify = async (bytes: Uint8Array, expectedBase = baseBytes, expectedX = 0) => {
    const result = await validateBytes(bytes, { format: "glb" });
    assert.equal(result.issues.numErrors, 0, JSON.stringify(result.issues.messages));
    const root = (await io.readBinary(bytes)).getRoot();
    const node = root.listNodes().find(candidate => candidate.getName() === name);
    assert.deepEqual(node?.getTranslation(), [expectedX, 0, 0]);
    const primitives = node?.getMesh()?.listPrimitives() ?? [];
    assert.deepEqual(primitives.map(item => item.getMode()), [0, 1]);
    for (const item of primitives) {
      const current = item.getMaterial();
      const entry = current?.getBaseColorTextureInfo()?.getExtension<Transform>(textureTransform);
      assert.equal(entry?.getTexCoord(), 1);
      assert.deepEqual(entry?.getOffset(), fixture.offset);
      assert.deepEqual(current?.getEmissiveFactor(), [1, 1, 1]);
      assert.deepEqual(current?.getBaseColorTexture()?.getImage(), Uint8Array.from(expectedBase));
      assert.deepEqual(current?.getEmissiveTexture()?.getImage(), Uint8Array.from(emissiveBytes));
      assert.equal(item.getAttribute("TEXCOORD_1")?.getCount(), item.getAttribute("POSITION")?.getCount());
    }
  };
  const glb = await io.writeBinary(doc);
  await verify(glb);
  return { glb, name, verify };
}
