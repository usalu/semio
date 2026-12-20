/** 🧹️ Law test of the relaunchable-service rule (2026-12-16): the TypeScript rule, the independent Python oracle and the stored expectation of every case agree; the watch ends a leaking service with SIGTERM and SIGKILL after the grace through the signal guard, never touches another user, the sender or an unlisted process, honours the minimum interval, reports once in observe mode and speaks English and German.
 * @see ./🐍️.py
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {sendGuardedSignalV1,type GuardRowV1} from "../../../../🪓️termination/🚦️guard/🟦️.ts";
import {RELAUNCHABLE_SERVICE_POLICY_V1 as POLICY,createRelaunchableServiceWatchV1,decideRelaunchableServicesV1,relaunchableServicePortV1,relaunchableThresholdV1,type RelaunchableInputV1,type RelaunchableServicePortV1} from "../🟦️.ts";
import cases from "./🔣️.json";
import workerStatus from "../../../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🧬️service.json";

const oracle=(()=>{
 const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),"--run",fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 if(done.exitCode!==0)throw Error(done.stderr.toString());
 return JSON.parse(done.stdout.toString()) as readonly unknown[];
})();
const run=(entry:(typeof cases.cases)[number])=>JSON.parse(JSON.stringify(decideRelaunchableServicesV1(POLICY,{...entry.input,last:new Map(Object.entries(entry.input.last))} as unknown as RelaunchableInputV1)));

test("the rule equals the independent oracle and the stored expectation, case by case",()=>{
 cases.cases.forEach((entry,index)=>{
  expect(run(entry),entry.name).toEqual(oracle[index] as never);
  expect(oracle[index],`stored expectation of ${entry.name}`).toEqual(entry.expect as never);
 });
});

test("invariants: only the declared executable of the same user at a guard level is ever chosen",()=>{
 for(const entry of cases.cases)for(const victim of run(entry)){
  const row=entry.input.rows.find(candidate=>candidate.pid===victim.pid)!;
  expect(row.uid,entry.name).toBe(entry.input.selfUid);
  expect(POLICY.services.some(listed=>listed.executable!==undefined?row.command.startsWith(listed.executable):listed.commandPattern!==undefined&&new RegExp(listed.commandPattern,"u").test(row.command)),entry.name).toBe(true);
  if(entry.input.level==="calm")expect(POLICY.services.find(listed=>listed.commandPattern!==undefined&&new RegExp(listed.commandPattern,"u").test(row.command))).toHaveProperty("calmThresholdMegabytes");
  expect(entry.input.platform).toBe("darwin");
 }
});

test("the list is empty on every platform but macOS and the port is absent there",()=>{
 expect(relaunchableServicePortV1("linux")).toBeNull();expect(relaunchableServicePortV1("win32")).toBeNull();expect(relaunchableServicePortV1("darwin")).not.toBeNull();
});

const EXE=(POLICY.services[0] as {executable:string}).executable,START=1_800_000_000_000,SELF=501;
type Sent={signal:string;pid:number};
const fixture=(table:readonly GuardRowV1[],options:Readonly<{self?:number;act?:boolean}>={})=>{
 const sent:Sent[]=[],lines:string[]=[],journal:string[]=[];let live=table,act=options.act??true;
 const port:RelaunchableServicePortV1={table:()=>live,uid:()=>options.self??SELF,send:(request,reason)=>sendGuardedSignalV1(request,reason,{table:()=>live,self:rows=>({pid:50,uid:options.self??SELF,ancestors:[40]}),send:(target,signal)=>{sent.push({signal,pid:target});},journal:entry=>{journal.push(entry.reason);},report:line=>{lines.push(line);}})};
 const watch=createRelaunchableServiceWatchV1(port,line=>{lines.push(line);},()=>act,"darwin");
 return {sent,lines,journal,watch,set:(next:readonly GuardRowV1[])=>{live=next;},act:(value:boolean)=>{act=value;}};
};
const guardRow=(pid:number,uid=SELF,start=START):GuardRowV1=>({pid,parent:1,group:pid,start,uid});
const tick=(watch:ReturnType<typeof fixture>["watch"],nowMs:number,rows:readonly Readonly<{pid:number;command:string;megabytes:number}>[],level:"calm"|"guard"|"danger"="guard")=>watch.tick({level,totalMegabytes:16384,nowMs,rows:rows.map(row=>({pid:row.pid,command:row.command,memoryKilobytes:row.megabytes*1024}))});
const leak=(pid:number,megabytes=27772)=>({pid,command:EXE,megabytes});

test("a leaking service gets SIGTERM, SIGKILL after the grace when the same process lives, both noticed in English and German",()=>{
 const f=fixture([guardRow(35340)]),t0=1_800_000_900_000;
 expect(tick(f.watch,t0,[leak(35340)])).toBe(true);
 expect(f.sent).toEqual([{signal:"SIGTERM",pid:35340}]);
 expect(f.journal[0]).toContain("relaunchable-service VTDecoderXPCService");
 tick(f.watch,t0+5000,[leak(35340)]);expect(f.sent.length).toBe(1);
 tick(f.watch,t0+POLICY.graceMilliseconds,[leak(35340)]);
 expect(f.sent).toEqual([{signal:"SIGTERM",pid:35340},{signal:"SIGKILL",pid:35340}]);
 expect(f.watch.recent().map(row=>row.outcome)).toEqual(["SIGTERM","SIGKILL"]);
 expect(f.lines.some(line=>line.startsWith("[warden] Relaunchable service VTDecoderXPCService"))).toBe(true);
 expect(f.lines.some(line=>line.startsWith("[warden] Neustartbarer Dienst VTDecoderXPCService"))).toBe(true);
 for(const row of f.watch.recent()){expect(row.text.en).not.toContain("{");expect(row.text.de).not.toContain("{");}
});

test("a process that ended in the grace, or whose pid was reused, gets no SIGKILL",()=>{
 const gone=fixture([guardRow(35340)]),t0=1_800_000_900_000;
 tick(gone.watch,t0,[leak(35340)]);gone.set([]);tick(gone.watch,t0+20000,[]);expect(gone.sent.length).toBe(1);
 const reused=fixture([guardRow(35340)]);
 tick(reused.watch,t0,[leak(35340)]);reused.set([guardRow(35340,SELF,START+999)]);tick(reused.watch,t0+20000,[]);expect(reused.sent.length).toBe(1);
});

test("another user, an unlisted process, a calm host and a small footprint are never signalled",()=>{
 const other=fixture([guardRow(35340,0)]);tick(other.watch,1,[leak(35340)]);expect(other.sent).toEqual([]);
 const unlisted=fixture([guardRow(77)]);tick(unlisted.watch,1,[{pid:77,command:"/usr/bin/bun",megabytes:30000}]);expect(unlisted.sent).toEqual([]);
 const calm=fixture([guardRow(35340)]);tick(calm.watch,1,[leak(35340)],"calm");expect(calm.sent).toEqual([]);
 const small=fixture([guardRow(35340)]);tick(small.watch,1,[leak(35340,2000)]);expect(small.sent).toEqual([]);
});

test("the worker status service is declared with a threshold above its own resident budget and ends with SIGTERM and SIGKILL after the grace",()=>{
 const entry=POLICY.services.find(listed=>listed.name==="worker-status-serve")!;
 expect(relaunchableThresholdV1(entry,16384)).toBeGreaterThan(workerStatus.$defs.bounds.const.residentBudgetMegabytes);
 const bun="/Users/x/semio/.cache/b/t/m/bun/abc/bun",command=`${bun} ./📜️script.ts serve --client /Users/x/Library/Application Support/semio/fleet/worker-status/SemioWorkerStatus.app/Contents/MacOS/SemioWorkerStatus`;
 const f=fixture([guardRow(10269)]),t0=1_800_000_900_000;
 expect(tick(f.watch,t0,[{pid:10269,command,megabytes:9367}])).toBe(true);
 expect(f.sent).toEqual([{signal:"SIGTERM",pid:10269}]);
 expect(f.journal[0]).toContain("relaunchable-service worker-status-serve");
 tick(f.watch,t0+POLICY.graceMilliseconds,[{pid:10269,command,megabytes:9367}]);
 expect(f.sent).toEqual([{signal:"SIGTERM",pid:10269},{signal:"SIGKILL",pid:10269}]);
 for(const row of f.watch.recent()){expect(row.text.en).not.toContain("{");expect(row.text.de).not.toContain("{");}
});

test("the worker status service that holds 3340 MB at level calm is ended, a healthy one and the system service are not (g1-m20 2026-12-20)",()=>{
 const bun="/Users/x/semio/.cache/b/t/m/bun/abc/bun",command=`${bun} ./📜️script.ts serve --client /Users/x/Library/Application Support/semio/fleet/worker-status/SemioWorkerStatus.app/Contents/MacOS/SemioWorkerStatus`;
 const f=fixture([guardRow(558)]),t0=1_800_000_900_000;
 expect(tick(f.watch,t0,[{pid:558,command,megabytes:700}],"calm")).toBe(false);
 expect(tick(f.watch,t0,[{pid:558,command,megabytes:1500}],"calm")).toBe(false);
 expect(f.sent).toEqual([]);
 expect(tick(f.watch,t0,[{pid:558,command,megabytes:3340}],"calm")).toBe(true);
 expect(f.sent).toEqual([{signal:"SIGTERM",pid:558}]);
 expect(f.watch.recent()[0]!.text.en).toContain("guard level calm");
});

test("the signal guard refuses the sender and its ancestors even when they carry the listed command",()=>{
 const f=fixture([guardRow(50),guardRow(40)]);
 tick(f.watch,1,[leak(50),leak(40)]);
 expect(f.sent).toEqual([]);
 expect(f.watch.recent().map(row=>row.outcome)).toEqual(["refused","refused"]);
 expect(f.lines.some(line=>line.includes("refused (self)")||line.includes("abgelehnt (self)"))).toBe(true);
});

test("the minimum interval holds the next end of the same service back",()=>{
 const f=fixture([guardRow(35340),guardRow(35341)]),t0=1_800_000_900_000;
 tick(f.watch,t0,[leak(35340)]);f.set([guardRow(35341)]);
 tick(f.watch,t0+60000,[leak(35341)]);expect(f.sent.filter(entry=>entry.signal==="SIGTERM").length).toBe(1);
 tick(f.watch,t0+POLICY.minimumIntervalMilliseconds,[leak(35341)]);expect(f.sent.filter(entry=>entry.signal==="SIGTERM").length).toBe(2);
});

test("observe mode reports once per process and sends nothing",()=>{
 const f=fixture([guardRow(35340)],{act:false});
 tick(f.watch,1,[leak(35340)]);tick(f.watch,2,[leak(35340)]);
 expect(f.sent).toEqual([]);expect(f.watch.recent().map(row=>row.outcome)).toEqual(["observed"]);expect(f.lines.length).toBe(2);
});

test("a tick without a listed process above its threshold never reads the process table",()=>{
 let reads=0;
 const watch=createRelaunchableServiceWatchV1({table:()=>{reads++;return [];},uid:()=>SELF,send:()=>({sent:[],refused:[],failed:[]})},()=>undefined,()=>true,"darwin");
 tick(watch,1,[leak(35340,100),{pid:2,command:"/usr/bin/bun",megabytes:90000}]);
 expect(reads).toBe(0);
});
