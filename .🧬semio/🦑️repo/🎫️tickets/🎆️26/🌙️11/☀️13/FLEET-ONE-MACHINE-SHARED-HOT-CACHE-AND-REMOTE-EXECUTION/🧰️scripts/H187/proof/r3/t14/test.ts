/** 🕰️ Contract of the wait for a quiet partition: the bounded wait equals an independent Python model on seeded timelines, the announcement is readable while waiting and by the doctor after the bound, a retirement removes it, a stale record is ignored and the lines exist in both languages.
 * @see ../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,realpathSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../../🧰️framework/🛍️products/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../m15.json"with{type:"json"};
import{HOST_BUDGET_QUIET_POLICY_V1 as policy,currentQuietRetiresV1,quietHoldersTextV1,quietLineV1,readQuietRetiresV1,waitForQuietRetireV1,type QuietAttemptV1,type QuietHolderV1}from"../m12.ts";

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const directory=():string=>{const path=mkdtempSync(join(realpathSync(tmpdir()),"quiet-"));scratch.push(path);return path;};
const holder:QuietHolderV1={kind:"process",name:"cargo build",pid:4242};
type Case={name:string;maximumWaitMs:number;pollMs:number;cancelAtMs?:number;attempts:QuietAttemptV1["status"][];expected:{kind:string;polls:number;waitedMs:number}};
const world=(attempts:readonly QuietAttemptV1["status"][],cancelAtMs?:number)=>{
 let clock=1_000_000,index=0;const controller=new AbortController();if(cancelAtMs===0)controller.abort();const start=clock,seen:unknown[]=[],said:string[]=[];
 return{seen,said,controller,clock:()=>clock,start,
  attempt:async():Promise<QuietAttemptV1>=>({status:attempts[index++]??"held",holders:[holder]}),
  now:()=>clock,sleep:async(milliseconds:number)=>{clock+=milliseconds;if(cancelAtMs!==undefined&&clock-start>=cancelAtMs)controller.abort();},
  announce:(kind:string)=>{said.push(kind);}};
};
const run=spawnSync("python3",["-I",fileURLToPath(new URL("file:///Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H187/proof/r3/m13.py")),"gen","300","187"],{encoding:"utf8",maxBuffer:2**26});
test("the bounded wait equals the Python model on 300 seeded timelines and the cases validate their schema",async()=>{
 expect(run.status,run.stderr).toBe(0);const cases=JSON.parse(run.stdout) as Case[];let timedOut=0,cancelled=0,retired=0;
 for(const row of cases){
  expect(validateJsonSchemaSubset(schema.definitions.Case,row,schema),row.name).toEqual([]);
  const w=world(row.attempts,row.cancelAtMs),outcome=await waitForQuietRetireV1({image:"r",directory:directory(),attempt:w.attempt,now:w.now,sleep:w.sleep,signal:w.controller.signal,maximumWaitMs:row.maximumWaitMs,pollMs:row.pollMs,announce:w.announce});
  expect({kind:outcome.kind,polls:outcome.polls,waitedMs:outcome.waitedMs},row.name).toEqual(row.expected);
  timedOut+=outcome.kind==="timed-out"?1:0;cancelled+=outcome.kind==="cancelled"?1:0;retired+=outcome.kind==="retired"?1:0;
 }
 expect(timedOut).toBeGreaterThan(10);expect(cancelled).toBeGreaterThan(10);expect(retired).toBeGreaterThan(10);
});

test("the wait is announced while it lasts, names who holds the partition, and is gone once the image retired",async()=>{
 const dir=directory(),w=world(["held","held","retired"]),records:unknown[][]=[];
 const outcome=await waitForQuietRetireV1({image:"r",directory:dir,attempt:async()=>{records.push([...readQuietRetiresV1(dir)]);return w.attempt();},now:w.now,sleep:w.sleep,maximumWaitMs:60_000,pollMs:5_000,announce:w.announce});
 expect(outcome).toMatchObject({kind:"retired",polls:3,waitedMs:10_000});expect(w.said).toEqual(["waiting","retired"]);
 expect(records[0]).toEqual([]);expect(records[2]).toEqual([expect.objectContaining({image:"r",state:"waiting",sinceMs:w.start,polls:2,deadlineMs:w.start+60_000,holders:[holder]})]);
 expect(readQuietRetiresV1(dir)).toEqual([]);
 expect(validateJsonSchemaSubset(schema.definitions.Record,{image:"r",state:"waiting",sinceMs:1,atMs:2,deadlineMs:3,polls:1,holders:[holder]},schema)).toEqual([]);
});

test("a wait past its bound leaves a timed-out record with the last holders for the doctor, which ignores it once it is stale; a second image waits beside it",async()=>{
 const dir=directory(),w=world([]),other=world(["held"]);
 expect(await waitForQuietRetireV1({image:"g",directory:dir,attempt:other.attempt,now:other.now,sleep:other.sleep,maximumWaitMs:0,pollMs:1})).toMatchObject({kind:"timed-out"});
 const outcome=await waitForQuietRetireV1({image:"r",directory:dir,attempt:w.attempt,now:w.now,sleep:w.sleep,maximumWaitMs:20_000,pollMs:5_000,announce:w.announce});
 expect(outcome).toMatchObject({kind:"timed-out",polls:5,waitedMs:20_000,holders:[holder]});expect(w.said).toEqual(["waiting","timedOut"]);
 const records=readQuietRetiresV1(dir);expect(records.map(row=>[row.image,row.state]).sort()).toEqual([["g","timed-out"],["r","timed-out"]]);
 expect(currentQuietRetiresV1(dir,w.clock()+1000)).toHaveLength(2);expect(currentQuietRetiresV1(dir,w.clock()+policy.staleAfterMilliseconds+1)).toEqual([]);
});

test("a cancelled wait leaves no record, holders are listed within the shown bound, and every line exists in English and German",async()=>{
 const dir=directory(),w=world(["held","held"],3000);
 expect(await waitForQuietRetireV1({image:"r",directory:dir,attempt:w.attempt,now:w.now,sleep:w.sleep,signal:w.controller.signal,maximumWaitMs:60_000,pollMs:1_000,announce:w.announce})).toMatchObject({kind:"cancelled",polls:3});
 expect(readQuietRetiresV1(dir)).toEqual([]);expect(w.said).toEqual(["waiting","cancelled"]);
 const many=Array.from({length:8},(_,index):QuietHolderV1=>({kind:"lease",name:"lease"+index}));
 expect(quietHoldersTextV1(many,"en")).toBe("lease0, lease1, lease2, lease3, lease4, +3");expect(quietHoldersTextV1([],"en")).toBe("nobody listed");expect(quietHoldersTextV1([],"de")).toBe("niemand aufgelistet");
 for(const kind of["waiting","retired","timedOut","cancelled"] as const){
  const en=quietLineV1(kind,{image:"r",minutes:10,seconds:600,holders:"cargo",holdersDe:"cargo"},"en"),de=quietLineV1(kind,{image:"r",minutes:10,seconds:600,holders:"cargo",holdersDe:"cargo"},"de");
  expect(en).toContain("image r");expect(de).toContain("Image r");expect(en).not.toContain("{");expect(de).not.toContain("{");expect(en).not.toBe(de);
 }
 expect(policy.maximumWaitMilliseconds).toBe(600000);
});
