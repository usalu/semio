/** 🕰️ Compares the pinned component generator's clock import bindings on a bounded fixture. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { transpileBytes } from "@bytecodealliance/jco-transpile";
import { parse } from "@bytecodealliance/jco-transpile/wasm-tools";

const source = [
  '(component',
  '  (type $pure-type (instance',
  '    (export "operation-clock-us" (func (param "binding" u64) (result (option u64))))))',
  '  (import "semio:framework/pure@1.0.0" (instance $pure (type $pure-type)))',
  '  (alias export $pure "operation-clock-us" (func $clock))',
  '  (core module $memory (memory (export "memory") 1))',
  '  (core instance $storage (instantiate $memory))',
  '  (alias core export $storage "memory" (core memory $m))',
  '  (core func $lower (canon lower (func $clock) (memory $m)))',
  '  (core module $guest',
  '    (import "cabi" "clock" (func $read (param i64 i32)))',
  '    (import "cabi" "memory" (memory 1))',
  '    (func (export "clock") (param i64) (result i32)',
  '      local.get 0 i32.const 16 call $read i32.const 16))',
  '  (core instance $environment',
  '    (export "clock" (func $lower)) (export "memory" (memory $m)))',
  '  (core instance $app (instantiate $guest (with "cabi" (instance $environment))))',
  '  (alias core export $app "clock" (core func $call))',
  '  (func $exported (param "binding" u64) (result (option u64))',
  '    (canon lift (core func $call) (memory $m)))',
  '  (export "clock" (func $exported)))',
].join("\n");
const component = await parse(source);
assert.ok(component.length < 4096);
const folder = join(import.meta.dirname, "🗑️generated", "clock-binding-golden");
mkdirSync(folder, { recursive: true });
for (const mode of ["js", "hybrid"]) {
  const result = await transpileBytes(component, { name: mode, instantiation: "sync", asyncMode: "jspi", importBindings: mode });
  for (const [file, contents] of Object.entries(result.files)) {
    if (/^[a-z0-9.-]+\.(?:js|wasm)$/.test(file)) writeFileSync(join(folder, file), contents);
  }
  console.log(mode, Object.keys(result.files));
}

let expected;
let calls = 0;
const observeClock = binding => {
  assert.equal(binding, 0xffffffffffffffffn);
  calls += 1;
  return expected;
};
const canonicalLower = Symbol.for("cabiLower");
let optimizedCalls = 0;
let loweredMemory;
observeClock[canonicalLower] = ({ memory }) => {
  loweredMemory = memory;
  let view;
  return (binding, returnPointer) => {
    const result = observeClock(BigInt.asUintN(64, binding));
    const buffer = memory.buffer;
    if (view?.buffer !== buffer) view = new DataView(buffer);
    const at = returnPointer >>> 0;
    view.setUint8(at, result === undefined ? 0 : 1);
    if (result !== undefined) view.setBigUint64(at + 8, result, true);
    optimizedCalls += 1;
  };
};
const instantiate = async mode => {
  const { instantiate } = await import(join(folder, mode + ".js"));
  return instantiate(name => new WebAssembly.Module(readFileSync(join(folder, name))), { "semio:framework/pure": { operationClockUs: observeClock } });
};
const js = await instantiate("js");
const hybrid = await instantiate("hybrid");
for (const value of [undefined, 0n, 1234n, 0xffffffffffffffffn]) {
  expected = value;
  assert.equal(js.clock(0xffffffffffffffffn), value);
  assert.equal(hybrid.clock(0xffffffffffffffffn), value);
}
assert.equal(calls, 8);
assert.equal(optimizedCalls, 4);
loweredMemory.grow(1);
assert.equal(hybrid.clock(0xffffffffffffffffn), 0xffffffffffffffffn);
assert.equal(optimizedCalls, 5);
console.log("The pinned hybrid binding delivered the same exact bindings and option values as the generated JS path.");

if (process.env.SEMIO_CLOCK_BINDING_MICROBENCH === "1") {
  const run = (api, count) => {
    const start = performance.now();
    for (let index = 0; index < count; index += 1) api.clock(0xffffffffffffffffn);
    return performance.now() - start;
  };
  expected = 42n;
  run(js, 15000);
  run(hybrid, 15000);
  const runs = [];
  for (const [first, second] of [[js, hybrid], [hybrid, js], [js, hybrid]]) {
    runs.push({ first: first === js ? "js" : "hybrid", firstMs: run(first, 50000), secondMs: run(second, 50000) });
  }
  console.log(JSON.stringify({ callsPerRun: 50000, runs }));
}
