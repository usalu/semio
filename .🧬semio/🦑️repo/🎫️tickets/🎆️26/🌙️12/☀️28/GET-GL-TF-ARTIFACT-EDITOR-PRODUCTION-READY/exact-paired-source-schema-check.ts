import assert from "node:assert/strict";
import { resolve } from "node:path";
import Ajv from "ajv";

const folder = resolve("🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🔌️exact-worker");
const json = (file: string) => Bun.file(resolve(folder, file)).json();
const [schema, fixtures, baseline, worker] = await Promise.all([
  json("🧬️schema/🔣️.json"),
  json("🧪️tests/paired-source-cases.json"),
  json("🧪️tests/🔣️.json"),
  import(resolve(folder, "🟦️.ts")),
]);

const cut = new Ajv().compile(schema);
const separation = new Ajv().addSchema(schema, "paired-check").getSchema("paired-check#/$defs/separationRequest");
assert.ok(separation);
assert.equal(cut(baseline), true);
assert.equal(separation(baseline), true);
const cutters = baseline.cutters.map((cutter: { bytes: number[]; relativeTransform: number[] }) => ({
  bytes: Uint8Array.from(cutter.bytes),
  relativeTransform: Float64Array.from(cutter.relativeTransform),
}));

function carrier(pack: number, label = "A") {
  const name = new TextEncoder().encode(label);
  const bytes = new Uint8Array(13 + name.length + pack);
  const view = new DataView(bytes.buffer);
  bytes.set([83, 66, 82, 80, 1, 1, 1]);
  view.setUint16(7, name.length, true);
  view.setUint32(9, pack, true);
  bytes.set(name, 13);
  return bytes;
}

for (const row of fixtures) {
  let source = carrier(1), format: "topology" | undefined = "topology";
  if (row.change === "tag") format = undefined;
  if (row.change === "short") source = source.slice(0, 10);
  if (row.change === "magic") source[0] = 0;
  if (row.change === "extent") source[9] = 2;
  if (row.change === "pack") source = carrier(worker.MAX_EXACT_SOURCE_PACK_BYTES + 1);
  const stock = Uint8Array.of(41);
  const request = { stock, stockFormat: format, stockSource: source, cutters, tolerance: baseline.tolerance };
  const wire = { ...baseline, stock: Array.from(stock), stockFormat: format, stockSource: Array.from(source) };
  assert.equal(cut(wire), row.schema, row.change);
  assert.equal(separation(wire), row.schema, row.change);
  for (const validate of [worker.validateExactCutRequest, worker.validateExactSeparationRequest]) {
    if (row.runtime) assert.doesNotThrow(() => validate(request), row.change);
    else assert.throws(() => validate(request), /geometry.exact-worker-request/, row.change);
  }
}

const shortSource = carrier(1);
const cutterOnly = { ...baseline, cutters: [{ ...baseline.cutters[0], bytes: [42], format: "topology", source: Array.from(shortSource) }] };
assert.equal(cut(cutterOnly), true);
assert.equal(separation(cutterOnly), true);
cutterOnly.cutters[0].format = undefined;
assert.equal(cut(cutterOnly), false);
assert.equal(separation(cutterOnly), false);

const maximum = carrier(worker.MAX_EXACT_SOURCE_PACK_BYTES, "😀".repeat(256));
assert.equal(maximum.byteLength, worker.MAX_EXACT_SOURCE_BYTES);
const repeated = { bytes: Uint8Array.of(42), format: "topology", source: maximum, relativeTransform: cutters[0].relativeTransform };
const bounded = { stock: Uint8Array.of(41), stockFormat: "topology", stockSource: maximum, cutters: Array(62).fill(repeated), tolerance: baseline.tolerance };
for (const validate of [worker.validateExactCutRequest, worker.validateExactSeparationRequest]) {
  assert.doesNotThrow(() => validate(bounded));
  assert.throws(() => validate({ ...bounded, cutters: [...bounded.cutters, repeated] }), /geometry.exact-worker-request/);
}
console.log(JSON.stringify({ cases: fixtures.length, envelopeBytes: maximum.byteLength, batchBytes: worker.MAX_EXACT_PAIRED_SOURCE_BYTES }));
