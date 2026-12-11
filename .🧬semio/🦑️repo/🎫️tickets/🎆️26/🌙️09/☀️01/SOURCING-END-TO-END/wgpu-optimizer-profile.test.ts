import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { wasmRendererOptimizerV1, wasmRendererPlanV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/📋️plan/🟦️.ts";

test("optimizer admission follows the exact profile recipe", () => {
 const sql = new Database(":memory:");
 try { for (const mode of ["prototype", "release"] as const) {
  const oracle = sql.query("SELECT ?1='release' AS required").get(mode) as {required:number};
  let calls = 0; const result = wasmRendererOptimizerV1(mode, () => { calls++; return "owned-binaryen"; });
  const plan = wasmRendererPlanV1({mode,name:"fixture",raw:"/x/input",binding:"/x/binding",optimized:"/x/optimized"});
  expect(calls).toBe(oracle.required); expect(result).toBe(oracle.required ? "owned-binaryen" : undefined);
  expect(plan.optimizer !== null).toBe(Boolean(oracle.required));
 } } finally { sql.close(); }
 expect(()=>wasmRendererOptimizerV1("release",()=>{throw Error("tool missing");})).toThrow("tool missing");
 expect(wasmRendererOptimizerV1("prototype",()=>{throw Error("must not run");})).toBeUndefined();
 expect(()=>wasmRendererOptimizerV1("unknown",()=>"tool")).toThrow();
});
