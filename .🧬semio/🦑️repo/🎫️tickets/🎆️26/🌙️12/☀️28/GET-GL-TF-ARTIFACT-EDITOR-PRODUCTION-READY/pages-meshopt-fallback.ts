import assert from "node:assert/strict";
import { NodeIO } from "@gltf-transform/core";
import { KHRMaterialsUnlit } from "@gltf-transform/extensions";
import { MeshoptDecoder } from "meshoptimizer";
import { validateBytes } from "gltf-validator";
import { fixtureGlb } from "./glb-fixture.mjs";

type JsonDocument = Parameters<NodeIO["readJSON"]>[0]["json"];

export async function makeMeshoptFallbackInput() {
  const name = "Optional meshopt repaired triangle";
  const fixture = await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/meshopt-fallback.json").json();
  const document = fixture.document;
  const extension = document.bufferViews[0].extensions.EXT_meshopt_compression;
  const buffer = document.buffers[extension.buffer];
  const bytes = Buffer.from(buffer.uri.split(",")[1], "base64");
  const corrupt = Buffer.from(fixture.corrupt);
  assert.equal(extension.byteLength, corrupt.length);
  corrupt.copy(bytes, extension.byteOffset ?? 0);
  buffer.uri = `data:application/octet-stream;base64,${bytes.toString("base64")}`;
  document.nodes[0].name = name;
  document.extensionsUsed.push("KHR_materials_unlit");
  document.materials = [{ pbrMetallicRoughness: { baseColorFactor: [0, 1, 0, 1] }, extensions: { KHR_materials_unlit: {} } }];
  document.meshes[0].primitives[0].material = 0;
  const encoded = Buffer.from(JSON.stringify(document));
  const report = await validateBytes(encoded, { format: "gltf" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  await MeshoptDecoder.ready;
  assert.throws(() => MeshoptDecoder.decodeGltfBuffer(new Uint8Array(extension.count * extension.byteStride), extension.count, extension.byteStride, corrupt, "ATTRIBUTES"));
  return { name, encoded, corePositions: fixture.positions as number[], corrupt };
}

export async function verifyMeshoptFallbackExport(bytes: Uint8Array, fixture: Awaited<ReturnType<typeof makeMeshoptFallbackInput>>) {
  const report = await validateBytes(bytes, { format: "glb" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const source = Buffer.from(bytes);
  const document = JSON.parse(source.subarray(20, 20 + source.readUInt32LE(12)).toString()) as JsonDocument;
  assert.ok(document.extensionsUsed?.includes("EXT_meshopt_compression"));
  assert.ok(!document.extensionsRequired?.includes("EXT_meshopt_compression"));
  const view = document.bufferViews?.[0]?.extensions?.EXT_meshopt_compression as { buffer: number; byteOffset?: number; byteLength: number };
  assert.ok(view);
  const uri = document.buffers?.[view.buffer]?.uri;
  const binStart = 20 + source.readUInt32LE(12);
  const encoded = uri?.startsWith("data:") ? Buffer.from(uri.split(",")[1]!, "base64") :
    source.subarray(binStart + 8, binStart + 8 + source.readUInt32LE(binStart));
  const offset = view.byteOffset ?? 0;
  assert.deepEqual(encoded.subarray(offset, offset + view.byteLength), fixture.corrupt);
  const model = await new NodeIO().registerExtensions([KHRMaterialsUnlit]).readBinary(bytes);
  const positions = model.getRoot().listMeshes()[0]?.listPrimitives()[0]?.getAttribute("POSITION")?.getArray();
  assert.ok(positions);
  assert.deepEqual([...positions], fixture.corePositions);
}

if (import.meta.main) {
  const fixture = await makeMeshoptFallbackInput();
  const document = JSON.parse(fixture.encoded.toString());
  const core = Buffer.from(document.buffers[0].uri.split(",")[1], "base64");
  delete document.buffers[0].uri;
  await verifyMeshoptFallbackExport(fixtureGlb(document, core), fixture);
  console.log(`Khronos accepted optional input with ${fixture.corrupt.length} corrupt encoded bytes. Meshoptimizer refused them, and glTF Transform decoded the expected GLB core positions.`);
}
