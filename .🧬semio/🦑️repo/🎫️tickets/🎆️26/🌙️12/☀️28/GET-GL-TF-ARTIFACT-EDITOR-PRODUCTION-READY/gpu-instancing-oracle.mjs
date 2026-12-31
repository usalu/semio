import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { NodeIO } from "@gltf-transform/core";
import { EXTMeshGPUInstancing } from "@gltf-transform/extensions";
import { AnimationMixer, Box3, Matrix4, Vector3 } from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import validator from "gltf-validator";

const law = JSON.parse(await readFile(process.argv[2], "utf8"));
const { document } = law;
const uri = document.buffers[0].uri;
const resources = { [uri]: new Uint8Array(Buffer.from(uri.split(",")[1], "base64")) };
const io = new NodeIO().registerExtensions([EXTMeshGPUInstancing]);
const authored = await io.readJSON({ json: structuredClone(document), resources });
const copy = await io.writeBinary(authored);
const validation = await validator.validateBytes(copy, { format: "glb" });
assert.equal(validation.issues.numErrors, 0, JSON.stringify(validation.issues.messages));
const { scene, animations } = await new GLTFLoader().parseAsync(copy.slice().buffer, "");
const meshes = [];
scene.traverse(node => { if (node.isMesh) meshes.push(node); });
assert.equal(meshes.length, 2);
const batch = meshes.find(node => node.isInstancedMesh);
const child = meshes.find(node => !node.isInstancedMesh);
assert.equal(batch?.count, 2);
assert.ok(child);
const frame = new Matrix4().makeRotationX(Math.PI / 2);
function close(actual, expected) {
  assert.equal(actual.length, expected.length);
  for (const [index, axis] of actual.entries()) {
    assert.ok(Math.abs(axis - expected[index]) < 0.0005, `${actual} differs from ${expected}`);
  }
}
function origins() {
  scene.updateMatrixWorld(true);
  return [0, 1].map(index => {
    const local = new Matrix4();
    batch.getMatrixAt(index, local);
    return new Vector3().setFromMatrixPosition(frame.clone().multiply(batch.matrixWorld).multiply(local)).toArray();
  }).concat([new Vector3().setFromMatrixPosition(frame.clone().multiply(child.matrixWorld)).toArray()]);
}
origins().forEach((row, index) => close(row, law.sceneOrigins[index]));
const bounds = new Box3().setFromObject(scene).applyMatrix4(frame);
close(bounds.min.toArray(), law.sceneBounds.min);
close(bounds.max.toArray(), law.sceneBounds.max);
const mixer = new AnimationMixer(scene);
mixer.clipAction(animations[0]).play();
mixer.setTime(0.5);
origins().forEach((row, index) => close(row, law.atHalfSecond[index]));
console.log("Khronos, glTF Transform and Three.js checked two instanced placements, the ordinary child, bounds and ancestor animation.");
