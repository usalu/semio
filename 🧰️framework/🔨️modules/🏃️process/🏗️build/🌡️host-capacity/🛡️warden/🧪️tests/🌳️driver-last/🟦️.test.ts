/** 🌳️ Contract (incident 2026-12-16, the dev driver of a playground held 1075 MB against a grant of 1024 MB and 1322 MB during a stage, and was ended at `swap-ceiling` as the only subject beyond its grant while its compile children ran within theirs): a subject is beyond its grant only past the band of the grant-over policy, and among subjects of one tier a driver (another subject runs below it) is ended after its children.
 * @see ../../🪓️memory-safety/🟦️.ts
 * @see ../../🟦️.ts `markWardenSubjectsV1` */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {decideHostWardenV1,HOST_WARDEN_POLICY_V1,HOST_WARDEN_TABLES_V1,markWardenSubjectsV1,type HostWardenHostV1,type HostWardenRowV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import {decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import fixture from "./🔣️.json";

const policy=HOST_WARDEN_POLICY_V1;
const host={totalMegabytes:16384,availableMegabytes:4058,swapUsedMegabytes:17186,swapOutMegabytesPerSecond:64,compressedMegabytes:6294,compressedOwnedMegabytes:840,pressure:"warn",swapFreeMegabytes:1245,swapVolumeFreeMegabytes:25221} as HostWardenHostV1;
const subject=(pid:number,kind:string,megabytes:number,elapsedSeconds:number,extra:Partial<HostWardenSubjectV1>={}):HostWardenSubjectV1=>({id:`p${pid}`,pid,kind,rank:50,elapsedSeconds,megabytes,suspended:false,suspendedSeconds:0,canSuspend:false,canCancel:true,...extra});
const row=(pid:number,parent:number,command:string):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:1024,stopped:false,elapsedSeconds:10,start:"s",command});
const ended=(subjects:HostWardenSubjectV1[])=>decideHostMemorySafetyV1(policy,host,subjects,{swapSustained:true}).terminate.map(victim=>victim.id);

test("the authored grant boundary agrees with the independent oracle",()=>{
 const oracle=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 expect(oracle.exitCode).toBe(0);
 expect(policy.grantOverMinimumMegabytes).toBe(fixture.marginMinimum);
 expect(policy.grantOverBasisPoints).toBe(fixture.marginBasisPoints);
 const actual=fixture.cases.map(item=>ended([subject(41850,"script",item.megabytes,3000,{grantMegabytes:fixture.grant,driver:true}),subject(1,"local-unit",900,200,{grantMegabytes:1500,capCritical:true})]).includes("p41850"));
 expect(actual).toEqual(fixture.cases.map(item=>item.cancel));
 expect(actual).toEqual(JSON.parse(oracle.stdout.toString()));
});

test("the subjects with another subject below them are marked as drivers, the leaves are not",()=>{
 const rows=[row(10,1,"bun ./script.ts dev playground"),row(11,10,"bun stage"),row(12,11,"cargo build"),row(13,12,"rustc a")];
 const marked=markWardenSubjectsV1(rows,[subject(10,"script",1,1),subject(12,"cargo",1,1),subject(13,"local-unit",1,1)],HOST_WARDEN_TABLES_V1);
 expect(marked.map(item=>[item.pid,item.driver===true])).toEqual([[10,true],[12,true],[13,false]]);
});

test("a driver 51 MB and 298 MB above its grant is within the band: neither the incident of run 26 nor that of run 23 ends it",()=>{
 for(const megabytes of [1075,1322])expect(ended([subject(41850,"script",megabytes,3000,{grantMegabytes:1024,driver:true}),subject(1,"local-unit",900,200,{grantMegabytes:1500,capCritical:true})])).toEqual([]);
});

test("a driver beyond the band is still ended when it is the only subject beyond its grant",()=>{
 expect(ended([subject(41850,"script",2107,3000,{grantMegabytes:768,driver:true}),subject(1,"local-unit",900,200,{grantMegabytes:1500,capCritical:true})])).toEqual(["p41850"]);
});

test("a driver and its children beyond their grants: the children go first, the driver last, whatever their build-criticality and age",()=>{
 const subjects=[subject(41850,"script",3000,9000,{grantMegabytes:1024,driver:true}),subject(1,"local-unit",2600,200,{grantMegabytes:1500,capCritical:true})];
 expect(ended(subjects)[0]).toBe("p1");
 expect(decideHostWardenV1(policy,{...host,availableMegabytes:300,pressure:"critical"} as HostWardenHostV1,subjects,{level:"calm",calmTicks:0}).actions.filter(action=>action.action==="cancel").map(action=>action.id)[0]).toBe("p1");
});
