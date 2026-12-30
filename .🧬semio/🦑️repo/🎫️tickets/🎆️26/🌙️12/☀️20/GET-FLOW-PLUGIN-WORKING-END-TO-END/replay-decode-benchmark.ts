import assert from "node:assert/strict";
import { resolve } from "node:path";

const { decodeReplayCommandBody: previous } = await import(process.argv[2]!);
const { decodeReplayCommandBody: current, encodeReplayCommandBody } = await import(resolve(process.cwd(), "🧰️framework/🔨️modules/🧾️app-channel/📜️replay-coverage-wire/🟦️.ts"));
const append = {
  kind: "append" as const, operation: 100n, generation: 200n, ordinal: 3,
  offset: 0, frameBytes: 65_536, chunk: Uint8Array.from({ length: 65_536 }, (_, index) => index % 251),
};
const body = encodeReplayCommandBody(append);
assert.deepEqual(previous(body), append);
assert.deepEqual(current(body), append);
function measure(decode: typeof current) {
  const started = performance.now();
  let sum = 0;
  for (let index = 0; index < 32; index++) {
    const reply = decode(body);
    if (reply.kind !== "append") throw new Error("wrong decoded kind");
    sum += reply.chunk[100]!;
  }
  assert.equal(sum, 3_200);
  return Number((performance.now() - started).toFixed(3));
}

for (let index = 0; index < 3; index++) { measure(previous); measure(current); }
const trials = Array.from({ length: 8 }, (_, index) => {
  if (index % 2 === 0) return { beforeMs: measure(previous), afterMs: measure(current) };
  const afterMs = measure(current);
  return { beforeMs: measure(previous), afterMs };
});
console.log(JSON.stringify({ decodedBytes: append.chunk.byteLength, operationsPerTrial: 32, trials }));
