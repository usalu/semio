import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const { stripWasmDebugSectionsV1, wasmTranspileInputIdentityV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️strip-debug/🟦️.ts"));
const raw = readFileSync(process.argv[2]!);
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const baseline = () => ({ rawBytes: raw.byteLength, rawSha256: hash(raw), strippedSha256: hash(stripWasmDebugSectionsV1(raw)) });
const optimized = () => wasmTranspileInputIdentityV1(raw);
const expected = baseline();
assert.deepEqual(optimized(), expected);
const samples: { name: string; wallMs: number; cpuMs: number }[] = [];
for (let index = 0; index < 7; index++) {
  for (const [name, run] of index % 2 === 0 ? [["baseline", baseline], ["optimized", optimized]] as const : [["optimized", optimized], ["baseline", baseline]] as const) {
    const start = performance.now(), cpuStart = process.cpuUsage(), result = run();
    const wallMs = performance.now() - start, cpu = process.cpuUsage(cpuStart);
    assert.deepEqual(result, expected);
    samples.push({ name, wallMs, cpuMs: (cpu.user + cpu.system) / 1000 });
  }
}
console.log(JSON.stringify({ expected, unchanged: stripWasmDebugSectionsV1(raw) === raw, samples }));
