import {test,expect} from "bun:test";
import fixture from "./caller.json";
import {setupDependenciesCallerV1} from "../caller.ts";
import {readNativeCallerAuthorityV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";

test("fresh setup dependency caller follows declared command vectors",()=>{
 for(const row of fixture.cases){
  if(!row.allowed){expect(()=>setupDependenciesCallerV1(process.cwd(),row.argv,{})).toThrow();continue;}
  const caller=setupDependenciesCallerV1(process.cwd(),row.argv,{});
  expect(readNativeCallerAuthorityV1(caller)).toBeDefined();
  expect(caller.arguments).toEqual(["repo","./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🔧️setup/📜️script.ts",...row.argv]);
 }
});
