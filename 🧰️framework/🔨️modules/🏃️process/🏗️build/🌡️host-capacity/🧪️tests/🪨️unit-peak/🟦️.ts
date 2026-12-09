/** 🪨️ Contract: the ledger never charges a grant under its measured unit peak plus margin (a shrunk charge cannot free what a later rustc spike needs), no admission starts while the warden holds subjects, and compressed memory counts fully and swap pressure counts for admission; charges equal an independent Python model, the verdicts equal the Rust twin.
 * @see ./🐍️.py
 * @see ./🧫️fixtures.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {admissionHostV1,committedHostMegabytesV1,decideHostCapacityV1,describeHostReasonV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import buildPolicyFull from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
const {lightLane:_lane,...laneless}=buildPolicyFull.hostCapacity,buildPolicy={...buildPolicyFull,hostCapacity:laneless};
import fixture from "./🧫️fixtures.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const shipped=(buildPolicy as unknown as {hostCapacity:{memory:Record<string,unknown>}}).hostCapacity,policy=readHostCapacityPolicyV1(shipped);
const {pressureCharge:_charge,unitPeak:_peak,...plainMemory}=shipped.memory,plain=readHostCapacityPolicyV1({...shipped,memory:plainMemory});
const {maximumBasisPoints:_cap,...uncappedCharge}=(shipped.memory as {pressureCharge:Record<string,unknown>}).pressureCharge,uncapped=readHostCapacityPolicyV1({...shipped,memory:{...shipped.memory,pressureCharge:uncappedCharge}});
const host=(over:Record<string,unknown>={}):HostSampleV1=>({...fixture.host,...over} as never),waiter=(perJob?:number):HostWaiterV1=>({...fixture.waiter,request:{...fixture.waiter.request,...perJob===undefined?{}:{perJobMegabytes:perJob}}} as never);
const verdict=(rules:typeof policy,sample:HostSampleV1,ledger:readonly HostGrantV1[],perJob?:number)=>{const row=decideHostCapacityV1(rules,sample,ledger,[waiter(perJob)],fixture.host.atMs).decisions[0]!;return{verdict:row.verdict,reason:row.reason};};

test("every charge equals the independent oracle and the vectors",()=>{
 const done=Bun.spawnSync([python,"-I",oracle]);
 if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));
 const answers=JSON.parse(new TextDecoder().decode(done.stdout)) as number[];
 fixture.charges.forEach((row,index)=>{
  const grant={id:"cargo-1234",jobs:1,cpu:1,admittedAtMs:10000,pid:1,startMs:1,bootAtMs:1,...row.grant} as HostGrantV1;
  expect(answers[index],row.name).toBe(row.expected);
  expect(committedHostMegabytesV1(policy,grant,10000+row.ageMs),row.name).toBe(row.expected);
 });
});

test("a shrunk charge plus a unit spike leads to no over-admission",()=>{
 const base=fixture.spike.grant as HostGrantV1,carrying={...base,unitPeakMegabytes:fixture.spike.unitPeakMegabytes} as HostGrantV1,at=fixture.host.atMs;
 const bare={...base,admittedAtMs:at-1000000} as HostGrantV1,peaked={...carrying,admittedAtMs:at-1000000} as HostGrantV1;
 expect(verdict(policy,host(),[bare]),fixture.spike.name).toEqual(fixture.spike.withoutPeak);
 expect(verdict(policy,host(),[peaked]),fixture.spike.name).toEqual(fixture.spike.withPeak);
});

test("while the warden holds a subject suspended or flapped nothing new is admitted, and the reason is worded in both languages",()=>{
 const sample=(over:Record<string,unknown>)=>host({...fixture.held.hostOverride,...over});
 expect(verdict(policy,sample({}),[],1024)).toEqual(fixture.held.free);
 expect(verdict(policy,sample({wardenHeldSubjects:fixture.held.held.wardenHeldSubjects}),[],1024)).toEqual({verdict:fixture.held.held.verdict,reason:fixture.held.held.reason});
 expect(verdict(policy,sample({wardenHeldSubjects:0}),[],1024)).toEqual({verdict:fixture.held.none.verdict,reason:fixture.held.none.reason});
 expect(describeHostReasonV1("en","warden-held").toLowerCase()).toContain(fixture.held.englishNeedle);
 expect(describeHostReasonV1("de","warden-held")).toContain(fixture.held.germanNeedle);
});

test("compressed memory counts fully and swap pressure counts for admission, as the Rust twin",()=>{
 for(const row of fixture.pressure){
  const sample=host(row.hostOverride);
  expect(admissionHostV1(uncapped,sample).availableMegabytes,row.name).toBe(row.admittedAvailable);
  expect(verdict(plain,sample,[fixture.busy as unknown as HostGrantV1],row.perJobMegabytes).verdict,row.name).toBe(row.plain);
  expect(verdict(uncapped,sample,[fixture.busy as unknown as HostGrantV1],row.perJobMegabytes).verdict,row.name).toBe(row.charged);
  expect(verdict(uncapped,sample,[],row.perJobMegabytes).verdict,"progress: "+row.name).toBe(row.idle);
 }
});

test("the charge is capped at the declared share of the physical memory, so parked swap never reads as no memory at all",()=>{
 expect((shipped.memory as {pressureCharge:{maximumBasisPoints:number}}).pressureCharge.maximumBasisPoints).toBe(750);
 expect(admissionHostV1(policy,host(fixture.cap.hostOverride)).availableMegabytes,fixture.cap.name).toBe(fixture.cap.admittedAvailable);
 expect(verdict(policy,host(fixture.cap.hostOverride),[fixture.busy as unknown as HostGrantV1],fixture.cap.perJobMegabytes).verdict,"busy: "+fixture.cap.name).toBe(fixture.cap.charged);
 expect(verdict(policy,host(fixture.cap.hostOverride),[],fixture.cap.perJobMegabytes).verdict,"idle: "+fixture.cap.name).toBe(fixture.cap.idle);
});

test("the growth of a grant's own unit counts the unrealized reservation of that grant as room, a stranger does not",()=>{
 const growth=fixture.growth,ask=(extra:Record<string,unknown>)=>({...fixture.waiter,request:{...fixture.waiter.request,perJobMegabytes:growth.perJobMegabytes,operation:"cargo-growth",...extra}}) as unknown as HostWaiterV1;
 const decide=(extra:Record<string,unknown>)=>{const row=decideHostCapacityV1(policy,host(growth.hostOverride),[growth.grant as unknown as HostGrantV1],[ask(extra)],fixture.host.atMs).decisions[0]!;return{verdict:row.verdict,reason:row.reason};};
 expect(decide({id:growth.growth.id,label:growth.growth.label}),growth.name).toEqual(growth.growthVerdict);
 expect(decide({id:growth.stranger.id}),growth.name).toEqual(growth.strangerVerdict);
});
