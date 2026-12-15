/** 🪨️ Contract: the ledger never charges a grant under its measured unit peak plus margin (a shrunk charge cannot free what a later rustc spike needs), no admission starts while the warden holds subjects, and compressed memory counts fully and swap pressure counts for admission; charges equal an independent Python model, the verdicts equal the Rust twin.
 * @see ./🐍️.py
 * @see ./🧫️fixtures.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {admissionHostV1,committedHostMegabytesV1,decideHostCapacityV1,evaluateHostCapacityV1,hostFloorMegabytesV1,describeHostReasonV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import buildPolicyFull from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
const {lightLane:_lane,...laneless}=buildPolicyFull.hostCapacity,buildPolicy={...buildPolicyFull,hostCapacity:laneless};
import {hostWaitingLineV1} from "../../🎫️gate/🟦️.ts";
import fixture from "./🧫️fixtures.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const shipped=(buildPolicy as unknown as {hostCapacity:{memory:Record<string,unknown>}}).hostCapacity,policy=readHostCapacityPolicyV1(shipped);
const {pressureCharge:_charge,unitPeak:_peak,...plainMemory}=shipped.memory,plain=readHostCapacityPolicyV1({...shipped,memory:plainMemory});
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
 expect(verdict(policy,host(),[bare]) as unknown,fixture.spike.name).toEqual(fixture.spike.withoutPeak);
 expect(verdict(policy,host(),[peaked]) as unknown,fixture.spike.name).toEqual(fixture.spike.withPeak);
});

test("while the warden holds a subject suspended or flapped nothing new is admitted, and the reason is worded in both languages",()=>{
 const sample=(over:Record<string,unknown>)=>host({...fixture.held.hostOverride,...over});
 expect(verdict(policy,sample({}),[],1024) as unknown).toEqual(fixture.held.free);
 expect(verdict(policy,sample({wardenHeldSubjects:fixture.held.held.wardenHeldSubjects}),[],1024) as unknown).toEqual({verdict:fixture.held.held.verdict,reason:fixture.held.held.reason});
 expect(verdict(policy,sample({wardenHeldSubjects:0}),[],1024) as unknown).toEqual({verdict:fixture.held.none.verdict,reason:fixture.held.none.reason});
 expect(describeHostReasonV1("en","warden-held").toLowerCase()).toContain(fixture.held.englishNeedle);
 expect(describeHostReasonV1("de","warden-held")).toContain(fixture.held.germanNeedle);
});

test("compressed memory counts fully and swap pressure counts for admission, as the Rust twin",()=>{
 for(const row of fixture.pressure){
  const sample=host(row.hostOverride);
  expect(admissionHostV1(policy,sample).availableMegabytes,row.name).toBe(row.admittedAvailable);
  expect(verdict(plain,sample,[fixture.busy as unknown as HostGrantV1],row.perJobMegabytes).verdict as unknown,row.name).toBe(row.plain);
  expect(verdict(policy,sample,[fixture.busy as unknown as HostGrantV1],row.perJobMegabytes).verdict as unknown,row.name).toBe(row.charged);
  expect(verdict(policy,sample,[],row.perJobMegabytes).verdict as unknown,"progress: "+row.name).toBe(row.idle);
 }
});

test("the growth of a grant's own unit counts the unrealized reservation of that grant as room, a stranger does not",()=>{
 const growth=fixture.growth,ask=(extra:Record<string,unknown>)=>({...fixture.waiter,request:{...fixture.waiter.request,perJobMegabytes:growth.perJobMegabytes,operation:"cargo-growth",...extra}}) as unknown as HostWaiterV1;
 const decide=(extra:Record<string,unknown>)=>{const row=decideHostCapacityV1(policy,host(growth.hostOverride),[growth.grant as unknown as HostGrantV1],[ask(extra)],fixture.host.atMs).decisions[0]!;return{verdict:row.verdict,reason:row.reason};};
 expect(decide({id:growth.growth.id,label:growth.growth.label}) as unknown,growth.name).toEqual(growth.growthVerdict);
 expect(decide({id:growth.stranger.id}) as unknown,growth.name).toEqual(growth.strangerVerdict);
});

const {maximumBasisPoints:_cap,...uncappedCharge}=shipped.memory.pressureCharge as Record<string,number>,uncappedPolicy=readHostCapacityPolicyV1({...shipped,memory:{...shipped.memory,pressureCharge:uncappedCharge}});

test("the gate log: the charge is capped so the host keeps its memory, the oldest request that fits runs and the wait line adds up",()=>{
 const log=fixture.gateLog,sample=host(log.hostOverride),rows=[log.older,log.newer],waiters=rows.map(row=>({...waiter(row.perJobMegabytes),arrivedAtMs:row.arrivedAtMs,request:{...waiter(row.perJobMegabytes).request,id:row.id}}) as HostWaiterV1);
 const floor=hostFloorMegabytesV1(policy,sample),busy=[fixture.busy as unknown as HostGrantV1],decide=(rules:typeof policy,ledger:readonly HostGrantV1[])=>evaluateHostCapacityV1(rules,sample,ledger,waiters,fixture.host.atMs);
 const verdicts=(evaluation:ReturnType<typeof decide>)=>Object.fromEntries(evaluation.decisions.map(row=>[row.id,{verdict:row.verdict,reason:row.reason}]));
 const line=(rules:typeof policy,language:"en"|"de",evaluation:ReturnType<typeof decide>,at:number)=>hostWaitingLineV1(language,waiters[at]!.request,sample,evaluation,1,(fixture.host.atMs-waiters[at]!.arrivedAtMs)/1000,rules,busy,waiters,fixture.host.atMs);
 expect(sample.availableMegabytes-floor).toBe(log.rawRoomMegabytes);
 const capped=log.capped,shipped=decide(policy,busy);
 expect(admissionHostV1(policy,sample).availableMegabytes).toBe(capped.admittedAvailable);
 expect(sample.availableMegabytes-admissionHostV1(policy,sample).availableMegabytes).toBe(capped.chargedMegabytes);
 expect(verdicts(decide(policy,[])) as unknown,"an idle host never starts below the floor: the oldest request that fits the raw room runs, the older one that does not keeps waiting for memory").toEqual({[log.older.id]:{verdict:"wait",reason:"memory"},[log.newer.id]:{verdict:"admit",reason:"fits"}});
 expect(verdicts(shipped) as unknown).toEqual(capped.verdicts);
 expect(shipped.headroomMegabytes).toBe(capped.spareMegabytes);
 expect(line(policy,"en",shipped,0).startsWith(capped.line.en),line(policy,"en",shipped,0)).toBe(true);
 const free=log.uncapped;
 expect(admissionHostV1(uncappedPolicy,sample).availableMegabytes).toBe(free.admittedAvailable);
 expect(sample.availableMegabytes-admissionHostV1(uncappedPolicy,sample).availableMegabytes).toBe(free.chargedMegabytes);
 const idle=decide(uncappedPolicy,[]),charged=decide(uncappedPolicy,busy);
 expect(verdicts(idle) as unknown).toEqual({"exec-4096":free.idle["exec-4096"],"command-993":{verdict:"admit",reason:"fits"}});
 expect(idle.decisions.find(row=>row.id==="command-993")!.trace!.spareMegabytes).toBe(free.idle["command-993"].spare);
 expect(verdicts(charged) as unknown).toEqual(free.busy);
 expect(charged.headroomMegabytes).toBe(-floor);
 for(const language of ["en","de"] as const)expect(line(uncappedPolicy,language,charged,1).startsWith(free.lines[language]),line(uncappedPolicy,language,charged,1)).toBe(true);
});
