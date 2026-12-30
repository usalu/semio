import assert from "node:assert/strict";
import { resolve } from "node:path";
import memoize from "lodash/memoize.js";
const rig = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig");
const fixture = await Bun.file(resolve(rig, "🧪️tests/🧬️lane/concurrent-rigs.json")).json() as {
  nodes: number; rounds: number; documents: string[]; revision: string; beforeParses: number; steadyParses: number; updatedParses: number;
};
const { readRigLane } = await import(resolve(rig, "🧬️lane/🟦️.ts"));
const payload = (name: string) => JSON.stringify({
  nodes: Array.from({ length: fixture.nodes }, (_, at) => ({ id: `${name}-${at}`, parent: -1 })),
});
const payloads = fixture.documents.map(payload);
if (process.argv[2] === "--reference") {
  let parses = 0;
  const makeReader = () => memoize((json: string) => {
    parses++;
    return JSON.parse(json) as { nodes: unknown[] };
  });
  const readers = payloads.map(makeReader);
  for (let round = 0; round < fixture.rounds; round++) {
    for (const [at, reader] of readers.entries()) assert.equal(reader(payloads[at]!).nodes.length, fixture.nodes);
  }
  assert.equal(parses, fixture.steadyParses);
  assert.equal(readers[0]!(payload(fixture.revision)).nodes.length, fixture.nodes);
  assert.equal(readers[1]!(payloads[1]!).nodes.length, fixture.nodes);
  assert.equal(parses, fixture.updatedParses);
  assert.equal(makeReader()(payloads[1]!).nodes.length, fixture.nodes);
  assert.equal(parses, fixture.updatedParses + 1);
  console.log(JSON.stringify({ stage: "viewport-rig-reference-checked", unchanged: fixture.steadyParses, changed: fixture.updatedParses, reopened: parses }));
  process.exit(0);
}
const tracked = new Set(payloads);
const parse = JSON.parse;
let parses = 0;
const started = performance.now();
try {
  JSON.parse = ((input: string, reviver?: Parameters<typeof parse>[1]) => {
    if (tracked.has(input)) parses++;
    return parse(input, reviver);
  }) as typeof JSON.parse;
  for (let round = 0; round < fixture.rounds; round++) {
    for (const payload of payloads) assert.equal(readRigLane(payload).lane?.nodes.length, fixture.nodes);
  }
} finally {
  JSON.parse = parse;
}
assert.equal(parses, fixture.beforeParses);
console.log(JSON.stringify({ stage: "alternating-rig-decode-reproduced", parses, bytes: payloads.map(input => Buffer.byteLength(input)), elapsedMs: Math.round(performance.now() - started) }));
