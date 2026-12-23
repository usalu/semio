import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import binaryen from "binaryen";
import { join } from "node:path";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./🔣️.json" with { type: "json" };
import selections from "./🧫️fixtures/🎚️passes/🔣️.json" with { type: "json" };
import { stripWasmDebugSectionsV1 } from "../../🪶️strip-debug/🟦️.ts";
import { pluginCoreComponentV1, pluginCoreUsesOptimizerV1, pluginWasmOptArgsV1 } from "../🟦️.ts";

test("core extent selects the declared release passes",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:"),policy=schema.definitions.Policy.const;
 try { for(const row of cases){
  expect(validate(row)).toBe(true);
  const oracle=db.query("select ?1 <= ?2 as optimized").get(row.bytes,policy.maximumOptimizedCoreBytes) as {optimized:number};
  expect(Boolean(oracle.optimized)).toBe(row.optimized);
  expect(pluginCoreUsesOptimizerV1(row.bytes)).toBe(row.optimized);
  if(!row.optimized){expect(()=>pluginWasmOptArgsV1(row.bytes,false)).toThrow(/exceeds the optimizer bound/);continue;}
  expect(pluginWasmOptArgsV1(row.bytes,false)).toEqual([...policy.optimized,...policy.common]);
  expect(pluginWasmOptArgsV1(row.bytes,true)).toEqual([...policy.optimized,"-g",...policy.common.filter(arg=>arg!=="--strip-debug")]);
 } expect(()=>pluginWasmOptArgsV1(-1)).toThrow();expect(()=>pluginWasmOptArgsV1(Number.NaN)).toThrow(); } finally {db.close();}
});

test("only a listed component takes the speed passes, and none is listed",()=>{
 const validate=new Ajv({strict:true}).compile(schema.definitions.Selection),db=new Database(":memory:"),policy=schema.definitions.Policy.const;
 try { expect(policy.speedComponents).toEqual([]); for(const row of selections){
  expect(validate(row)).toBe(true);
  const component=pluginCoreComponentV1(join("stage",row.core));
  const oracle=db.query("select exists(select 1 from json_each(?1) where value = ?2) as listed").get(JSON.stringify(row.speedComponents),component) as {listed:number};
  expect(oracle.listed?"speed":"optimized").toBe(row.passes);
  expect(pluginWasmOptArgsV1(0,false,component,row.speedComponents)).toEqual([...policy[row.passes as "optimized"|"speed"],...policy.common]);
 } } finally {db.close();}
});

test("speed and size passes both keep a module's result",async()=>{
 const run=async(level:number,shrink:number)=>{
  const module=new binaryen.Module();
  try {
   module.addFunction("twice",binaryen.i32,binaryen.i32,[],module.i32.mul(module.local.get(0,binaryen.i32),module.i32.const(2)));
   module.addFunction("run",binaryen.i32,binaryen.i32,[],module.call("twice",[module.local.get(0,binaryen.i32)],binaryen.i32));module.addFunctionExport("run","run");
   binaryen.setOptimizeLevel(level);binaryen.setShrinkLevel(shrink);module.optimize();
   const {instance}=await WebAssembly.instantiate(module.emitBinary());return (instance.exports.run as (value:number)=>number)(21);
  } finally {module.dispose();}
 };
 expect(await run(3,0)).toBe(42);expect(await run(2,2)).toBe(42);
});

test("metadata passes preserve a valid tiny WebAssembly module",()=>{
 const source=new Uint8Array([0,97,115,109,1,0,0,0]),module=binaryen.readBinary(source);
 try {expect(module.validate()).toBe(1);module.runPasses(["strip-debug","strip-producers"]);const output=module.emitBinary();expect(WebAssembly.validate(output)).toBe(true);expect(module.validate()).toBe(1);} finally {module.dispose();}
});

test("retained names survive the passes that strip-debug would drop them with",()=>{
 const module=new binaryen.Module();
 try {
  module.addFunction("kept_name",binaryen.none,binaryen.none,[],module.nop());module.addFunctionExport("kept_name","run");
  binaryen.setDebugInfo(true);const named=module.emitBinary();
  binaryen.setDebugInfo(false);const bare=module.emitBinary();
  expect(Buffer.from(named).includes("kept_name")).toBe(true);expect(Buffer.from(bare).includes("kept_name")).toBe(false);
  expect(stripWasmDebugSectionsV1(named,true).byteLength).toBeLessThan(named.byteLength);expect(Buffer.from(stripWasmDebugSectionsV1(named)).includes("kept_name")).toBe(true);
 } finally {module.dispose();binaryen.setDebugInfo(false);}
});
