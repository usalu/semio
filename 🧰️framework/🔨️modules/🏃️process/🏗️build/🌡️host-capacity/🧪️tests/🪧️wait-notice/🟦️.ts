/** 🪧️ Contract: a waiting admission writes its whole line on its first tick and whenever its reason, blockers or wait limit change, a short line that only keeps the wait alive once per heartbeat interval and nothing between, while the typed progress event still goes out on every tick; a grant row of another format is announced once per process however many admissions meet it; the notice equals an independent Python model and both languages carry the short line.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {formatHostCapacityV1,hostWaitNoticeV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostSampleV1} from "../../🟦️.ts";
import {hostBootAtV1,prepare} from "../../🎫️gate/📖️status/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,"full"|"again"|"none">;})();
const protocol=schema.definitions.Protocol.const;
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"wn-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...decisionFixture.policy,load:{...decisionFixture.policy.load,overrideAfterMilliseconds:150},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:100_000_000,deadlineBatchMilliseconds:86_400_000,deadlineInteractiveMilliseconds:86_400_000,starvedMilliseconds:86_400_000,bypassMilliseconds:3_600_000}});
const host=(over:Partial<HostSampleV1>={}):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null,...over});
const request=(over:object={})=>({id:newHostCapacityIdV1(),operation:"run",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:8000,perJobMegabytes:0,cpuPerJob:1,...over});
const control=(signal=new AbortController().signal)=>{const published:unknown[]=[];return {published,value:{signal,remainingMilliseconds:()=>null,publish:async(row:unknown)=>{published.push(row);},yieldContinuation:async()=>undefined}};};
const options=(directory:string,over:Partial<HostCapacityOptionsV1>={}):HostCapacityOptionsV1=>({directory,policy,request:request(),control:control().value,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:host(),swappedOutMegabytes:0}),observe:async()=>100,...over});

test("admission uses the directory-backed host policy with its image attach limit",async()=>{
 expect(policy.attaches.maximum).toBe(decisionFixture.policy.attaches.maximum);
 await withHostCapacityV1(options(fresh()),async handle=>expect(handle.jobs).toBe(1));
});

test("the heartbeat interval is the shipped one and stays below the freshness window a supervisor reads the log by",()=>{
 expect(fixture.heartbeatMilliseconds).toBe(protocol.waitNoticeMilliseconds);
 expect(protocol.waitNoticeMilliseconds).toBeGreaterThan(policy.wait.progressMilliseconds);
 expect(protocol.waitNoticeMilliseconds).toBeLessThan(120000);
});

for(const item of fixture.cases)test(`wait notice: ${item.name} equals the oracle`,()=>{
 const previous=item.previous===null?undefined:item.previous;
 expect(hostWaitNoticeV1(previous,item.facts,fixture.heartbeatMilliseconds),item.name).toBe(expected[item.name]!);
});

test("the cases reach every notice",()=>{expect(new Set(Object.values(expected))).toEqual(new Set(["full","again","none"]));});

test("the short line keeps the shape a supervisor recognises and says in both languages that nothing changed",()=>{
 const values={seconds:75,operation:"run",reason:"x"};
 expect(formatHostCapacityV1("en","waitingAgain",values)).toBe("[capacity] waiting 75s for run: x, nothing changed since the last line");
 expect(formatHostCapacityV1("de","waitingAgain",values)).toBe("[capacity] wartet seit 75 s auf run: x, seit der letzten Zeile unverändert");
});

test("a request that waits two minutes writes its whole line when the reason or the blockers change, a short line once a minute and nothing between, and publishes progress on every tick",async()=>{
 const directory=fresh(),lines:string[]=[],progress=control(),abort=new AbortController();let calls=0,skew=0;
 const waiter=request({fixedMegabytes:8000,label:"waiter"});
 await withHostCapacityV1(options(directory,{request:request({label:"holder"})}),async()=>{
  const outcome=await withHostCapacityV1(options(directory,{
   request:waiter,
   control:{...progress.value,signal:abort.signal},
   now:()=>Date.now()+skew,
   write:line=>lines.push(line),
   sample:async()=>{calls++;skew+=5000;if(calls>=21)abort.abort(Error("done"));return {host:host(calls<8?{pressure:"critical"}:{availableMegabytes:3000}),swappedOutMegabytes:0};},
  }),async()=>"admitted").catch(()=>"stopped");
  expect(outcome).toBe("stopped");
 });
 expect(calls).toBeGreaterThanOrEqual(21);
 expect(lines.map(line=>/^\[capacity\] waiting \d+s for run: /u.test(line)),lines.join("\n")).toEqual([true,true,true]);
 expect(lines[0]).toContain("memory pressure is critical");
 expect(lines[1]).toContain("not enough free memory");
 expect(lines[1]).toContain("holder");
 expect(lines[2]).toMatch(/not enough free memory, nothing changed since the last line$/u);
 expect(progress.published.length).toBeGreaterThanOrEqual(20);
},60000);

test("a grant row of another format is announced once per process, however many admissions meet it, and a row of a dead holder is reclaimed silently",async()=>{
 for(const language of ["en","de"] as const){
  const directory=prepare(fresh()),now=Date.now(),grants=join(directory,"grants"),lines:string[]=[],boot=hostBootAtV1(directory,now);
  mkdirSync(grants,{recursive:true});
  writeFileSync(join(grants,"unversioned1.json"),JSON.stringify({id:"unversioned1",operation:"run",jobs:1,cpu:1,reservedMegabytes:1000,admittedAtMs:now,priority:"interactive",pid:process.pid,bootAtMs:boot}));
  writeFileSync(join(grants,"deadholder01.json"),JSON.stringify({id:"deadholder01",operation:"run",jobs:1,cpu:1,reservedMegabytes:1000,admittedAtMs:now,priority:"interactive",pid:2147483647,startMs:now-3600000,bootAtMs:boot}));
  const environment={LANG:language==="de"?"de_CH.UTF-8":"en_US.UTF-8",SEMIO_LANGUAGE:language};
  for(let admission=0;admission<3;admission++)await withHostCapacityV1(options(directory,{environment,write:line=>lines.push(line)}),async()=>undefined);
  const announced=lines.filter(line=>line.includes("unversioned1"));
  expect(announced,language+lines.join("\n")).toHaveLength(1);
  expect(announced[0]).toContain(language==="en"?"older format, none recorded":"älteres Format, keines vermerkt");
  expect(lines.some(line=>line.includes("deadholder01")),language).toBe(false);
 }
},60000);
