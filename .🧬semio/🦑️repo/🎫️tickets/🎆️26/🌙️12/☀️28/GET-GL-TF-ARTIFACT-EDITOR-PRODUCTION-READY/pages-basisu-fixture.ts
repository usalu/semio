import assert from "node:assert/strict";
import { Document, NodeIO } from "@gltf-transform/core";
import { KHRTextureBasisu } from "@gltf-transform/extensions";
import { validateBytes } from "gltf-validator";
import { read } from "ktx-parse";

const extension = KHRTextureBasisu.EXTENSION_NAME;
const io = new NodeIO().registerExtensions([KHRTextureBasisu]);
const name = "ETC1S textured triangle";
const imageName = "ETC1S colour grid";

export async function basisuInput(fixturePath: string) {
  const { textures } = await Bun.file(fixturePath).json() as {
    textures: { name: string; ktx2: string; levels: { width: number; height: number }[] }[];
  };
  const fixture = textures.find(texture => texture.name === "etc1s-color");
  assert.ok(fixture);
  const image = new Uint8Array(Buffer.from(fixture.ktx2, "base64"));
  const container = read(image);
  assert.deepEqual([container.pixelWidth, container.pixelHeight], [fixture.levels[0]!.width, fixture.levels[0]!.height]);
  const document = new Document();
  document.createExtension(KHRTextureBasisu).setRequired(true);
  const buffer = document.createBuffer();
  const positions = document.createAccessor().setType("VEC3").setArray(new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0])).setBuffer(buffer);
  const uv = document.createAccessor().setType("VEC2").setArray(new Float32Array([0, 0, 1, 0, 0, 1])).setBuffer(buffer);
  const texture = document.createTexture(imageName).setMimeType("image/ktx2").setImage(image);
  const material = document.createMaterial().setMetallicFactor(0).setRoughnessFactor(1).setBaseColorTexture(texture);
  const primitive = document.createPrimitive().setAttribute("POSITION", positions).setAttribute("TEXCOORD_0", uv).setMaterial(material);
  const mesh = document.createMesh().addPrimitive(primitive);
  document.createScene().addChild(document.createNode(name).setMesh(mesh));
  const bytes = await io.writeBinary(document);
  await verifyBasisuExport(bytes, image);
  return { name, imageName, bytes: Buffer.from(bytes), image };
}

export async function verifyBasisuExport(bytes: Uint8Array, image: Uint8Array) {
  const { issues } = await validateBytes(bytes, { format: "glb" });
  assert.equal(issues.numErrors, 0, JSON.stringify(issues.messages));
  const root = (await io.readBinary(bytes)).getRoot();
  assert.deepEqual(root.listExtensionsRequired().map(used => used.extensionName), [extension]);
  const node = root.listNodes().find(node => node.getName() === name);
  const texture = node?.getMesh()?.listPrimitives()[0]?.getMaterial()?.getBaseColorTexture();
  assert.equal(texture?.getMimeType(), "image/ktx2");
  assert.deepEqual(texture?.getImage(), image, "The original KTX2 image changed during export");
}
