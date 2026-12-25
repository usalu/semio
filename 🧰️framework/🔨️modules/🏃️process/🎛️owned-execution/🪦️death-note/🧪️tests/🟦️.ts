/** 🪦️ Contract: a child that dies from a signal nobody here sent leaves its reason behind, in both languages: the signal, its last stderr lines (or the plain statement that it wrote none) and, on macOS, the crash report the operating system wrote for exactly that pid.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {deathCauseV1,findCrashReportV1,formatKillJournalV1,killJournalNotesV1,killJournalV1,stopRequestDirectoryV1,killReasonKindV1,killRecordLineV1,killRecordPruneV1,killSenderV1,killSendersBetweenV1,ownedDeathNoteSignalV1,ownedDeathNoteV1,recordKillV1,recordStopRequestV1,stopRequestSenderV1,wardenKillSenderV1,windowsDeathStatusV1} from "../🟦️.ts";
import {ownedKillRecorderV1} from "../../../🪓️termination/🟦️.ts";
import {runOwnedCommand} from "../../🟦️.ts";

const report=(pid:number,type="EXC_BREAKPOINT")=>`{"app_name":"bun"}\n{"pid" : ${pid},"exception" : {"type":"${type}","signal":"SIGKILL"},"termination":{"namespace":"FOUNDATION","code":1}}`;

test("the note names label, pid, signal and the last stderr lines in English then German",()=>{
 const note=ownedDeathNoteV1({label:"repository:command",pid:7,signal:"SIGKILL",status:null,stderrTail:"a\nb\nc\nd",lines:2});
 const [en,de]=note.split("\n");
 expect(en).toContain("repository:command");expect(en).toContain("7");expect(en).toContain("SIGKILL");expect(en).toContain("c | d");expect(en).not.toContain("a | b");
 expect(de).toContain("repository:command");expect(de).toContain("SIGKILL");expect(de).toContain("c | d");
});

test("a child without stderr output says so instead of staying silent",()=>{
 const [en,de]=ownedDeathNoteV1({label:"x",pid:1,signal:"SIGKILL",status:null,stderrTail:"  \n"}).split("\n");
 expect(en).toContain("no output");expect(de).toContain("keine Ausgabe");
});

test("the crash report of exactly that pid is found, others are not, and the note names it",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"death-note-"));
 try{
  writeFileSync(join(directory,"bun-a.ips"),report(11));writeFileSync(join(directory,"bun-b.ips"),report(22));writeFileSync(join(directory,"notes.txt"),"22");
  utimesSync(join(directory,"bun-a.ips"),new Date(Date.now()-3600_000),new Date(Date.now()-3600_000));
  expect(await findCrashReportV1(11,{directory,waitMilliseconds:0})).toBeUndefined();
  const found=await findCrashReportV1(22,{directory,waitMilliseconds:0});
  expect(found?.path).toBe(join(directory,"bun-b.ips"));expect(found?.exception).toContain("EXC_BREAKPOINT");
  const [en,de]=ownedDeathNoteV1({label:"x",pid:22,signal:"SIGKILL",status:null,stderrTail:"",report:found}).split("\n");
  expect(en).toContain("bun-b.ips");expect(de).toContain("bun-b.ips");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a report that appears a moment after the death is waited for, a missing directory is no report",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"death-note-"));
 try{
  setTimeout(()=>writeFileSync(join(directory,"late.ips"),report(5)),60);
  expect((await findCrashReportV1(5,{directory,waitMilliseconds:2000,pollMilliseconds:20}))?.path).toBe(join(directory,"late.ips"));
  expect(await findCrashReportV1(5,{directory:join(directory,"missing"),waitMilliseconds:0})).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a command whose child kills itself with SIGKILL prints the note with its last stderr line before the failure is thrown",async()=>{
 const written:string[]=[],original=process.stderr.write.bind(process.stderr);
 (process.stderr as unknown as {write:(text:unknown,...rest:unknown[])=>boolean}).write=(text:unknown,...rest:unknown[])=>{if(text==="")return (original as (...all:unknown[])=>boolean)(text,...rest);written.push(String(text));return true;};
 let failure:unknown;
 try{await runOwnedCommand("/bin/sh",["-c","echo last words >&2; kill -9 $$"],process.cwd(),"death-probe",20000);}catch(error){failure=error;}finally{(process.stderr as unknown as {write:unknown}).write=original;}
 expect(String(failure)).toContain("death-probe was killed by SIGKILL");
 const note=written.join("").split("\n").filter(line=>line.includes("died from")||line.includes("starb an"));
 expect(note.length).toBe(2);expect(note[0]).toContain("last words");expect(note[1]).toContain("last words");
},60000);

test("Windows has no signals: a fatal NTSTATUS exit code is a death, named, signed or unsigned; a plain failure is not",()=>{
 expect(windowsDeathStatusV1(-1073741819)).toBe("STATUS_ACCESS_VIOLATION");
 expect(windowsDeathStatusV1(3221225477)).toBe("STATUS_ACCESS_VIOLATION");
 expect(windowsDeathStatusV1(0xC0000999)).toBe("NTSTATUS 0xC0000999");
 expect(windowsDeathStatusV1(1)).toBeUndefined();expect(windowsDeathStatusV1(137)).toBeUndefined();expect(windowsDeathStatusV1(null)).toBeUndefined();
 expect(deathCauseV1("SIGKILL",null,"linux")).toBe("SIGKILL");
 expect(deathCauseV1(null,3221225477,"win32")).toBe("STATUS_ACCESS_VIOLATION");
 expect(deathCauseV1(null,3221225477,"linux")).toBeUndefined();
 const oracle=Bun.spawnSync(["python3","-I","-c","import sys;v=int(sys.argv[1]);s=v-2**32 if v>2**31-1 else v;print(-1073741824<=s<=-805306369)","3221225477"]);
 expect(oracle.stdout.toString().trim()).toBe("True");
});

test("a Windows minidump of exactly that pid is the crash report there",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"death-note-"));
 try{
  writeFileSync(join(directory,"bun.exe.4242.dmp"),"MDMP");writeFileSync(join(directory,"bun.exe.4243.dmp"),"MDMP");writeFileSync(join(directory,"bun.exe.4242.txt"),"x");
  expect((await findCrashReportV1(4242,{directory,waitMilliseconds:0,platform:"win32"}))?.path).toBe(join(directory,"bun.exe.4242.dmp"));
  expect(await findCrashReportV1(4244,{directory,waitMilliseconds:0,platform:"win32"})).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a death that follows a noted stop request names who asked, in both languages, and outside the window or without a note keeps the unattributed wording",()=>{
 const directory=mkdtempSync(join(tmpdir(),"stop-requests-")),now=1_000_000_000_000;
 try{
  expect(stopRequestSenderV1(directory,now)).toBeUndefined();
  recordStopRequestV1("repo service host stop",directory,now-20_000);
  const sender=stopRequestSenderV1(directory,now);
  expect(sender).toContain("repo service host stop");expect(sender).toContain("pid "+process.pid);expect(sender).toContain("20 s earlier");
  const [en,de]=ownedDeathNoteV1({label:"repository:command",pid:10464,signal:"SIGTERM",status:null,stderrTail:"x",sender:sender!}).split("\n");
  expect(en).toContain("by repo service host stop");expect(en).not.toContain("nobody here stopped it");expect(de).toContain("beendet von repo service host stop");
  expect(stopRequestSenderV1(directory,now+10*60_000)).toBeUndefined();
  expect(ownedDeathNoteV1({label:"x",pid:1,signal:"SIGTERM",status:null,stderrTail:"x"})).toContain("nobody here stopped it");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a death the host warden caused names the warden, the alarm id, the reason and the trigger in both languages, and a pid without an alarm or an old alarm keeps the unattributed wording",()=>{
 const directory=mkdtempSync(join(tmpdir(),"warden-alarms-")),file=join(directory,"alarms.jsonl"),now=1_000_000_000_000;
 const alarm=(pid:number,atMs:number,action="cancel")=>JSON.stringify({version:1,atMs,action,reason:"danger",id:`${pid}.abcd1234`,pid,trigger:"compressed",text:{en:`[Warden] cancelled bun-eval pid ${pid}: compressed memory`,de:`[Wächter] abgebrochen bun-eval pid ${pid}: komprimierter Speicher`}});
 try{
  writeFileSync(file,[alarm(7,now-5000),alarm(8,now-4000),alarm(9,now-3000,"report")].join("\n")+"\n");
  const kill=wardenKillSenderV1(7,file,now);
  expect(wardenKillSenderV1(7,file,now,now)).toBeUndefined();
  expect(wardenKillSenderV1(7,file,now-10_000)).toBeUndefined();
  expect(kill).toMatchObject({alarm:`7.abcd1234@${now-5000}`,action:"cancel",reason:"danger",trigger:"compressed"});
  const [en,de]=ownedDeathNoteV1({label:"x",pid:7,signal:"SIGKILL",status:null,stderrTail:"x",warden:kill!}).split("\n");
  expect(en).toContain("host memory warden");expect(en).toContain("alarm 7.abcd1234@");expect(en).toContain("trigger compressed");expect(en).toContain("compressed memory");expect(en).not.toContain("nobody here stopped it");
  expect(de).toContain("Host-Speicherwächter");expect(de).toContain("Auslöser compressed");expect(de).toContain("komprimierter Speicher");
  expect(wardenKillSenderV1(9,file,now)).toBeUndefined();expect(wardenKillSenderV1(10,file,now)).toBeUndefined();expect(wardenKillSenderV1(7,file,now+10*60_000)).toBeUndefined();expect(wardenKillSenderV1(7,join(directory,"none.jsonl"),now)).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

const here=(name:string)=>fileURLToPath(new URL("./🧫️kill-record/"+name,import.meta.url));

test("a kill record is the same JSON line in TypeScript, Rust and the Python oracle, byte for byte",()=>{
 const cases=readFileSync(here("cases.tsv"),"utf8").split("\n").filter(Boolean),expected=readFileSync(here("expected.jsonl"),"utf8").split("\n").filter(Boolean);
 const python=["python3","python"].find(name=>spawnSync(name,["-c","pass"]).status===0),oracle=python?spawnSync(python,["-I","-X","utf8",here("🐍️.py"),here("cases.tsv")],{encoding:"utf8"}).stdout.split("\n").filter(Boolean):expected;
 expect(cases).toHaveLength(expected.length);expect(oracle).toEqual(expected);
 cases.forEach((line,at)=>{
  const [time,pid,ppid,target,signal,reason,command]=line.split("\t");
  expect(killRecordLineV1({version:1,at:Number(time),pid:Number(pid),ppid:Number(ppid),command:command!.replaceAll("\\t","\t"),reason:reason!,...target?{target:Number(target)}:{},...signal?{signal}:{}}),line).toBe(expected[at]!);
 });
});

test("the death note of a target names the sender, signal, reason, command and time of the record that targets its pid or its group, and nothing else",()=>{
 const directory=mkdtempSync(join(tmpdir(),"kill-records-")),now=1_000_000_000_000;
 try{
  recordKillV1({reason:"deadline",target:-4711,signal:"SIGTERM"},directory,now-5_000);
  recordKillV1({reason:"cancellation",target:99,signal:"SIGKILL"},directory,now-9_000);
  recordStopRequestV1("repo service host stop",directory,now-1_000);
  expect(killSenderV1(4711,directory,now)).toContain("deadline [deadline, SIGTERM] (pid "+process.pid);
  expect(killSenderV1(4711,directory,now)).toContain("5 s earlier");expect(killSenderV1(99,directory,now)).toContain("cancellation [cancellation, SIGKILL]");
  expect(killSenderV1(5,directory,now)).toBeUndefined();expect(killSenderV1(4711,directory,now+10*60_000)).toBeUndefined();
  expect(stopRequestSenderV1(directory,now)).toContain("repo service host stop");
  expect(killSendersBetweenV1(now-6_000,now,directory)).toEqual([expect.stringContaining("-> -4711")]);
  expect(killSendersBetweenV1(now-10_000,now,directory)).toHaveLength(2);
  const [en]=ownedDeathNoteV1({label:"cargo",pid:4711,signal:"SIGTERM",status:null,stderrTail:"x",sender:killSenderV1(4711,directory,now)!}).split("\n");
  expect(en).toContain("by deadline [deadline, SIGTERM]");expect(en).not.toContain("nobody here stopped it");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("every signal an owned command sends leaves one record through the recorder, and a free-text reason has a kind",()=>{
 const rows:Parameters<typeof recordKillV1>[0][]=[];
 ownedKillRecorderV1("cargo",()=>"timeout 5000ms",()=>undefined,input=>{rows.push(input);return undefined;})({pid:4711},"SIGTERM");
 expect(rows).toEqual([{reason:"timeout 5000ms",target:4711,signal:"SIGTERM"}]);
 for(const [reason,kind] of [["cancelled","cancellation"],["deadline","deadline"],["timeout 5 ms","timeout"],["SIGTERM","interrupt"],["host warden cancel","warden-cancel"],["lease revoked","lease-revoke"],["owner exited","parent-exit"],["whatever","other"]] as const)expect(killReasonKindV1(reason),reason).toBe(kind);
});

const records=(directory:string)=>readdirSync(directory).filter(name=>name.endsWith(".json"));
const journalHere=(name:string)=>fileURLToPath(new URL("./🧫️kill-journal/"+name,import.meta.url));

test("the kill journal lines are the same in TypeScript and the Python oracle for every case, in both languages",()=>{
 const cases=JSON.parse(readFileSync(journalHere("cases.json"),"utf8")) as {language:"en"|"de";now:number;limit:number;rows:Parameters<typeof formatKillJournalV1>[1]}[],expected=JSON.parse(readFileSync(journalHere("expected.json"),"utf8")) as string[][];
 const python=["python3","python"].find(name=>spawnSync(name,["-c","pass"]).status===0),oracle=python?JSON.parse(spawnSync(python,["-I","-X","utf8",journalHere("🐍️.py"),journalHere("cases.json"),fileURLToPath(new URL("../🧬️schema/🔣️.json",import.meta.url))],{encoding:"utf8"}).stdout) as string[][]:expected;
 expect(oracle).toEqual(expected);
 expect(cases.map(row=>formatKillJournalV1(row.language,row.rows,row.now,row.limit))).toEqual(expected);
});

test("the journal keeps the signals of a whole day, newest first, and names the sender of a death nobody reported",()=>{
 const directory=mkdtempSync(join(tmpdir(),"kill-journal-")),now=1_000_000_000_000,hour=3_600_000;
 try{
  recordKillV1({reason:"warden-cancel 2865.51a77536 danger/swap-ceiling bun-eval root 2865",target:2865,signal:"SIGKILL"},directory,now-20*hour);
  recordKillV1({reason:"deadline",target:-4711,signal:"SIGTERM"},directory,now-hour);
  recordStopRequestV1("repo service host stop",directory,now-5_000);
  const rows=killJournalV1(directory,now);
  expect(rows.map(row=>row.target)).toEqual([-4711,2865]);
  expect(formatKillJournalV1("en",rows,now)[0]).toContain("2 signal(s)");
  recordKillV1({reason:"cancellation",target:7,signal:"SIGINT"},directory,now);
  expect(killJournalV1(directory,now+5*hour).map(row=>row.target),"a record of 25 h ago is no longer read, one of 6 h stays").toEqual([7,-4711]);
  expect(records(directory)).toHaveLength(4);
  recordKillV1({reason:"cancellation",target:8,signal:"SIGINT"},directory,now+5*hour);
  expect(records(directory),"a write a whole interval after the last prune removes the record older than a day").toHaveLength(4);
  expect(killJournalV1(directory,now+5*hour).map(row=>row.target)).toEqual([8,7,-4711]);
  expect(killJournalV1(join(directory,"none"),now)).toEqual([]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a pause is journaled (a stopped process looks like a hang) and the continue that follows it is not",()=>{
 expect(["SIGKILL","SIGTERM","SIGINT","SIGHUP","SIGSTOP"].map(killJournalNotesV1)).toEqual([true,true,true,true,true]);
 expect(killJournalNotesV1("SIGCONT")).toBe(false);
});

test("a death note is read back to its signal in both languages, whoever ended the child, and no other text is",()=>{
 const base={label:"a/b.ts",pid:7,status:null as number|null,stderrTail:"oops"};
 const warden={alarm:"7.ab@1",action:"cancel",reason:"danger",trigger:"swap-churn",text:{en:"[warden] cancelled",de:"[Wächter] abgebrochen"}};
 for(const [facts,signal] of [[{...base,signal:"SIGKILL"},"SIGKILL"],[{...base,signal:"SIGTERM",sender:"repo land (pid 3)"},"SIGTERM"],[{...base,signal:"SIGKILL",warden},"SIGKILL"],[{...base,signal:"SIGSEGV"},"SIGSEGV"]] as const){
  const [en,de]=ownedDeathNoteV1(facts).split("\n");
  expect(ownedDeathNoteSignalV1(en!)).toBe(signal);expect(ownedDeathNoteSignalV1(de!)).toBe(signal);
  expect(ownedDeathNoteSignalV1("failed (fail) a test | "+en+" | tail")).toBe(signal);
 }
 expect(ownedDeathNoteSignalV1("failed (fail) harness runs a file | expected 0 received 1")).toBeUndefined();
 expect(ownedDeathNoteSignalV1("")).toBeUndefined();
});

test("the kill journal is resolved alike by every writer and reader, whatever their TMPDIR, and survives the wipe of the temporary directory (2026-12-07: the journal of 786 signals read 0)",()=>{
 const state=mkdtempSync(join(tmpdir(),"journal-state-")),tmpA=mkdtempSync(join(tmpdir(),"journal-tmp-a-")),tmpB=mkdtempSync(join(tmpdir(),"journal-tmp-b-")),now=1_000_000_000_000;
 try{
  const writer={SEMIO_HOST_CAPACITY_DIRECTORY:state,TMPDIR:tmpA},reader={SEMIO_HOST_CAPACITY_DIRECTORY:state,TMPDIR:tmpB};
  expect(stopRequestDirectoryV1(writer)).toBe(stopRequestDirectoryV1(reader));
  expect(stopRequestDirectoryV1(writer).startsWith(tmpA)).toBe(false);
  recordKillV1({reason:"orphaned drain of superseded snapshot",target:66267,signal:"SIGKILL"},stopRequestDirectoryV1(writer),now-1000);
  rmSync(join(tmpA,"semio-repo"),{recursive:true,force:true});rmSync(tmpA,{recursive:true,force:true});
  expect(killJournalV1(stopRequestDirectoryV1(reader),now).map(row=>row.target)).toEqual([66267]);
  expect(stopRequestDirectoryV1({TMPDIR:"/x"})).toBe(stopRequestDirectoryV1({TMPDIR:"/y"}));
 }finally{for(const path of [state,tmpA,tmpB])rmSync(path,{recursive:true,force:true});}
});

const pruneHere=(name:string)=>fileURLToPath(new URL("./🧫️kill-prune/"+name,import.meta.url));

test("a prune removes the expired and, above the count cap, the oldest records, a batch at a time, alike in TypeScript and the Python oracle",()=>{
 const cases=JSON.parse(readFileSync(pruneHere("cases.json"),"utf8")) as {name:string;now:number;names:string[];policy:Parameters<typeof killRecordPruneV1>[2]}[],expected=JSON.parse(readFileSync(pruneHere("expected.json"),"utf8")) as string[][];
 const python=["python3","python"].find(name=>spawnSync(name,["-c","pass"]).status===0),oracle=python?JSON.parse(spawnSync(python,["-I","-X","utf8",pruneHere("🐍️.py"),pruneHere("cases.json")],{encoding:"utf8"}).stdout) as string[][]:expected;
 expect(oracle).toEqual(expected);
 cases.forEach((row,at)=>expect(killRecordPruneV1(row.names,row.now,row.policy),row.name).toEqual(expected[at]!));
});

test("a write prunes at most once per interval, so a burst of signals never reads the whole folder each time",()=>{
 const directory=mkdtempSync(join(tmpdir(),"kill-prune-")),now=1_000_000_000_000,day=86_400_000;
 try{
  recordKillV1({reason:"first",target:1,signal:"SIGKILL"},directory,now);
  writeFileSync(join(directory,`${now-2*day}-1-0.json`),"{}");
  recordKillV1({reason:"burst",target:2,signal:"SIGKILL"},directory,now+59_000);
  expect(records(directory)).toHaveLength(3);
  recordKillV1({reason:"later",target:3,signal:"SIGKILL"},directory,now+60_000);
  expect(records(directory)).toHaveLength(3);
  expect(records(directory).some(name=>name.startsWith(`${now-2*day}-`))).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a reader opens only the records whose name lies in its window",()=>{
 const directory=mkdtempSync(join(tmpdir(),"kill-window-")),now=1_000_000_000_000;
 try{
  writeFileSync(join(directory,`${now-3_600_000}-1-0.json`),killRecordLineV1({version:1,at:now,pid:1,ppid:1,command:"c",reason:"stale name",target:5,signal:"SIGKILL"}));
  expect(killSenderV1(5,directory,now)).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});
