/** 🪆️ Contract: a request that waits at the machine while an ancestor process holds a grant draws its memory from that grant (`nestedIn`) instead of the shared budget, and admissions that all wait behind running grants that themselves wait for admission are no longer left to wait for ever past the wait limit: the youngest of them is refused with the retryable live-tree exit 75 in both languages. The pure rules equal an independent Python model over the language-agnostic fixture.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {formatHostCapacityErrorV1,formatHostCapacityV1,creditHostRequestV1,hostNestedLeaseV1,hostTreeResidentMegabytesV1,newHostCapacityIdV1,readHostCapacityPolicyV1,resolveHostWaitDeadlockV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostGrantV1,type HostRequestV1,type HostSampleV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {leases:Record<string,unknown>;deadlocks:Record<string,unknown>};})();
const base=readHostCapacityPolicyV1(decisionFixture.policy);
const policy=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,budgetBasisPoints:10000},load:{...decisionFixture.policy.load,overrideAfterMilliseconds:120000},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000,deadlineBatchMilliseconds:1000,nestedLeaseBasisPoints:10000}});
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:16000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10});
const control=(signal:AbortSignal=new AbortController().signal)=>({signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const request=(megabytes:number,label:string):HostRequestV1=>({id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:megabytes,label});
const options=(directory:string,asked:HostRequestV1,over:Partial<HostCapacityOptionsV1>={}):HostCapacityOptionsV1=>({directory,policy,request:asked,control:control(),environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:host(),swappedOutMegabytes:0}),...over});
const fresh=()=>{const directory=mkdtempSync(join(tmpdir(),"nl-"));roots.push(directory);return directory;};

test("the cases reach a lease, no lease, a refusal and no refusal",()=>{
 expect(fixture.leases.some(row=>row.expect!==null)).toBe(true);
 expect(fixture.leases.some(row=>row.expect===null)).toBe(true);
 expect(fixture.deadlocks.some(row=>row.expect.kind==="refuse")).toBe(true);
 expect(fixture.deadlocks.some(row=>row.expect.kind==="none")).toBe(true);
});

for(const row of fixture.leases)test(`nested lease: ${row.name}`,()=>{
 const asked=row.share===null?base:readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,nestedLeaseBasisPoints:row.share}});
 const got=hostNestedLeaseV1(asked,{request:row.request,ancestors:row.ancestors as HostGrantV1[],ledger:row.ledger as HostGrantV1[]})??null;
 expect(got).toEqual(row.expect);
 expect(expected.leases[row.name]).toEqual(row.expect);
});

for(const row of fixture.deadlocks)test(`wait deadlock: ${row.name}`,()=>{
 expect<unknown>(resolveHostWaitDeadlockV1({nowMs:row.nowMs,limitMilliseconds:row.limitMilliseconds,ledger:row.ledger as HostGrantV1[],waiters:row.waiters})).toEqual(row.expect);
 expect(expected.deadlocks[row.name]).toEqual(row.expect);
});

test("a policy without a limit never finds a deadlock",()=>{
 const row=fixture.deadlocks[0]!;
 expect(resolveHostWaitDeadlockV1({nowMs:row.nowMs,limitMilliseconds:Infinity,ledger:row.ledger as HostGrantV1[],waiters:row.waiters})).toEqual({kind:"none"});
});

test("the refusal and the lease line speak both languages and the exit is the retryable one of the schema",()=>{
 const values={operation:"run",seconds:395,limit:300,holders:"run, component"};
 expect(formatHostCapacityErrorV1("en","capacityDeadlock",values)).toContain("exit 75");
 expect(formatHostCapacityErrorV1("de","capacityDeadlock",values)).toContain("Exit 75");
 expect(formatHostCapacityV1("en","nestedLease",{operation:"run",holder:"outer",reserved:512,granted:4679,jobs:1})).toContain("runs inside the grant of outer");
 expect(formatHostCapacityV1("de","nestedLease",{operation:"run",holder:"outer",reserved:512,granted:4679,jobs:1})).toContain("läuft in der Zusage von outer");
 expect(schema.definitions.Protocol.const.retryableExitCode).toBe(75);
 expect(schema.definitions.Protocol.const.retryableRefusals).toContain("capacityDeadlock");
});

test("a nested request that would wait behind the grant of its parent process runs inside that grant and is recorded as a lease",async()=>{
 const directory=fresh(),outer=request(8000,"outer"),nested=request(6553,"nested"),started=Date.now();
 await withHostCapacityV1(options(directory,outer),async()=>{
  const lines:string[]=[];
  await withHostCapacityV1(options(directory,nested,{ppid:process.pid,write:line=>lines.push(line)}),async handle=>{
   const row=JSON.parse(readFileSync(join(directory,"grants",nested.id+".json"),"utf8")) as HostGrantV1;
   expect(row.nestedIn).toBe(outer.id);
   expect(handle.reservedMegabytes).toBe(6553);
  });
  expect(lines.join("\n")).toContain("runs inside the grant of outer");
 });
 expect(Date.now()-started).toBeLessThan(5000);
});

const roomy=():Partial<HostCapacityOptionsV1>=>({sample:async()=>({host:{...host(),availableMegabytes:6400},swappedOutMegabytes:0})});

test("a child larger than the grant of its parent is credited with what the idle parent does not use: it needs only the difference and is admitted when the host has room for it",async()=>{
 const directory=fresh(),outer=request(512,"outer"),child=request(2048,"child"),started=Date.now();
 await withHostCapacityV1(options(directory,outer,roomy()),async()=>{
  await withHostCapacityV1(options(directory,child,{...roomy(),ppid:process.pid,resident:async()=>0}),async handle=>{
   const row=JSON.parse(readFileSync(join(directory,"grants",child.id+".json"),"utf8")) as HostGrantV1;
   expect(row.reservedMegabytes+512,"the child holds the difference, its parent the rest").toBe(2048);
   expect(handle.reservedMegabytes).toBeLessThanOrEqual(2048-512);
  });
 });
 expect(Date.now()-started).toBeLessThan(5000);
});

test("a busy parent whose resident memory is close to its grant lends nothing: the child waits for room on the host",async()=>{
 const directory=fresh(),outer=request(512,"outer"),child=request(2048,"child"),abort=new AbortController(),tight=():Partial<HostCapacityOptionsV1>=>({sample:async()=>({host:{...host(),availableMegabytes:6400},swappedOutMegabytes:0})});
 await withHostCapacityV1(options(directory,outer,tight()),async()=>{
  const waiting=withHostCapacityV1(options(directory,child,{...tight(),ppid:process.pid,resident:async()=>512,control:control(abort.signal)}),async()=>"admitted");
  const outcome=await Promise.race([waiting.then(()=>"admitted",error=>String(error.message)),new Promise<string>(done=>setTimeout(()=>done("still waiting"),1200))]);
  abort.abort(new Error("stop"));await waiting.catch(()=>undefined);
  expect(outcome).toBe("still waiting");
 });
},30000);

test("the same child with the same tight host is admitted once its parent is idle: the credit follows what the parent uses now",async()=>{
 const directory=fresh(),outer=request(512,"outer"),child=request(2048,"child"),tight=():Partial<HostCapacityOptionsV1>=>({sample:async()=>({host:{...host(),availableMegabytes:6400},swappedOutMegabytes:0})});
 await withHostCapacityV1(options(directory,outer,tight()),async()=>{
  await withHostCapacityV1(options(directory,child,{...tight(),ppid:process.pid,resident:async()=>0}),async()=>undefined);
 });
},30000);

test("the resident memory of an ancestor leaves out the tree of the child that asks",()=>{
 const rows=[{pid:10,ppid:1,kilobytes:204800},{pid:11,ppid:10,kilobytes:102400},{pid:12,ppid:10,kilobytes:1048576},{pid:13,ppid:12,kilobytes:524288},{pid:20,ppid:1,kilobytes:999999}];
 expect(hostTreeResidentMegabytesV1(rows,10,12)).toBe(300);
 expect(hostTreeResidentMegabytesV1(rows,10,99)).toBe(Math.ceil((204800+102400+1048576+524288)/1024));
});

test("a child whose difference to the grant of its parent does not fit the host is still refused",async()=>{
 const directory=fresh(),outer=request(8000,"outer");
 await withHostCapacityV1(options(directory,outer),async()=>{
  await expect(withHostCapacityV1(options(directory,request(20000,"nested"),{ppid:process.pid}),async()=>undefined)).rejects.toThrow();
 });
});

test("the credit lowers the fixed memory first, then the memory of the jobs, and never below zero",()=>{
 const asked={...request(2048,"x"),fixedMegabytes:1000,perJobMegabytes:1048,minimumJobs:1,preferredJobs:1,minimumMegabytes:2048};
 expect(creditHostRequestV1(asked,512)).toMatchObject({fixedMegabytes:488,perJobMegabytes:1048,minimumMegabytes:1536});
 expect(creditHostRequestV1(asked,1500)).toMatchObject({fixedMegabytes:0,perJobMegabytes:548,minimumMegabytes:548});
 expect(creditHostRequestV1(asked,9999)).toMatchObject({fixedMegabytes:0,perJobMegabytes:0,minimumMegabytes:0});
 expect(creditHostRequestV1(asked,0)).toEqual(asked);
});

test("admissions that wait behind a grant that waits for them past the wait limit are refused one at a time, the youngest first, with exit 75",async()=>{
 const directory=fresh(),tree=()=>new Set([process.pid]),refusedOrder:string[]=[];
 const asked=(label:string)=>withHostCapacityV1(options(directory,request(8000,label),{ancestryOf:tree}),async()=>"admitted").then(()=>undefined,error=>{refusedOrder.push(label);return error as {refusal?:string;exitCode?:number;texts?:{en:string;de:string}};});
 await withHostCapacityV1(options(directory,request(8000,"holder")),async()=>{
  const older=asked("older");
  await new Promise(done=>setTimeout(done,60));
  const younger=asked("younger");
  const [first,second]=[await younger,await older];
  for(const refused of [first,second]){
   expect(refused?.refusal).toBe("capacityDeadlock");
   expect(refused?.exitCode).toBe(75);
   expect(refused?.texts?.en).toContain("exit 75");
   expect(refused?.texts?.de).toContain("Exit 75");
  }
  expect([...refusedOrder].sort(),"both are refused, one at a time; the victim order itself is proven by the pure deadlock vectors above, because the order of the two rejections reaching a caller also depends on how long each cleanup takes").toEqual(["older","younger"]);
 });
},30000);

test("a holder that is no ancestor of any waiter keeps the wait going past the limit",async()=>{
 const directory=fresh(),abort=new AbortController();
 await withHostCapacityV1(options(directory,request(8000,"holder")),async()=>{
  const waiting=withHostCapacityV1(options(directory,request(8000,"waiter"),{ancestryOf:()=>new Set([1]),control:control(abort.signal)}),async()=>"admitted");
  const outcome=await Promise.race([waiting.then(()=>"admitted",error=>String(error.message)),new Promise<string>(done=>setTimeout(()=>done("still waiting"),1600))]);
  abort.abort(new Error("stop"));await waiting.catch(()=>undefined);
  expect(outcome).toBe("still waiting");
 });
},30000);
