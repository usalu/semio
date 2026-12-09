import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import binaryen from "binaryen";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./🔣️.json" with { type: "json" };
import { pluginCoreUsesOptimizerV1, pluginWasmOptArgsV1 } from "../🟦️.ts";

test("core extent selects the declared release passes",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:"),policy=schema.definitions.Policy.const;
 try { for(const row of cases){
  expect(validate(row)).toBe(true);
  const oracle=db.query("select ?1 <= ?2 as optimized").get(row.bytes,policy.maximumOptimizedCoreBytes) as {optimized:number};
  expect(Boolean(oracle.optimized)).toBe(row.optimized);
  expect(pluginCoreUsesOptimizerV1(row.bytes)).toBe(row.optimized);
  expect(pluginWasmOptArgsV1(row.bytes)).toEqual([...(row.optimized?policy.optimized:[]),...policy.common]);
 } expect(()=>pluginWasmOptArgsV1(-1)).toThrow();expect(()=>pluginWasmOptArgsV1(Number.NaN)).toThrow(); } finally {db.close();}
});

test("metadata passes preserve a valid tiny WebAssembly module",()=>{
 const source=new Uint8Array([0,97,115,109,1,0,0,0]),module=binaryen.readBinary(source);
 try {expect(module.validate()).toBe(1);module.runPasses(["strip-debug","strip-producers"]);const output=module.emitBinary();expect(WebAssembly.validate(output)).toBe(true);expect(module.validate()).toBe(1);} finally {module.dispose();}
});
