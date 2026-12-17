import {expect,test} from "bun:test";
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
