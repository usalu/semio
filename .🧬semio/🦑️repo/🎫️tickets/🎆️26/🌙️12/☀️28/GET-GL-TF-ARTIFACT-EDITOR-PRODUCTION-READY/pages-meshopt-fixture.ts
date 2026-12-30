import assert from "node:assert/strict";
import { NodeIO, type JSONDocument } from "@gltf-transform/core";
import { EXTMeshoptCompression, KHRMaterialsUnlit } from "@gltf-transform/extensions";
import { validateBytes } from "gltf-validator";
import { MeshoptDecoder } from "meshoptimizer";

const extension = EXTMeshoptCompression.EXTENSION_NAME;
const unlit = KHRMaterialsUnlit.EXTENSION_NAME;
const name = "Meshopt replay triangle";
const positions = [0, 0, 0, 1, 0, 0, 0, 1, 0];

export async function meshoptInput(fixturePath: string) {
  const json = await Bun.file(fixturePath).json();
  json.nodes[0].name = name;
  json.buffers.push({ byteLength: 4, uri: "data:application/octet-stream;base64,AQIDBA==" });
  const bytes = Buffer.from(JSON.stringify(json));
  await verifyMeshoptOutput(bytes, "gltf");
  return { name, bytes };
}

export async function verifyMeshoptOutput(bytes: Uint8Array, format: "glb" | "gltf") {
  const { issues } = await validateBytes(bytes, { format });
  assert.equal(issues.numErrors, 0, JSON.stringify(issues.messages));
  const decoder = new TextDecoder();
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const source = format === "glb" ? bytes.subarray(20, 20 + view.getUint32(12, true)) : bytes;
  const json = JSON.parse(decoder.decode(source)) as JSONDocument["json"];
  const buffers: (NonNullable<typeof json.buffers>[number] & {
    extensions?: { EXT_meshopt_compression?: { fallback?: boolean } };
  })[] = json.buffers ?? [];
  assert.deepEqual(json.extensionsRequired, [extension]);
  assert.deepEqual([...(json.extensionsUsed ?? [])].sort(), [extension, unlit]);
  assert.equal(buffers.length, 3);
  const fallback = buffers.find(buffer => buffer.extensions?.EXT_meshopt_compression?.fallback);
  assert.ok(fallback, "The required meshopt fallback placeholder disappeared");
  assert.equal(fallback.byteLength, 36);
  assert.equal(fallback.uri, undefined);
  assert.ok(buffers.some(buffer => buffer.uri?.endsWith(",AQIDBA==")), "The additional buffer changed");
  const resources: JSONDocument["resources"] = {};
  for (const buffer of buffers) {
    if (!buffer.uri) continue;
    assert.match(buffer.uri, /^data:[^,]*;base64,/);
    resources[buffer.uri] = new Uint8Array(Buffer.from(buffer.uri.split(",")[1]!, "base64"));
  }
  await MeshoptDecoder.ready;
  const io = new NodeIO().registerExtensions([EXTMeshoptCompression, KHRMaterialsUnlit]).registerDependencies({ "meshopt.decoder": MeshoptDecoder });
  const document = format === "glb" ? await io.readBinary(bytes) : await io.readJSON({ json, resources });
  const node = document.getRoot().listNodes().find(node => node.getName() === name);
  const primitive = node?.getMesh()?.listPrimitives()[0];
  assert.ok(primitive, "The meshopt triangle did not decode");
  assert.ok(primitive.getMaterial()?.getExtension(unlit), "The unlit material extension disappeared");
  const decoded = primitive.getAttribute("POSITION")?.getArray();
  assert.ok(decoded, "The meshopt triangle did not decode");
  assert.deepEqual([...decoded], positions);
}
