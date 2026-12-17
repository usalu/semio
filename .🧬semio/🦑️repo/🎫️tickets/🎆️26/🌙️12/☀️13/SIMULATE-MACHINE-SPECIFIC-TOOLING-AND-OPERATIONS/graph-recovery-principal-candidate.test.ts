import {expect,test} from "bun:test";
import {resolve,dirname} from "node:path";
import {pathToFileURL} from "node:url";
const {plannedEdits}=await import("./stage-graph-recovery-principal.mjs");
const [gatePath,,gateSource]=plannedEdits.find(([path])=>path.endsWith("📨️graph-recovery/🟦️.ts"));
const linked=gateSource.replace(/from "(\.{1,2}\/[^"]+)"/g,(_match,path)=>'from '+JSON.stringify(pathToFileURL(resolve(dirname(gatePath),path)).href));
const {graphRecoveryInvocationAdmissionV1}=await import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(linked)).toString("base64"));
const routing=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")).href);
test("issued same-workspace authority is required for recovery",async()=>{
 const root=process.cwd(),caps={workspaceRoot:root};
 expect(()=>graphRecoveryInvocationAdmissionV1({capabilities:caps},["graph-recovery"],"1",root)).toThrow();
 const env=routing.createScriptProcessEnvelope({version:1,owner:"graph-recovery-test",maximumElapsedMilliseconds:10000},caps,Date.now());
 await routing.withScriptProcessEnvelope(env,async issued=>{
  expect(graphRecoveryInvocationAdmissionV1(issued,["graph-recovery"],"1",root)).toBe(true);
  expect(graphRecoveryInvocationAdmissionV1(issued,["graph-recovery"],undefined,root)).toBe(false);
  expect(graphRecoveryInvocationAdmissionV1(issued,["graph-recovery","extra"],"1",root)).toBe(false);
  expect(graphRecoveryInvocationAdmissionV1(issued,["graph-recovery"],"1",root+"-other")).toBe(false);
 });
});
