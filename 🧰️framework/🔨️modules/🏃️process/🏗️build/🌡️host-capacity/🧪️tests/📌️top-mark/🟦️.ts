/** 📌️ Contract: a request that `repo scheduler prioritize` marks is served before every other class and never overtaken while it waits for memory. Freed memory stays for it: no other request starts (apart from the light lane and the requests that run inside the grant of a running holder), only the growth bookings of running work still pass it (a running build gets the memory of its next unit first), and a marked request that can never fit the machine budget holds nothing back. The marks are applied by the TypeScript gate, by the native roster and by the status read alike.
 * @see ./🐍️.py the independent oracle
 * @see ./🦀️.rs the Rust decision and the native roster
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`applyHostTopMarksV1`, `evaluateHostCapacityV1`) */
import {expect,test} from "bun:test";
import {applyHostTopMarksV1,evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {fileURLToPath} from "node:url";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const now=1000000000,policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:object}).hostCapacity);
type Row=(typeof fixture)["cases"][number];
const setup=(row:Row)=>{
 const ledger:HostGrantV1[]=fixture.grants.map(grant=>({id:grant.id,operation:"command",jobs:1,cpu:1,reservedMegabytes:grant.reservedMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:null,priority:"batch",pid:1,startMs:1,bootAtMs:0}));
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const queue:HostWaiterV1[]=row.waiters.map((entry,at)=>{const own=entry as typeof entry&{label?:string;growthOf?:string;holder?:string;quiet?:boolean};return{request:{id:entry.id,operation:own.growthOf!==undefined?"cargo-growth":"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,perJobMegabytes:0,cpuPerJob:1,...own.quiet===true?{quiet:true}:{},...own.label!==undefined?{label:own.label}:{},...own.growthOf!==undefined?{label:`unit-growth:${own.growthOf}`}:{},...own.holder!==undefined?{elastic:true,essential:true,holder:own.holder,label:"inner"}:{}},arrivedAtMs:now-entry.waitedSeconds*1000,pid:at+2,startMs:1} as HostWaiterV1;});
 return{ledger,host,queue};
};

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle,pinnedPolicyFileV1()]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as string[][];})();

test("the shared vectors are what the independent Python oracle derives from the contract",()=>{
 expect(expected.length).toBe(fixture.cases.length);
 fixture.cases.forEach((row,at)=>expect([...row.admitted].sort(),row.name).toEqual(expected[at]));
});

test("every request that starts, once the live marks are applied, equals the shared vector",()=>{
 for(const row of fixture.cases){
  const {ledger,host,queue}=setup(row),started=evaluateHostCapacityV1(policy,host,ledger,applyHostTopMarksV1(queue,row.marks),now).decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id).sort();
  expect(started,row.name).toEqual([...row.admitted].sort());
 }
});

test("a mark names a request by id, session, label or inherited token and never changes a lent request",()=>{
 const {queue}=setup(fixture.cases[0]!),base=queue[0]!;
 const named=(overrides:object,marks:string[])=>applyHostTopMarksV1([{...base,...overrides} as HostWaiterV1],marks)[0]!.request.priority;
 expect(named({},[base.request.id])).toBe("top");
 expect(named({session:"s1"},["s1"])).toBe("top");
 expect(named({request:{...base.request,label:"build:x"}},["build:x"])).toBe("top");
 expect(named({request:{...base.request,inherit:"token-1"}},["token-1"])).toBe("top");
 expect(named({request:{...base.request,priority:"lent"}},[base.request.id])).toBe("lent");
 expect(named({},["nobody"])).toBe("batch");
});
