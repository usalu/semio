/** 🚦️ Contract: the signal guard decides every case of the shared fixture exactly as the fixture and the independent Python oracle do (pid 1, 0 and -1, an orphaned holder, a reused pid, a session-wide tree, the cap), refuses and reports in English and German instead of swallowing, journals what it sends, sends nothing to a refused target, and the Rust twin carries the same case names.
 * @see ../🧬️schema/🔣️.json
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {createOwnedPauseV1,deliverGuardedSignalV1,planGuardedSignalV1,sendGuardedSignalV1,type GuardPortsV1,type GuardRowV1,type GuardRequestV1,type GuardSelfV1} from "../🟦️.ts";

type Case=Readonly<{name:string;signal:string;root:{pid:number;start:number};targets:{pid:number;start?:number;group?:boolean}[];expect:unknown;synthetic?:{parent:number;first:number;count:number;group:number;uid:number;start:number};targetsRange?:{first:number;count:number;start:number}}>;
const here=dirname(fileURLToPath(import.meta.url)),schemaFile=join(here,"../🧬️schema/🔣️.json"),fixtureFile=join(here,"🧫️fixtures/🔣️.json");
const fixture=JSON.parse(readFileSync(fixtureFile,"utf8")) as {self:GuardSelfV1;table:GuardRowV1[];cases:Case[]};
const rowsOf=(row:Case):GuardRowV1[]=>[...fixture.table,...row.synthetic===undefined?[]:Array.from({length:row.synthetic.count},(_,index)=>({pid:row.synthetic!.first+index,parent:row.synthetic!.parent,group:row.synthetic!.group,start:row.synthetic!.start,uid:row.synthetic!.uid}))];
const requestOf=(row:Case):GuardRequestV1=>({signal:row.signal as GuardRequestV1["signal"],root:row.root,targets:[...row.targets,...row.targetsRange===undefined?[]:Array.from({length:row.targetsRange.count},(_,index)=>({pid:row.targetsRange!.first+index,start:row.targetsRange!.start}))]});

test("every fixture case is decided as the fixture says",()=>{
 for(const row of fixture.cases)expect(planGuardedSignalV1(requestOf(row),rowsOf(row),fixture.self),row.name).toEqual(row.expect as never);
});

test("the Python oracle decides every fixture case the same way",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),schemaFile,fixtureFile],{encoding:"utf8",maxBuffer:1<<26});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(fixture.cases.map(row=>row.expect));
});

test("the Rust twin carries every case of the fixture by name",()=>{
 const twin=readFileSync(join(here,"../🦀️.rs"),"utf8");
 for(const row of fixture.cases)expect(twin.includes(`"${row.name}"`),row.name).toBe(true);
});

const ports=(rows:readonly GuardRowV1[],extra:Partial<GuardPortsV1>={}):{ports:GuardPortsV1;sent:string[];journal:string[];lines:string[]}=>{
 const sent:string[]=[],journal:string[]=[],lines:string[]=[];
 return{sent,journal,lines,ports:{table:()=>rows,self:()=>fixture.self,send:(target,signal)=>{sent.push(`${signal}:${target}`);},journal:entry=>{journal.push(`${entry.signal}:${entry.target}:${entry.reason}`);},report:line=>{lines.push(line);},...extra}};
};
const stop=(root:number,start:number,targets:GuardRequestV1["targets"],signal:GuardRequestV1["signal"]="SIGSTOP"):GuardRequestV1=>({signal,root:{pid:root,start},targets});

test("a root of pid 1 sends nothing and says why in both languages",()=>{
 const seen=ports(fixture.table),result=sendGuardedSignalV1(stop(1,1000,[{pid:120,start:1100},{pid:800,start:2000}]),"class pause",seen.ports);
 expect(seen.sent).toEqual([]);expect(result.refused).toEqual([{target:1,code:"root-reserved"}]);
 expect(seen.lines).toEqual(["Signal SIGSTOP to 1 refused (root-reserved): class pause","Signal SIGSTOP an 1 abgelehnt (root-reserved): class pause"]);
 expect(seen.journal).toEqual(["SIGSTOP:1:refused:root-reserved class pause"]);
});

test("an owned stop is journaled before it is sent, a foreign-user child is refused, a continue is not journaled",()=>{
 const seen=ports(fixture.table),pause=createOwnedPauseV1(1000,"gate pause",seen.ports);
 expect(pause.stop({spareRoot:true}).sent).toEqual([1001,1002]);expect(pause.paused()).toBe(2);
 expect(seen.sent).toEqual(["SIGSTOP:1001","SIGSTOP:1002"]);expect(seen.journal).toEqual(["SIGSTOP:1003:refused:uid gate pause","SIGSTOP:1001:gate pause","SIGSTOP:1002:gate pause"]);
 expect(createOwnedPauseV1(1000,"gate pause",ports(fixture.table).ports).resume().sent).toEqual([]);
});

test("a continue reaches the captured members after the root died and never a reused pid",()=>{
 const live=ports(fixture.table),pause=createOwnedPauseV1(1000,"gate pause",{...live.ports,table:(()=>{let reads=0;return()=>++reads===1?fixture.table:fixture.table.filter(row=>row.pid!==1000).map(row=>row.pid===1002?{...row,start:1}:row);})()});
 pause.stop({spareRoot:true});
 const result=pause.resume();
 expect(result.sent).toEqual([1001]);expect(result.refused).toEqual([{target:1002,code:"identity"}]);
 expect(live.sent).toEqual(["SIGSTOP:1001","SIGSTOP:1002","SIGCONT:1001"]);expect(live.journal.some(line=>line.startsWith("SIGCONT:1001:"))).toBe(false);
});

test("an unreadable table and Windows refuse everything",()=>{
 const unreadable=ports(fixture.table,{table:()=>undefined});
 expect(sendGuardedSignalV1(stop(1000,3000,[{pid:1001,start:3001}]),"r",unreadable.ports).refused).toEqual([{target:1000,code:"table-unreadable"}]);expect(unreadable.sent).toEqual([]);
 const windows=ports(fixture.table,{platform:"win32"});
 expect(sendGuardedSignalV1(stop(1000,3000,[{pid:1001,start:3001}]),"r",windows.ports).refused).toEqual([{target:1000,code:"platform"}]);expect(windows.sent).toEqual([]);
});

test("a failed delivery is reported and listed, a vanished process is not an error",()=>{
 const seen=ports(fixture.table,{send:(target)=>{throw Object.assign(new Error("x"),{code:target===1001?"EPERM":"ESRCH"});}}),result=sendGuardedSignalV1(stop(1000,3000,[{pid:1001,start:3001},{pid:1002,start:3002}]),"r",seen.ports);
 expect(result.sent).toEqual([1002]);expect(result.failed).toEqual([{target:1001,code:"send-failed"}]);expect(seen.lines.length).toBe(2);
});

test("a group the kernel refuses with EPERM (a zombie member on macOS) answers false and stays silent with a silent report port, so the per-process fallback is the only voice",()=>{
 const lines:string[]=[],eperm=Object.assign(Error("EPERM"),{code:"EPERM"});
 const quiet={...ports(fixture.table).ports,send:()=>{throw eperm;},report:(line:string)=>{lines.push(line);}};
 expect(deliverGuardedSignalV1(-1000,"SIGTERM","r",{...quiet,report:()=>undefined})).toBe(false);
 expect(lines).toEqual([]);
 expect(deliverGuardedSignalV1(-1000,"SIGTERM","r",quiet)).toBe(false);
 expect(lines.length).toBe(2);
});

test("the legacy door refuses the reserved ids and the sender's own groups and delivers the rest",()=>{
 const seen=ports(fixture.table);
 for(const target of[0,1,-1,-0.5,Number.NaN,Number.POSITIVE_INFINITY])expect(deliverGuardedSignalV1(target,"SIGKILL","r",seen.ports),String(target)).toBe(false);
 expect(deliverGuardedSignalV1(-800,"SIGTERM","r",seen.ports)).toBe(false);expect(deliverGuardedSignalV1(-900,"SIGTERM","r",seen.ports)).toBe(false);
 expect(seen.sent).toEqual([]);
 expect(deliverGuardedSignalV1(-1000,"SIGTERM","r",seen.ports)).toBe(true);expect(deliverGuardedSignalV1(1001,"SIGCONT","r",seen.ports)).toBe(true);
 expect(seen.sent).toEqual(["SIGTERM:-1000","SIGCONT:1001"]);
});
