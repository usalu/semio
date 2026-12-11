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
  const create = evaluateGeneratedSourceV1(hostShimSource().replace("export function createActorHost", "function createActorHost"), "createActorHost");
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
