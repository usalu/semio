/** 🏧️ Contract of the lane budget charge: the lane budget charges every running grant what the host gate charges it (`hostChargeViewV1`), not the memory it declared, so the two ledgers of the admission cannot disagree; the expectations come from an independent Python oracle over hand-authored fixtures, and a request the host gate admitted is no longer reported as waiting behind an earlier request when only its lane waits.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../🛤️lanes/🚪️admission/🟦️.ts */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {hostChargeViewV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1} from "../../🟦️.ts";
import {decideLaneAdmissionV1,hostLaneRowV1} from "../../🛤️lanes/🚪️admission/🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as readonly {charged:Record<string,number>;room:number;verdict:string;reason:string;grantMegabytes:number;declaredVerdict:string}[];})();
const policy=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,...fixture.memory,budgetBasisPoints:10000}});
const host:HostSampleV1={version:1,atMs:fixture.nowMs,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:9000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:100,openFilesMaximum:245760,attachedImages:null};
const ledgerOf=(grants:typeof fixture.cases[number]["grants"]):HostGrantV1[]=>grants.map(each=>({id:each.id+"xxxxxxxxxxxxxxxx",operation:"command",jobs:1,cpu:1,reservedMegabytes:each.reserved,admittedAtMs:fixture.nowMs-each.ageSeconds*1000,observedMegabytes:each.observed,pid:1,bootAtMs:0,priority:"batch",...each.retain?{retainReservation:true}:{}}) as HostGrantV1);

fixture.cases.forEach((row,index)=>{
 test("lane charge equals the oracle: "+row.name,()=>{
  const ledger=ledgerOf(row.grants),view=hostChargeViewV1(policy,host,ledger,fixture.nowMs),want=expected[index]!;
  const rows=ledger.map(grant=>hostLaneRowV1(grant,view));
  rows.forEach((grant,at)=>expect(grant.heldMegabytes,grant.id).toBe(want.charged[row.grants[at]!.id]!));
  const lane=decideLaneAdmissionV1({operation:"command",priority:"batch",rows,waiters:[],requestId:"request",nowMs:fixture.nowMs,needMegabytes:row.need,wantedMegabytes:row.wanted,budgetMegabytes:fixture.budgetMegabytes,waitedMilliseconds:0});
  expect(lane.decision).toMatchObject({lane:"general",verdict:want.verdict,reason:want.reason,grantMegabytes:want.grantMegabytes,roomMegabytes:want.room});
 });
});

test("the first case is the observed bug: the declared reservations would wait, the charge admits",()=>{
 expect(expected[0]!.declaredVerdict).toBe("wait");
 expect(expected[0]!.verdict).toBe("admit");
});

test("the gate charges the lane rows with the view the decision uses",()=>{
 const gate=readFileSync(fileURLToPath(new URL("../../🎫️gate/🟦️.ts",import.meta.url)),"utf8"),decision=readFileSync(fileURLToPath(new URL("../../📏️decision/🟦️.ts",import.meta.url)),"utf8");
 expect(gate).toContain("hostLaneRowV1(row,charges)");expect(gate).toContain("charges=hostChargeViewV1(policy,host,ledger,at)");
 expect(gate).toContain("laneDeferred=true");
 expect(decision).toContain("host=admissionHostV1(policy,sampled)");expect(decision).toContain("}=hostChargeViewV1(policy,host,ledger,nowMs)");
});
