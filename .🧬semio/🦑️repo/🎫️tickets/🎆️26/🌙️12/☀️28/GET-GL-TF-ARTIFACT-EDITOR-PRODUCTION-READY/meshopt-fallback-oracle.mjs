import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { NodeIO } from '@gltf-transform/core';
import { EXTMeshoptCompression } from '@gltf-transform/extensions';
import { MeshoptDecoder } from 'meshoptimizer';
import { LRUCache } from 'lru-cache';
import Ajv from 'ajv';
import validator from 'gltf-validator';

const fixtures = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures';
const readFixture = name => JSON.parse(readFileSync(join(fixtures, name), 'utf8'));
const law = readFixture('meshopt-fallback.json');
const json = law.document;
const resources = Object.fromEntries(json.buffers.map(buffer => [buffer.uri, new Uint8Array(Buffer.from(buffer.uri.split(',')[1], 'base64'))]));
const validation = await validator.validateString(JSON.stringify(json));
assert.equal(validation.issues.numErrors, 0, JSON.stringify(validation.issues.messages));
await MeshoptDecoder.ready;
const codec = new NodeIO().registerExtensions([EXTMeshoptCompression]).registerDependencies({'meshopt.decoder': MeshoptDecoder});
const positions = doc => [...doc.getRoot().listMeshes()[0].listPrimitives()[0].getAttribute('POSITION').getArray()];
assert.deepEqual(positions(await codec.readJSON({json: structuredClone(json), resources})), law.positions);
const corrupt = new Uint8Array(law.corrupt);
const decoded = new Uint8Array(law.positions.length * 4);
assert.throws(() => MeshoptDecoder.decodeGltfBuffer(decoded, 3, 12, corrupt, 'ATTRIBUTES'));
const damaged = structuredClone(resources);
damaged[json.buffers[1].uri] = corrupt;
await assert.rejects(codec.readJSON({json: structuredClone(json), resources: damaged}));
const coreReader = new NodeIO();
assert.deepEqual(positions(await coreReader.readJSON({json: structuredClone(json), resources: damaged})), law.positions);
const compressedView = json.bufferViews[0];
const compressed = compressedView.extensions.EXT_meshopt_compression;
const validateMeshoptFields = new Ajv().compile({
  type: 'object',
  required: ['buffer'],
  properties: {
    buffer: { type: 'integer', minimum: 0 },
    byteOffset: { type: 'integer', minimum: 0 },
    filter: { enum: ['NONE', 'OCTAHEDRAL', 'QUATERNION', 'EXPONENTIAL'] },
  },
});
assert.ok(validateMeshoptFields(compressed));
const renderKey = readFixture('meshopt-render-key.json');
for (const law of renderKey.malformed) {
  const declaration = { ...compressed };
  if (Object.hasOwn(law, 'value')) declaration[law.field] = law.value;
  else delete declaration[law.field];
  assert.equal(validateMeshoptFields(declaration), false, law.field);
}
MeshoptDecoder.decodeGltfBuffer(decoded, compressed.count, compressed.byteStride, resources[json.buffers[1].uri], compressed.mode);
assert.deepEqual(decoded, resources[json.buffers[0].uri]);
for (const { field, value, fallbackLength } of law.admission) {
  const valid = {
    viewLength: value === decoded.byteLength,
    viewStride: value === compressed.byteStride,
    sourceLength: value >= compressed.byteOffset + compressed.byteLength,
  };
  assert.equal(valid[field], false, field);
  const buffer = new Uint8Array(resources[json.buffers[0].uri].buffer, 0, fallbackLength);
  assert.deepEqual(buffer, decoded.slice(0, fallbackLength));
}
const budget = readFixture('meshopt-budget.json');
for (const law of budget.cacheCases) {
  const cache = new LRUCache({ maxSize: budget.cacheCapacity, sizeCalculation: size => size });
  if (law.held > 0) cache.set('previous', law.held);
  cache.set('candidate', law.payload);
  assert.equal(cache.calculatedSize, law.retained);
  assert.equal(cache.has('candidate'), law.kept);
  assert.equal(cache.has('previous'), law.preserved);
}
const oversized = structuredClone(json);
const view = oversized.bufferViews[0];
Object.assign(view.extensions.EXT_meshopt_compression, { count: budget.extraCount, byteStride: budget.extraStride });
assert.equal(view.byteLength, budget.expectedCoreBytes);
assert.deepEqual(positions(await coreReader.readJSON({ json: oversized, resources })), law.positions);
const required = { ...oversized, extensionsRequired: ['EXT_meshopt_compression'] };
await assert.rejects(coreReader.readJSON({ json: required, resources }), /EXT_meshopt_compression/u);
console.log('Khronos validated the base, meshoptimizer reproduced the geometry, Ajv refused malformed metadata, the core reader preserved fallback, and LRUCache matched all four retention cases.');
