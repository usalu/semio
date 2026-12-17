import {afterEach,expect,test} from "bun:test";
import {spawn,spawnSync,type ChildProcess} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshNoticeV1,meshPausedHealV1,meshPausedPlanV1,meshPlatformV1,meshPolicyV1,meshProcessCensusV1,meshResumeV1,meshSchemaV1,meshWardenHeldV1} from "../🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const here=import.meta.dir,fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🛟️paused.json"),"utf8")),platform=meshPlatformV1(),posix=platform!=="windows",children:ChildProcess[]=[],folders:string[]=[];
const temporary=()=>{const folder=mkdtempSync(join(tmpdir(),"mesh-paused-"));folders.push(folder);return folder;};
afterEach(()=>{for(const child of children.splice(0)){try{child.kill("SIGCONT");child.kill("SIGKILL");}catch{}}for(const folder of folders.splice(0))rmSync(folder,{recursive:true,force:true});});
const sleep=(milliseconds:number)=>new Promise(done=>setTimeout(done,milliseconds));
const state=(pid:number)=>spawnSync("ps",["-o","stat=","-p",String(pid)],{encoding:"utf8"}).stdout.trim();
const stopChild=async()=>{
 const child=spawn("/bin/sleep",["300"],{stdio:"ignore"});children.push(child);
 await sleep(100);child.kill("SIGSTOP");
 for(let attempt=0;attempt<60&&!state(child.pid!).startsWith("T");attempt++)await sleep(50);
 return child.pid!;
};
const journal=(root:string,owner:number,pids:number[])=>{const folder=join(root,"warden","suspensions");mkdirSync(folder,{recursive:true});writeFileSync(join(folder,`${owner}.json`),JSON.stringify({pid:owner,start:"",entries:[{id:"x",pid:pids[0],start:"",kind:"command",sinceMs:1,members:pids.slice(1).map(pid=>({pid,start:""}))}]}));};

test("the plan for stopped processes gives the cases of its language-agnostic fixture",()=>{
 const check=compileJsonSchemaSubset({$ref:"#/definitions/PausedFixture"},meshSchemaV1).validate(fixture);
 expect(check).toEqual([]);
 for(const row of fixture.cases)expect(meshPausedPlanV1({nowMs:row.nowMs,pressure:row.pressure,calmSinceMs:row.calmSinceMs,stopped:row.stopped,attempts:row.attempts}),row.name).toEqual(row.expected);
});

test("the warden's suspension journal holds a process only while the warden lives",()=>{
 const root=temporary(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:root};
 journal(root,process.pid,[4242,4243]);journal(root,2_000_000_000,[5151]);
 mkdirSync(join(root,"warden","pauses"),{recursive:true});
 writeFileSync(join(root,"warden","pauses","6161.json"),JSON.stringify({version:1,subject:{pid:6161,start:"x"},warden:{pid:process.pid,start:"x"},suspendedAtMs:1}));
 writeFileSync(join(root,"warden","pauses","6262.json"),JSON.stringify({version:1,subject:{pid:6262,start:"x"},warden:{pid:process.pid,start:"x"},suspendedAtMs:1,resumedAtMs:2}));
 expect([...meshWardenHeldV1(platform,environment,pid=>pid===process.pid)].sort()).toEqual([4242,4243,6161]);
});

test.skipIf(!posix)("the census lists every stopped process of the user with its name and age, flags the warden's, and resume refuses what is not the user's or not stopped and leaves the warden's alone",async()=>{
 const root=temporary(),directory=temporary(),environment={...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:root},mine=await stopChild(),held=await stopChild();
 journal(root,process.pid,[held]);
 const census=meshProcessCensusV1(directory,Date.now(),platform,environment),row=census.stopped.find(item=>item.pid===mine)!;
 expect(row.comm).toBe("sleep");expect(row.heldByWarden).toBe(false);expect(row.stoppedForMs).toBeGreaterThanOrEqual(0);
 expect(census.stopped.find(item=>item.pid===held)?.heldByWarden).toBe(true);
 expect(census.stopped.every(item=>item.pid!==1&&item.pid!==process.pid)).toBe(true);
 const result=meshResumeV1(directory,[mine,held,1,process.pid],platform,meshPolicyV1,environment);
 expect(result).toEqual({resumed:[{pid:mine,comm:"sleep"}],refused:[1,process.pid],held:[held]});
 await sleep(100);
 expect(state(mine)).not.toMatch(/^T/u);expect(state(held)).toMatch(/^T/u);
});

test("the self-heal resumes after the calm window with back-off, never the warden's, and reports each outcome once in both languages",()=>{
 const directory=temporary(),sent:number[]=[],stopped=[{pid:11,ppid:1,comm:"Codex",stoppedForMs:60_000,heldByWarden:false},{pid:12,ppid:1,comm:"bun",stoppedForMs:60_000,heldByWarden:true}];
 const heal=(nowMs:number,pressure:string,state:Record<string,unknown>,ok=true)=>meshPausedHealV1(directory,state,{nowMs,platform:"macos",census:()=>({stopped,zombies:[]}),pressure:()=>pressure,kill:(pid:number)=>{sent.push(pid);return ok;}});
 const state:Record<string,unknown>={};
 expect(heal(1_000_000,"normal",state).events).toEqual([]);
 expect(heal(1_010_000,"critical",state).events).toEqual([]);expect(state.calmSinceMs).toBeNull();
 expect(heal(1_020_000,"warn",state).events).toEqual([]);
 expect(sent).toEqual([]);
 const first=heal(1_041_000,"warn",state);
 expect(sent).toEqual([11]);
 expect(first.events.map(event=>[event.outcome,event.pid])).toEqual([["resumed",11]]);
 expect(first.events[0].notice.en).toContain("SIGCONT");expect(first.events[0].notice.de).toContain("SIGCONT");
 expect(heal(1_050_000,"normal",state).events).toEqual([]);expect(sent).toEqual([11]);
 expect(heal(1_082_000,"normal",state).events.map(event=>event.outcome)).toEqual(["resumed"]);expect(sent).toEqual([11,11]);
 const failing:Record<string,unknown>={calmSinceMs:0,attempts:{"11:Codex":{count:meshPolicyV1.paused.maximumAttempts,atMs:0}}};
 expect(heal(5_000_000,"normal",failing).events.map(event=>event.outcome)).toEqual(["exhausted"]);
 expect(heal(5_001_000,"normal",failing).events).toEqual([]);
 const lines=readFileSync(join(directory,"paused-heal.jsonl"),"utf8").trimEnd().split("\n").map(line=>JSON.parse(line));
 expect(lines.map(line=>line.outcome)).toEqual(["resumed","resumed","exhausted"]);
 expect(meshNoticeV1("paused.failed",{name:"Codex",pid:1,attempt:1,pressure:"warn"}).de).toContain("SIGCONT");
});
