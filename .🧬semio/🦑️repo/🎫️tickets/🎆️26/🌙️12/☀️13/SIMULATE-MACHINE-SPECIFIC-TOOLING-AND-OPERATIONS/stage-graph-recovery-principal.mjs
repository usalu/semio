import assert from "node:assert/strict";
const dir="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev";
const dev=dir+"/🟦️.ts",gate=dir+"/📨️graph-recovery/🟦️.ts",test=dir+"/🧪️tests/graph-recovery-issued.test.ts";
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next)};
const oldDev=await Bun.file(dev).text(),oldGate=await Bun.file(gate).text();
const newDev=once(oldDev,`      const {readNativeCallerAuthorityV1}=await import("../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts");
      const original=readNativeCallerAuthorityV1(this.invocation.capabilities);
      const {graphRecoveryAdmissionV1}=await import("./📨️graph-recovery/🟦️.ts");
      if (!graphRecoveryAdmissionV1(segments,process.env.SEMIO_GRAPH_RECOVERY_CHILD,this.repoRoot,original.repositoryRoot))`,`      const {graphRecoveryInvocationAdmissionV1}=await import("./📨️graph-recovery/🟦️.ts");
      if (!graphRecoveryInvocationAdmissionV1(this.invocation,segments,process.env.SEMIO_GRAPH_RECOVERY_CHILD,this.repoRoot))`);
const newGate=oldGate+`
import {callerOriginalRootV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {requireIssuedScriptInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
export function graphRecoveryInvocationAdmissionV1(invocation:ScriptInvocation,segments:readonly string[],marker:string|undefined,workspace:string):boolean{
 requireIssuedScriptInvocationV1(invocation);
 return graphRecoveryAdmissionV1(segments,marker,workspace,callerOriginalRootV1(invocation.capabilities));
}
`;
const testSource=`import {expect,test} from "bun:test";
import {graphRecoveryInvocationAdmissionV1} from "../📨️graph-recovery/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
test("graph recovery uses the issued same-workspace caller, not an object lookalike",async()=>{
 const root=process.cwd(),caps={workspaceRoot:root};
 expect(()=>graphRecoveryInvocationAdmissionV1({capabilities:caps} as ScriptInvocation,["graph-recovery"],"1",root)).toThrow();
 const env=createScriptProcessEnvelope({version:1,owner:"graph-recovery-test",maximumElapsedMilliseconds:10000},caps,Date.now());
 await withScriptProcessEnvelope(env,async issued=>{
  expect(graphRecoveryInvocationAdmissionV1(issued,["graph-recovery"],"1",root)).toBe(true);
  expect(graphRecoveryInvocationAdmissionV1(issued,["graph-recovery"],undefined,root)).toBe(false);
  expect(graphRecoveryInvocationAdmissionV1(issued,["graph-recovery","extra"],"1",root)).toBe(false);
  expect(graphRecoveryInvocationAdmissionV1(issued,["graph-recovery"],"1",root+"-other")).toBe(false);
 });
});
`;
for(const source of [newDev,newGate,testSource])new Bun.Transpiler({loader:"ts"}).transformSync(source);
export const plannedEdits=[[dev,oldDev,newDev],[gate,oldGate,newGate],[test,null,testSource]];
console.log("Issued workspace recovery admission staged; syntax and before-images verified.");
