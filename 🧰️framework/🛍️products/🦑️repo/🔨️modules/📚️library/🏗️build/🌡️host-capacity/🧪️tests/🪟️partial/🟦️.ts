/** 🧪️ Tests for build host-capacity partial. */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readHostCapacityPolicyV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {runCapacityCommandV1} from "../../⌨️command/🟦️.ts";
import {recordKillV1} from "../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🪦️death-note/🟦️.ts";

/** 🪟️ Contract: `repo capacity status` says in the selected language when the host counters are partial (a Windows probe failed), and prints nothing extra for a complete sample (the memory guard and the disk watermarks follow the status line either way). */
const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,sampleMaximumAgeMilliseconds:0}});
const host=(over:Partial<HostSampleV1>={}):HostSampleV1=>({version:1,atMs:Date.now(),platform:"win32",cores:8,totalMegabytes:16384,availableMegabytes:9000,pressure:"warn",swapUsedMegabytes:null,swapOutMegabytesPerSecond:null,load:null,openFiles:null,openFilesMaximum:null,attachedImages:null,...over});
const status=async(sample:HostSampleV1,language:string,args:string[]=["status"])=>{
 const directory=mkdtempSync(join(tmpdir(),"hcp-"));roots.push(directory);const lines:string[]=[];
 expect(await runCapacityCommandV1(args,{environment:{LANG:language},write:line=>{lines.push(line);},workspace:null,directory,killJournalDirectory:join(directory,"kills"),policy,sample:async()=>({host:sample,swappedOutMegabytes:null})})).toBe(0);
 return lines;
};

test("a partial sample adds one line in the selected language and the JSON snapshot carries the marker",async()=>{
 const english=await status(host({counters:"partial"}),"en_US.UTF-8"),german=await status(host({counters:"partial"}),"de_DE.UTF-8");
 expect(english.length).toBe(5);expect(english[3]).toBe("Kill journal: no signal recorded in the last 24 h");expect(english[4]).toMatch(/^Disk watermarks:/u);expect(english[1]).toMatch(/win32 memory counters could not be read \(probe failed\)/u);expect(english[2]).toBe("Memory guard: no warden is running on this machine");
 expect(german[1]).toMatch(/Speicherzähler von win32 konnten nicht gelesen werden \(Probe fehlgeschlagen\)/u);
 expect(JSON.parse((await status(host({counters:"partial"}),"en_US.UTF-8",["status","--json"]))[0]!).host.counters).toBe("partial");
});

test("a complete sample prints the status line, the memory guard line, the kill journal line and the disk watermark line alone",async()=>{
 const lines=await status(host(),"en_US.UTF-8");expect(lines.length).toBe(4);expect(lines[1]).toBe("Memory guard: no warden is running on this machine");expect(lines[2]).toBe("Kill journal: no signal recorded in the last 24 h");expect(lines[3]).toMatch(/^Disk watermarks:/u);
});

test("JSON status exposes only the bounded advisory handover record",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"hcp-handover-"));roots.push(directory);const warden=join(directory,"warden"),lines:string[]=[];mkdirSync(warden);
 const record={version:1,atMs:1234,pid:100,code:"a".repeat(16),candidateCode:"b".repeat(16),outcome:"unready"};writeFileSync(join(warden,"handover-status.json"),JSON.stringify(record));
 expect(await runCapacityCommandV1(["status","--json"],{environment:{LANG:"en_US.UTF-8"},write:line=>lines.push(line),workspace:null,directory,killJournalDirectory:join(directory,"kills"),policy,sample:async()=>({host:host(),swappedOutMegabytes:null})})).toBe(0);
 expect(JSON.parse(lines[0]!).wardenHandover).toEqual({...record,ownerCurrent:null});
});

test("a death nobody reported is traceable: the status prints the last cancel of the warden and the kill journal, in the selected language and in the JSON",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"hcp-"));roots.push(directory);
 const now=1_796_643_912_000,journal=join(directory,"kills"),alarm=(action:string,atMs:number,pid:number)=>JSON.stringify({version:1,atMs,observed:false,level:"danger",action,reason:"danger",id:`${pid}.51a77536`,pid,kind:"bun-eval",owner:"o",megabytes:258,trigger:"swap-ceiling",host:{},text:{en:`[warden] ${action} bun-eval pid ${pid}`,de:`[Wächter] ${action} bun-eval pid ${pid}`}});
 mkdirSync(join(directory,"warden"),{recursive:true});
 writeFileSync(join(directory,"warden","alarms.jsonl"),[alarm("cancel",now-4_000,2865),alarm("resume",now-1_000,12584)].join("\n")+"\n");
 recordKillV1({reason:"warden-cancel 2865.51a77536 danger/swap-ceiling bun-eval root 2865",target:2865,signal:"SIGKILL"},journal,now-4_000);
 const run=async(language:string,args:string[]=["status"])=>{const lines:string[]=[];expect(await runCapacityCommandV1(args,{environment:{LANG:language},write:line=>{lines.push(line);},workspace:null,directory,killJournalDirectory:journal,now:()=>now,policy,sample:async()=>({host:host(),swappedOutMegabytes:null})})).toBe(0);return lines;};
 const english=await run("en_US.UTF-8"),german=await run("de_DE.UTF-8");
 expect(english.some(line=>line==="Memory guard: no warden is running on this machine")).toBe(true);
 expect(english).toContain("Memory guard: last cancel, 4 s ago, of pid 2865, a process the warden ended (a SIGKILLed process cannot report it itself): [warden] cancel bun-eval pid 2865");
 expect(english.find(line=>line.startsWith("Kill journal:"))).toBe("Kill journal: 1 signal(s) sent by this repo's tooling in the last 24 h, newest first: warden-cancel 2865.51a77536 danger/swap-ceiling bun-eval root 2865 [warden-cancel, SIGKILL] to 2865 (sender pid "+process.pid+", 4 s ago)");
 expect(german.find(line=>line.includes("letzter Abbruch"))).toContain("vor 4 s, von pid 2865");expect(german.find(line=>line.startsWith("Kill-Journal:"))).toContain("an 2865");
 const json=JSON.parse((await run("en_US.UTF-8",["status","--json"]))[0]!);
 expect(json.lastCancel).toMatchObject({pid:2865,action:"cancel"});expect(json.kills).toMatchObject([{target:2865,signal:"SIGKILL"}]);
});
