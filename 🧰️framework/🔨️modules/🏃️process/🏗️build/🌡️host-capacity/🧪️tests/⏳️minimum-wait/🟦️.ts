import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./minimum-wait.json";
import policyFixture from "../🧫️fixtures/🔣️.json";
import {readHostCapacityPolicyV1,type HostRequestV1,type HostSampleV1} from "../../🟦️.ts";
import {hostWaitingLineV1} from "../../🎫️gate/🟦️.ts";

test("wait diagnostics use the request minimum and eventual floor",()=>{
 const db=new Database(":memory:"),policy=readHostCapacityPolicyV1(policyFixture.policy),request:HostRequestV1={id:"minwait000000001",operation:"graph-plan",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:fixture.wanted,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:fixture.minimum,floorMegabytes:fixture.floor};
 const host:HostSampleV1={version:1,atMs:0,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:5000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:null,openFilesMaximum:null,attachedImages:null};
 for(const [index,reachable] of fixture.reachable.entries()){
  const oracle=db.query("select min(?1,case when ?5 < ?2 or ?6 >= 60000 then ?4 else ?2 end,?3) as need, min(?1,?2,?3,?4)>?5 as unreachable").get(fixture.wanted,fixture.minimum,14336,fixture.floor,reachable,fixture.ages[index]) as {need:number;unreachable:number};
  const evaluation={floorMegabytes:2048,unrealizedMegabytes:0,headroomMegabytes:fixture.spare,laneMegabytes:fixture.lane,chargedMegabytes:fixture.charge,binding:"available" as const,loadRoom:null,reachableMegabytes:reachable,decisions:[{id:request.id,verdict:"wait" as const,jobs:0,reservedMegabytes:0,reason:"memory" as const}]};
  for(const language of ["en","de"] as const){const line=hostWaitingLineV1(language,request,host,evaluation,0,1,policy,[],[{request,pid:1,startMs:1,arrivedAtMs:0}],fixture.ages[index]!);expect(line).toContain(oracle.need+" MB");expect(oracle.need).toBe(fixture.need[index]);expect(line).not.toContain("{lane}");expect(line).not.toContain("{charge}");expect(line).toContain("100 MB");expect(line).toContain("200 MB");expect(line.includes(language==="en"?"this host can provide now":"dieser Rechner jetzt liefern kann")).toBe(Boolean(oracle.unreachable));expect(Boolean(oracle.unreachable)).toBe(fixture.unreachable[index]);}
 }db.close();
});
