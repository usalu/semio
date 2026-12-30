import { MeshoptEncoder, MeshoptDecoder } from 'meshoptimizer';
import { NodeIO } from '@gltf-transform/core';
import { EXTMeshoptCompression, KHRMaterialsUnlit } from '@gltf-transform/extensions';
import validator from 'gltf-validator';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';

await Promise.all([MeshoptEncoder.ready, MeshoptDecoder.ready]);
const vertices = new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0]);
const compressed = MeshoptEncoder.encodeGltfBuffer(new Uint8Array(vertices.buffer), 3, 12, 'ATTRIBUTES');
const uri = `data:application/octet-stream;base64,${Buffer.from(compressed).toString('base64')}`;
const input = {
  asset: {version:'2.0'}, extensionsUsed:['EXT_meshopt_compression'], extensionsRequired:['EXT_meshopt_compression'],
  buffers:[{byteLength:compressed.length,uri},{byteLength:36,extensions:{EXT_meshopt_compression:{fallback:true}}}],
  bufferViews:[{buffer:1,byteOffset:0,byteLength:36,byteStride:12,target:34962,extensions:{EXT_meshopt_compression:{buffer:0,byteOffset:0,byteLength:compressed.length,byteStride:12,count:3,mode:'ATTRIBUTES'}}}],
  accessors:[{bufferView:0,componentType:5126,count:3,type:'VEC3',min:[0,0,0],max:[1,1,0]}],
  meshes:[{primitives:[{attributes:{POSITION:0}}]}],nodes:[{mesh:0}],scenes:[{nodes:[0]}],scene:0
};
const fixture = JSON.parse(readFileSync('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📤️export/🧪️tests/🔬️unit/meshopt-placeholder.json', 'utf8'));
assert.deepEqual(fixture,input);
const broken = structuredClone(input);
broken.buffers[1].uri = 'data:application/octet-stream;base64,';
for (const [name, json] of [['original',input],['current-json-export',broken]]) {
  const validation = await validator.validateString(JSON.stringify(json));
  assert.equal(validation.issues.numErrors, name === 'original' ? 0 : 1);
  console.log(name, 'validator errors', validation.issues.numErrors, JSON.stringify(validation.issues.messages));
  const io = new NodeIO().registerExtensions([EXTMeshoptCompression]).registerDependencies({'meshopt.decoder':MeshoptDecoder});
  const doc = await io.readJSON({json,resources:{[uri]:compressed}});
  const decoded = Array.from(doc.getRoot().listAccessors()[0].getArray());
  assert.deepEqual(decoded, Array.from(vertices));
  console.log(name, 'decoded', JSON.stringify(decoded), 'equal', JSON.stringify(decoded) === JSON.stringify(Array.from(vertices)));
}
const first = structuredClone(input);
first.buffers.reverse();
first.bufferViews[0].buffer = 0;
first.bufferViews[0].extensions.EXT_meshopt_compression.buffer = 1;
const jsonBytes = Buffer.from(JSON.stringify(first));
const padded = Buffer.alloc((jsonBytes.length + 3) & ~3, 0x20);
jsonBytes.copy(padded);
const glb = Buffer.alloc(20 + padded.length);
glb.writeUInt32LE(0x46546c67,0); glb.writeUInt32LE(2,4); glb.writeUInt32LE(glb.length,8);
glb.writeUInt32LE(padded.length,12); glb.writeUInt32LE(0x4e4f534a,16); padded.copy(glb,20);
const report = await validator.validateBytes(new Uint8Array(glb));
assert.equal(report.issues.numErrors,1);
console.log('placeholder-first-glb without BIN', report.issues.numErrors, JSON.stringify(report.issues.messages));
const second = structuredClone(input); delete second.buffers[0].uri;
second.buffers.push({byteLength:4,uri:'data:application/octet-stream;base64,AQIDBA=='});
const body = Buffer.from(JSON.stringify(second)); const padding = Buffer.alloc((body.length+3)&~3,0x20); body.copy(padding);
const bin = Buffer.alloc((compressed.length+3)&~3); Buffer.from(compressed).copy(bin);
const glb2 = Buffer.alloc(28+padding.length+bin.length); glb2.writeUInt32LE(0x46546c67,0); glb2.writeUInt32LE(2,4); glb2.writeUInt32LE(glb2.length,8); glb2.writeUInt32LE(padding.length,12); glb2.writeUInt32LE(0x4e4f534a,16); padding.copy(glb2,20); glb2.writeUInt32LE(bin.length,20+padding.length); glb2.writeUInt32LE(0x004e4942,24+padding.length); bin.copy(glb2,28+padding.length);
const report2 = await validator.validateBytes(new Uint8Array(glb2)); console.log('placeholder-second-glb',report2.issues.numErrors,JSON.stringify(report2.issues.messages));
assert.equal(report2.issues.numErrors,0);
const reader = new NodeIO().registerExtensions([EXTMeshoptCompression]).registerDependencies({'meshopt.decoder':MeshoptDecoder});
const reopened = await reader.readBinary(new Uint8Array(glb2));
assert.deepEqual(Array.from(reopened.getRoot().listAccessors()[0].getArray()), Array.from(vertices));
assert.deepEqual(Array.from(Buffer.from(second.buffers[2].uri.split(',')[1], 'base64')), [1,2,3,4]);
console.log('placeholder-second-glb meshoptimizer geometry matches');
const combined = JSON.parse(readFileSync('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📤️export/🧪️tests/🔬️unit/meshopt-unlit.json', 'utf8'));
assert.deepEqual(combined.materials[0].extensions.KHR_materials_unlit, {});
assert.equal(combined.meshes[0].primitives[0].material,0);
const combinedInput = await validator.validateString(JSON.stringify(combined));
assert.equal(combinedInput.issues.numErrors,0);
const promoted = structuredClone(combined);
promoted.buffers.reverse(); delete promoted.buffers[0].uri;
promoted.bufferViews[0].buffer = 1; promoted.bufferViews[0].extensions.EXT_meshopt_compression.buffer = 0;
const combinedBody = Buffer.from(JSON.stringify(promoted));
const combinedPad = Buffer.alloc((combinedBody.length+3)&~3,0x20); combinedBody.copy(combinedPad);
const combinedGlb = Buffer.alloc(28+combinedPad.length+bin.length); combinedGlb.writeUInt32LE(0x46546c67,0); combinedGlb.writeUInt32LE(2,4); combinedGlb.writeUInt32LE(combinedGlb.length,8); combinedGlb.writeUInt32LE(combinedPad.length,12); combinedGlb.writeUInt32LE(0x4e4f534a,16); combinedPad.copy(combinedGlb,20); combinedGlb.writeUInt32LE(bin.length,20+combinedPad.length); combinedGlb.writeUInt32LE(0x004e4942,24+combinedPad.length); bin.copy(combinedGlb,28+combinedPad.length);
const combinedReport = await validator.validateBytes(new Uint8Array(combinedGlb));
assert.equal(combinedReport.issues.numErrors,0);
const combinedReader = new NodeIO().registerExtensions([EXTMeshoptCompression,KHRMaterialsUnlit]).registerDependencies({'meshopt.decoder':MeshoptDecoder});
const combinedDoc = await combinedReader.readBinary(new Uint8Array(combinedGlb));
assert.deepEqual(Array.from(combinedDoc.getRoot().listAccessors()[0].getArray()), Array.from(vertices));
assert.ok(combinedDoc.getRoot().listMaterials()[0].getExtension('KHR_materials_unlit'));
console.log('meshopt and unlit combined fixture and expected GLB: zero validator errors, geometry and material match');
