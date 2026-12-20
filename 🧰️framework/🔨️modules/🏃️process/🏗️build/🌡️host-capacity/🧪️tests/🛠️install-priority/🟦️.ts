/** 🛠️ Contract: the install class (`request.install`, the single-flight rebuild of the repo binary) is served first and counts the reserved-but-unobserved memory of the ledger as reclaimable, so ordinary queued work cannot starve it; an ordinary request of the same size still waits. The decisions equal the shared vectors, which are derived by the independent Python oracle, and the Rust evaluator checks them as well.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`hostInstallTopV1`) */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {evaluateHostCapacityV1,hostInstallTopV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {fileURLToPath} from "node:url";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const now=1000000000,policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:object}).hostCapacity);
const setup=(row:(typeof fixture)["cases"][number])=>{
 const ledger:HostGrantV1[]=row.grants.map((grant,at)=>({id:`grant${at}xxxxxxxx`,operation:"command",jobs:1,cpu:1,reservedMegabytes:grant.reservedMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:null,..."footprintUnknown" in grant&&grant.footprintUnknown?{footprintUnknown:true as const}:{},priority:"batch",pid:1,startMs:1,bootAtMs:0}));
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const queue:HostWaiterV1[]=row.waiters.map((entry,at)=>({request:{id:entry.id,operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,perJobMegabytes:0,cpuPerJob:1,...entry.install?{install:true}:{}},arrivedAtMs:now-entry.waitedSeconds*1000,pid:at+1,startMs:1}));
 return{ledger,host,queue};
};

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle,pinnedPolicyFileV1()]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as string[][];})();

test("the shared vectors are what the independent Python oracle derives from the contract",()=>{
 expect(expected.length).toBe(fixture.cases.length);
 fixture.cases.forEach((row,at)=>expect([...row.admitted].sort(),row.name).toEqual(expected[at]));
});

test("every request that starts equals the shared vector",()=>{
 for(const row of fixture.cases){
  const {ledger,host,queue}=setup(row),started=evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id).sort();
  expect(started,row.name).toEqual([...row.admitted].sort());
 }
});

test("an install request becomes top and nothing else changes",()=>{
 const {queue}=setup(fixture.cases[1]!),marked=hostInstallTopV1(queue);
 expect(marked.map(waiter=>waiter.request.priority)).toEqual(["batch","top"]);
 expect(hostInstallTopV1([queue[0]!])).toEqual([queue[0]!]);
});

test("the request schema admits the install class marker",()=>{
 const validator=new Ajv({strict:true,allowUnionTypes:true}).addKeyword("x-contract").addSchema(schema).compile({$ref:schema.$id+"#/definitions/Request"});
 const {queue}=setup(fixture.cases[1]!);
 const request={...queue[1]!.request,id:"installer"};
 expect(validator(request),JSON.stringify(validator.errors)).toBe(true);
 expect(validator({...request,install:"true"})).toBe(false);
});

test("a loaded host cuts an ordinary request to the jobs the load allows but never the install request, whose nested cargo would otherwise compile on one core",()=>{
 const row=fixture.loadCase,host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:row.cores,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:row.load,openFiles:1000,openFilesMaximum:245760,attachedImages:null},[]);
 const asks=(install:boolean):HostWaiterV1[]=>[{request:{id:install?"install":"ordinary",operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:row.jobs,fixedMegabytes:row.megabytes,perJobMegabytes:0,cpuPerJob:1,...install?{install:true}:{}},arrivedAtMs:now-1000,pid:1,startMs:1}];
 const jobsOf=(install:boolean)=>evaluateHostCapacityV1(policy,host,[],asks(install),now).decisions.find(decision=>decision.verdict==="admit")?.jobs;
 expect(jobsOf(false)).toBe(row.ordinaryJobs);
 expect(jobsOf(true)).toBe(row.installJobs);
});
