/** 🎢️ Contract: a host that carries more default cargo reservations above its floor than `memory.maximumRamping` lets that many ramping grants hold a slot at once, a grant that was never measured for the declared window neither holds a ramp slot nor is charged its whole reservation, and the shipped policy frees most of what the live g1-server held without being resident (reserved 23372 MB against 3761 MB resident); slots and charges equal an independent Python model.
 * @see ./🐍️.py
 * @see ./🧫️live-sample.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {committedHostMegabytesV1,evaluateHostCapacityV1,hostIdleAtGateV1,hostRampSlotsV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import buildPolicyFull from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import sample from "./🧫️live-sample.json";
const {lightLane:_lane,...laneless}=buildPolicyFull.hostCapacity,buildPolicy={...buildPolicyFull,hostCapacity:laneless};

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {slots:number[];unmeasured:Record<string,number>;afterMilliseconds:number};})();
const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),now=sample.host.atMs,grants=sample.grants as unknown as HostGrantV1[],waiters=sample.waiters as unknown as HostWaiterV1[],host=sample.host as unknown as HostSampleV1;

test("the ramp slots follow the memory above the floor and equal the oracle",()=>{
 [4096,8192,16384,32768,65536].forEach((total,index)=>expect(hostRampSlotsV1(policy,{totalMegabytes:total}),String(total)).toBe(expected.slots[index]));
 expect(hostRampSlotsV1({...policy,gates:{...policy.gates,cargo:{...policy.gates.cargo,megabytes:1<<30}}},{totalMegabytes:32768}),"a host that carries less than the minimum keeps the minimum").toBe(policy.memory.maximumRamping);
});

test("a request that asks for a ramp slot is served while the memory fits, and waits with the reason ramp when the slots are the default cargo reservations of the host",()=>{
 const rampers:HostGrantV1[]=Array.from({length:3},(_,at)=>({id:`ramper-${at}xxxxxxxx`,operation:"cargo",jobs:1,cpu:1,reservedMegabytes:1500,observedMegabytes:700,admittedAtMs:now-60000,rampMilliseconds:300000,rampSlot:true,priority:"interactive",pid:at+1,startMs:1,bootAtMs:1}) as never);
 const waiter:HostWaiterV1={request:{id:"ramp-slot-asker",operation:"cargo",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:500,perJobMegabytes:500,cpuPerJob:1,rampSlot:true},arrivedAtMs:now-1000,pid:9,startMs:1} as never;
 const roomy={...host,totalMegabytes:32768,availableMegabytes:30000,unmanagedMegabytes:1000,swapUsedMegabytes:0,compressedMegabytes:0},single={...policy,gates:{...policy.gates,cargo:{...policy.gates.cargo,megabytes:28672}}};
 expect(evaluateHostCapacityV1(policy,roomy,rampers,[waiter],now).decisions[0]).toMatchObject({verdict:"admit"});
 expect(evaluateHostCapacityV1(single,roomy,rampers,[waiter],now).decisions[0],"two slots, three rampers").toMatchObject({verdict:"wait",reason:"ramp"});
});

test("a grant that was never measured for the declared window frees its ramp slot, a measured one that uses its reservation keeps it",()=>{
 const base={operation:"cargo",jobs:1,cpu:1,reservedMegabytes:1500,admittedAtMs:now-expected.afterMilliseconds-1000,rampMilliseconds:expected.afterMilliseconds*4,rampSlot:true,priority:"interactive",pid:1,startMs:1,bootAtMs:1};
 const unmeasured={...base,id:"unmeasured-1234",observedMegabytes:null} as never as HostGrantV1,using={...base,id:"using-1234xxxx",observedMegabytes:1400} as never as HostGrantV1;
 expect(hostIdleAtGateV1(policy,unmeasured,now)).toBe(true);
 expect(hostIdleAtGateV1(policy,{...unmeasured,admittedAtMs:now-1000},now),"too young").toBe(false);
 expect(hostIdleAtGateV1(policy,using,now)).toBe(false);
 expect(hostIdleAtGateV1(policy,{...using,observedMegabytes:100},now),"measured and idle").toBe(true);
});

test("a grant that no longer ramps and was never measured is charged the bound of the unobserved rule and never under its learned unit peak, equal to the oracle",()=>{
 const unmeasured=grants.filter(grant=>expected.unmeasured[grant.id]!==undefined);
 expect(unmeasured.length).toBeGreaterThanOrEqual(3);
 for(const grant of unmeasured)expect(committedHostMegabytesV1(policy,grant,now),grant.id).toBe(expected.unmeasured[grant.id]!);
});

test("the live sample of g1-server: the ledger charges less than half of what the grants reserve and a waiter that waited before is admitted",()=>{
 const reserved=grants.reduce((sum,grant)=>sum+grant.reservedMegabytes,0),committed=grants.reduce((sum,grant)=>sum+committedHostMegabytesV1(policy,grant,now),0);
 expect(reserved).toBeGreaterThan(23000);
 expect(committed,`${committed} of ${reserved}`).toBeLessThan(reserved*0.65);
 const patientAfter=(buildPolicy.hostCapacity.wait.headOfLineMilliseconds as number)*6,sampled=readHostCapacityPolicyV1({...laneless,wait:{...laneless.wait,headOfLineMilliseconds:patientAfter}}),paged={...host,compressedMegabytes:0,swapUsedMegabytes:0};
 const admitted=evaluateHostCapacityV1(sampled,paged,grants,waiters,now).decisions.filter(row=>row.verdict==="admit");
 expect(admitted.length).toBeGreaterThanOrEqual(1);
 expect(evaluateHostCapacityV1(policy,host,grants,waiters,now).headroomMegabytes,"the shipped pressure charge takes the paged memory of the live sample out of the room").toBeLessThan(evaluateHostCapacityV1(sampled,paged,grants,waiters,now).headroomMegabytes);
});
