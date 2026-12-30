import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { NodeIO } from '@gltf-transform/core';

const fixture = JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧵️body/skin-influences.json", import.meta.url)));
fixture.document.buffers[0].uri = 'fixture.bin';
const document = await new NodeIO().readJSON({ json: fixture.document, resources: { 'fixture.bin': Uint8Array.from(fixture.bin) } });
const primitive = document.getRoot().listMeshes()[0].listPrimitives()[0];
for (const [semantic, expected] of [['JOINTS', fixture.expected.joints], ['WEIGHTS', fixture.expected.weights]]) {
  const sets = [0, 1, 2].map((set) => primitive.getAttribute(semantic + '_' + set).getArray());
  const actual = [];
  for (let vertex = 0; vertex < 2; vertex++) for (const set of sets) actual.push(...set.slice(vertex * 4, vertex * 4 + 4));
  assert.deepEqual(actual, expected);
}
const variant = structuredClone(fixture.document);
const { accessor, offset, weights } = fixture.normalized;
variant.accessors[accessor].componentType = 5121;
variant.accessors[accessor].normalized = true;
const bytes = Uint8Array.from(fixture.bin);
bytes.set(weights, offset);
const normalized = await new NodeIO().readJSON({ json: variant, resources: { 'fixture.bin': bytes } });
const quantized = normalized.getRoot().listMeshes()[0].listPrimitives()[0].getAttribute('WEIGHTS_0');
for (let vertex = 0; vertex < quantized.getCount(); vertex++) {
  assert.deepEqual(quantized.getElement(vertex, []), weights.slice(vertex * 4, vertex * 4 + 4).map(value => value / 255));
}
console.log('glTF Transform agrees with floating and normalized skin influences');
