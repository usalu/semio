/** 🕰️ Compares the activation clock lowering with the pinned JCO canonical implementation. */
import { test, expect } from "bun:test";
import { transpileBytes } from "@bytecodealliance/jco-transpile";
import { parse } from "@bytecodealliance/jco-transpile/wasm-tools";
import { hostShimSource } from "../../🪢️host-shim-source/🟦️.ts";
import { evaluateGeneratedSourceV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import spec from "./🔣️.json" with { type: "json" };

const component = `(component
  (type $pure-type (instance (export "operation-clock-us" (func (param "binding" u64) (result (option u64))))))
  (import "semio:framework/pure@1.0.0" (instance $pure (type $pure-type)))
  (alias export $pure "operation-clock-us" (func $clock))
  (core module $memory (memory (export "memory") 1))
  (core instance $storage (instantiate $memory))
  (alias core export $storage "memory" (core memory $m))
  (core func $lower (canon lower (func $clock) (memory $m)))
  (core module $guest (import "cabi" "clock" (func $read (param i64 i32))) (import "cabi" "memory" (memory 1))
    (func (export "clock") (param i64) (result i32) local.get 0 i32.const 16 call $read i32.const 16))
  (core instance $environment (export "clock" (func $lower)) (export "memory" (memory $m)))
  (core instance $app (instantiate $guest (with "cabi" (instance $environment))))
  (alias core export $app "clock" (core func $call))
  (func $exported (param "binding" u64) (result (option u64)) (canon lift (core func $call) (memory $m)))
  (export "clock" (func $exported)))`;

test("the per-activation clock has canonical hybrid behavior and the standard fallback", async () => {
  const bytes = await parse(component);
  const create = evaluateGeneratedSourceV1(hostShimSource().replace("export function createActorHost", "function createActorHost").replace("import.meta.url", JSON.stringify("file:///shim.js")), "createActorHost");
  let value: bigint | undefined, calls = 0, fail = false;
  const host = create("clock-actor", 1n);
  host.__bindOriginalClock(() => { calls++; if (fail) throw Error(spec.refusal); return value; });
  const lower = host.operationClockUs[Symbol.for("cabiLower")];
  expect(typeof lower).toBe("function");
  let memory: WebAssembly.Memory | undefined, fastCalls = 0;
  const fast = (...args: unknown[]) => host.operationClockUs(...args);
  Object.assign(fast, { [Symbol.for("cabiLower")]: (options: { memory: WebAssembly.Memory }) => { memory = options.memory; const binding = lower(options); return (...args: unknown[]) => { fastCalls++; return binding(...args); }; } });
  const instantiate = async (mode: "js" | "hybrid", operationClockUs: (...args: any[]) => any) => {
    const result = await transpileBytes(bytes, { name: mode, instantiation: "sync", asyncMode: "jspi", importBindings: mode });
    const source = new TextDecoder().decode(result.files[mode + ".js"]);
    expect(source).toContain("_trampoline0");
    const module = await import("data:text/javascript;base64," + Buffer.from(source).toString("base64"));
    return module.instantiate((name: string) => new WebAssembly.Module(result.files[name]!), { "semio:framework/pure": { operationClockUs } });
  };
  const standard = await instantiate("js", host.operationClockUs);
  const fallback = await instantiate("hybrid", (...args: unknown[]) => host.operationClockUs(...args));
  const optimized = await instantiate("hybrid", fast);
  const binding = BigInt(spec.binding);
  for (const row of spec.cases) {
    value = row.value === null ? undefined : BigInt(row.value);
    for (const api of [standard, fallback, optimized]) expect(api.clock(binding)).toBe(value);
  }
  expect(fastCalls).toBe(spec.cases.length);
  expect(calls).toBe(spec.cases.length * 3);
  memory!.grow(1);
  expect(optimized.clock(binding)).toBe(value);
  for (const api of [standard, fallback, optimized]) {
    fail = true;
    expect(() => api.clock(binding)).toThrow(spec.refusal);
    fail = false;
    value = 42n;
    expect(api.clock(binding)).toBe(42n);
  }
});

const shortcuts = `(component
  (type $clock-type (instance (export "now" (func (result u64)))))
  (import "wasi:clocks/monotonic-clock@0.2.12" (instance $monotonic (type $clock-type)))
  (type $pure-type (instance (export "now-ms" (func (result s64)))))
  (import "semio:framework/pure@1.0.0" (instance $pure (type $pure-type)))
  (alias export $monotonic "now" (func $now))
  (alias export $pure "now-ms" (func $now-ms))
  (core func $lower-now (canon lower (func $now)))
  (core func $lower-now-ms (canon lower (func $now-ms)))
  (core module $guest (import "cabi" "now" (func $now (result i64))) (import "cabi" "now-ms" (func $now-ms (result i64)))
    (func (export "now") (result i64) call $now)
    (func (export "now-ms") (result i64) call $now-ms))
  (core instance $environment (export "now" (func $lower-now)) (export "now-ms" (func $lower-now-ms)))
  (core instance $app (instantiate $guest (with "cabi" (instance $environment))))
  (alias core export $app "now" (core func $call-now))
  (alias core export $app "now-ms" (core func $call-now-ms))
  (func $exported-now (result u64) (canon lift (core func $call-now)))
  (func $exported-now-ms (result s64) (canon lift (core func $call-now-ms)))
  (export "now" (func $exported-now))
  (export "now-ms" (func $exported-now-ms)))`;

test("the shortcut clock imports answer as the standard lowering does and leave the imported functions untouched", async () => {
  const bytes = await parse(shortcuts);
  const create = evaluateGeneratedSourceV1(hostShimSource().replace("export function createActorHost", "function createActorHost").replace("import.meta.url", JSON.stringify("file:///shim.js")), "createActorHost");
  const host = create("shortcut-actor", 1n);
  let value = 0n;
  const clock = { now: () => value, resolution: () => 1n };
  const imports = { "wasi:clocks/monotonic-clock": clock };
  const shortened = host.__shortcutImports(imports);
  expect(Object.getOwnPropertySymbols(clock.now)).toEqual([]);
  expect(imports["wasi:clocks/monotonic-clock"]).toBe(clock);
  expect(shortened["wasi:clocks/monotonic-clock"].resolution).toBe(clock.resolution);
  const result = await transpileBytes(bytes, { name: "shortcuts", instantiation: "sync", asyncMode: "jspi", importBindings: "hybrid" });
  const module = await import("data:text/javascript;base64," + Buffer.from(result.files["shortcuts.js"]!).toString("base64"));
  const instantiate = (monotonic: unknown, nowMs: unknown) => module.instantiate((name: string) => new WebAssembly.Module(result.files[name]!), { "wasi:clocks/monotonic-clock": monotonic, "semio:framework/pure": { nowMs } });
  const standard = instantiate(clock, () => host.nowMs());
  const optimized = instantiate(shortened["wasi:clocks/monotonic-clock"], host.nowMs);
  for (const row of spec.monotonic) {
    value = BigInt(row);
    expect(standard.now()).toBe(value);
    expect(optimized.now()).toBe(value);
  }
  const before = BigInt(Date.now());
  for (const api of [standard, optimized]) expect(api.nowMs() >= before).toBe(true);
});
