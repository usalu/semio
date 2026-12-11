import {expect, test} from "bun:test";
import {join} from "node:path";
const root=process.cwd();
const routing=await import(join(root,"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
const caller=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts"));
test("bare clean child cannot acquire workspace custody by opening an empty Script root",async()=>{
 await expect(routing.receiveScriptProcessInvocation({},async()=>true)).rejects.toThrow("Original parent Script process invocation required");
 await routing.receiveOrOpenScriptProcessInvocationV1({},"clean:probe",async original=>{
  expect(original.capabilities).toEqual({});
  expect(()=>caller.sameCallerCheckoutV1(original.capabilities,root)).toThrow();
 });
});
