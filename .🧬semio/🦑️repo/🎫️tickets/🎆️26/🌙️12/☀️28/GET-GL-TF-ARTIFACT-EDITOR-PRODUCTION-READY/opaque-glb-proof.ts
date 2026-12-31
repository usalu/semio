import assert from "node:assert/strict";
import { NodeIO } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";
import { makeRigOwnerInputs } from "./pages-rig-owner-input.ts";

export async function makeOpaqueGlbInput() {
  const [fixture] = await makeRigOwnerInputs();
  const opaque = Buffer.from([0xde, 0xad, 0xbe, 0xef, 0x11, 0x22, 0x33, 0x44]);
  const container = Buffer.alloc(fixture.bytes.byteLength + 8 + opaque.byteLength);
  container.set(fixture.bytes);
  container.writeUInt32LE(container.length, 8);
  container.writeUInt32LE(opaque.byteLength, fixture.bytes.byteLength);
  container.write("XTRA", fixture.bytes.byteLength + 4, "ascii");
  container.set(opaque, fixture.bytes.byteLength + 8);

  const validation = await validateBytes(container, { format: "glb" });
  assert.equal(validation.issues.numErrors, 0, JSON.stringify(validation.issues.messages));
  assert.ok(validation.issues.messages.some(issue => issue.code === "GLB_UNKNOWN_CHUNK_TYPE"));
  const io = new NodeIO();
  const document = await io.readBinary(container);
  assert.deepEqual(document.getRoot().listAnimations().map(clip => clip.getName()), [fixture.spec.name, fixture.spec.name]);
  const exported = Buffer.from(await io.writeBinary(document));
  assert.equal(exported.readUInt32LE(8), exported.length);
  assert.equal(exported.indexOf(opaque), -1);
  assert.deepEqual(container.subarray(-opaque.length), opaque);
  return { container, opaque, fixture };
}

if (import.meta.main) {
  const { container, opaque } = await makeOpaqueGlbInput();
  console.log(JSON.stringify({ validatorIssue: "GLB_UNKNOWN_CHUNK_TYPE", importedAnimations: 2, opaqueBytes: opaque.length, glbBytes: container.length }));
}
