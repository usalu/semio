import {expect,test} from "bun:test";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../🏗️build/📥️caller/🟦️.ts";
import {requireRetainedPlaygroundBootRequestV1} from "./🟦️.ts";

test("the retained boot is bound to the exact issued root request",async()=>{
 const workspace=process.cwd(),digest="a".repeat(64),args=["dev","playground","flow","react","prototype","--source-snapshot="+digest];
 const caps=createNativeBuildCallerCapabilitiesV1(workspace,args,"nx",{...process.env,SEMIO_BUILD_MODE:"prototype"});
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:retained-flow-boot",maximumElapsedMilliseconds:10000},caps,Date.now()),async invocation=>{
  expect(()=>requireRetainedPlaygroundBootRequestV1(workspace,invocation,"flow","prototype",digest)).not.toThrow();
  expect(()=>requireRetainedPlaygroundBootRequestV1(workspace,invocation,"flow","prototype","b".repeat(64))).toThrow();
  expect(()=>requireRetainedPlaygroundBootRequestV1(workspace,invocation,"s","prototype",digest)).toThrow();
  expect(()=>requireRetainedPlaygroundBootRequestV1(workspace,invocation,"flow","release",digest)).toThrow();
  expect(()=>requireRetainedPlaygroundBootRequestV1(workspace,invocation,"flow","prototype",digest,undefined,true)).toThrow();
 });
});
