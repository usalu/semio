/** 🚛️ Contract: a unit beyond the host of its requester waits at most the schema's claim deadline (seconds) for a larger machine to claim it, reports its wait in English and German, honours cancellation and then answers `beyond-host-local` so the caller compiles it alone under the memory warden; it never waits passively for a machine that does not take it.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import headroom from "./headroom.json";
import headroomSchema from "./headroom.schema.json";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {OFFLOAD_POLICY_V1,offloadTextV1} from "../../📐️policy/🟦️.ts";
import {awaitBeyondHostV1,expectedLocalWaitMillisecondsV1,type BeyondHostAttemptV1} from "../🟦️.ts";
import cases from "./🔣️.json";

type Row=Readonly<{kind:"done"}>|Readonly<{kind:"local";reason:never;detail:string}>;
const clock=()=>{let at=0;return{now:()=>at,sleep:async(milliseconds:number)=>{at+=milliseconds;},advance:(milliseconds:number)=>{at+=milliseconds;}};};
const local=(reason:string,detail=""):Row=>({kind:"local",reason:reason as never,detail});

test("the declared claim deadline is seconds, never an hour, with a progress line well inside it",()=>{
 expect(OFFLOAD_POLICY_V1.beyondHost).toEqual({claimMilliseconds:20000,claimMaximumMilliseconds:1800000,localDrainMilliseconds:600000,progressMilliseconds:5000,retryMilliseconds:2000});
 expect(OFFLOAD_POLICY_V1.beyondHost.claimMilliseconds).toBeLessThanOrEqual(60000);
});

test("a busy fleet is waited for and the unit runs there when a machine takes it: no refusal, no local answer",async()=>{
 const time=clock();let tries=0;const lines:string[]=[];
 const answer=await awaitBeyondHostV1<Row>({crate:"semio_hub_cad_component",now:time.now,sleep:time.sleep,attempt:async()=>++tries<3?local("no-idle-machine"):{kind:"done"},queue:async()=>({queued:2,holders:["g1-server"],typicalSeconds:90}),report:text=>lines.push(text)});
 expect(answer).toEqual({kind:"done"});
 expect(tries).toBe(3);
 expect(lines.length).toBeGreaterThan(0);
 for(const line of lines){const [en,de]=line.split("\n");expect(en).toContain("larger one");expect(de).toContain("größere");expect(en).toContain("2 waiting");expect(en).toContain("g1-server");expect(en).toContain("90 s");}
});

test("the wait ends at the claim deadline with the local fallback, announced in English and German",async()=>{
 const time=clock();const lines:string[]=[];let tries=0;
 const answer=await awaitBeyondHostV1<Row>({crate:"c",now:time.now,sleep:time.sleep,claimMilliseconds:6000,retryMilliseconds:2000,attempt:async()=>{tries++;return local("infrastructure","scheduler away");},queue:async()=>undefined,report:text=>lines.push(text)});
 expect(answer).toMatchObject({kind:"local",reason:"beyond-host-local"});
 expect(tries).toBeGreaterThanOrEqual(2);
 expect(time.now()).toBeLessThanOrEqual(6000);
 const last=lines.at(-1)!.split("\n");
 expect(last[0]).toContain("compiles here alone");expect(last[1]).toContain("allein");
 const unclaimed=await awaitBeyondHostV1<Row>({crate:"c",now:time.now,sleep:time.sleep,claimMilliseconds:6000,attempt:async()=>local("queue-timeout"),queue:async()=>undefined,report:()=>undefined});
 expect(unclaimed).toMatchObject({reason:"beyond-host-local"});
});

test("a reason no larger machine can fix falls back at once instead of waiting",async()=>{
 for(const reason of ["no-compatible-worker","remote-failed-local-redo","incomplete-inputs","not-portable","pin-failed","no-credential"]){
  let tries=0;
  const answer=await awaitBeyondHostV1<Row>({crate:"c",attempt:async()=>{tries++;return local(reason,"x");},queue:async()=>undefined,report:()=>undefined});
  expect(answer,reason).toMatchObject({kind:"local",reason:"beyond-host-local"});
  expect(tries,reason).toBe(1);
 }
});

test("a machine that accepts the connection but never takes the action costs the claim deadline, not an hour",async()=>{
 const started=Date.now();let tries=0;
 const answer=await awaitBeyondHostV1<Row>({crate:"c",claimMilliseconds:300,retryMilliseconds:20,progressMilliseconds:50,attempt:async(remaining)=>{tries++;await new Promise(done=>setTimeout(done,remaining));return local("queue-timeout","unclaimed");},queue:async()=>undefined,report:()=>undefined});
 expect(answer).toMatchObject({kind:"local",reason:"beyond-host-local"});
 expect(tries).toBe(1);
 expect(Date.now()-started).toBeLessThan(3000);
});

test("cancellation ends the wait at once as cancelled, before and during an attempt",async()=>{
 const before=new AbortController();before.abort();let tries=0;
 expect(await awaitBeyondHostV1<Row>({crate:"c",signal:before.signal,attempt:async()=>{tries++;return{kind:"done"};},queue:async()=>undefined,report:()=>undefined})).toEqual({kind:"local",reason:"cancelled",detail:""});
 expect(tries).toBe(0);
 const during=new AbortController();
 const answer=await awaitBeyondHostV1<Row>({crate:"c",signal:during.signal,attempt:async()=>{during.abort();return local("cancelled");},queue:async()=>undefined,report:()=>undefined});
 expect(answer).toEqual({kind:"local",reason:"cancelled",detail:""});
});

test("progress is reported while an attempt waits in the queue, every progress interval",async()=>{
 const lines:string[]=[];
 const answer=await awaitBeyondHostV1<Row>({crate:"c",progressMilliseconds:10,attempt:async()=>{await new Promise(done=>setTimeout(done,75));return{kind:"done"};},queue:async()=>({queued:1,holders:[],typicalSeconds:5}),report:text=>lines.push(text)});
 expect(answer).toEqual({kind:"done"});
 expect(lines.length).toBeGreaterThanOrEqual(3);
 expect(lines[0]!.split("\n").length).toBe(2);
 expect(offloadTextV1("en","beyondHost.fallback",{crate:"c",reason:"r",seconds:20})).toContain("compiles here alone");
});

test("a worker that is known to exist but busy is waited for as long as the unit would wait here for its memory, never longer than the maximum, and a unit that can run here at once falls back after the plain claim",async()=>{
 const time=clock();let tries=0;const lines:string[]=[];
 const answer=await awaitBeyondHostV1<Row>({crate:"semio_hub_note_component",now:time.now,sleep:time.sleep,localWaitMilliseconds:()=>600000,attempt:async remaining=>{tries++;time.advance(remaining);return local("queue-timeout","unclaimed");},queue:async()=>({queued:1,holders:["g1-m15","g1-m10"]}),report:text=>lines.push(text)});
 expect(answer).toMatchObject({kind:"local",reason:"beyond-host-local"});
 expect(time.now()).toBeGreaterThan(OFFLOAD_POLICY_V1.beyondHost.claimMilliseconds);
 expect(time.now()).toBeLessThanOrEqual(600000+OFFLOAD_POLICY_V1.beyondHost.retryMilliseconds);
 expect(tries).toBeGreaterThanOrEqual(2);
 const quick=clock();let first=0;
 const plain=await awaitBeyondHostV1<Row>({crate:"c",now:quick.now,sleep:quick.sleep,localWaitMilliseconds:()=>0,attempt:async remaining=>{first++;quick.advance(remaining);return local("queue-timeout","unclaimed");},queue:async()=>undefined,report:()=>undefined});
 expect(plain).toMatchObject({reason:"beyond-host-local"});expect(first).toBe(1);expect(quick.now()).toBe(OFFLOAD_POLICY_V1.beyondHost.claimMilliseconds);
});

test("the texts say whether the unit is larger than this machine or only above its per-unit budget and then never claim that the machine lacks the memory, in both languages",async()=>{
 for(const budget of [false,true]){
  const time=clock();const lines:string[]=[];
  await awaitBeyondHostV1<Row>({crate:"c",now:time.now,sleep:time.sleep,budget,claimMilliseconds:4000,retryMilliseconds:2000,attempt:async()=>local("infrastructure"),queue:async()=>undefined,report:text=>lines.push(text)});
  const [en,de]=lines.at(-1)!.split("\n");
  expect(en.includes("which does carry it"),String(budget)).toBe(budget);expect(de.includes("die sie aber trägt"),String(budget)).toBe(budget);
  expect(en.includes("needs more memory than this machine carries"),String(budget)).toBe(!budget);expect(de.includes("braucht mehr Speicher als diese Maschine hat"),String(budget)).toBe(!budget);
 }
});

test("the expected local wait of every vector of the language-agnostic fixture is as written",()=>{
 for(const row of cases.localWaitCases)expect(expectedLocalWaitMillisecondsV1({peakMegabytes:row.peakMegabytes??undefined,availableBytes:row.availableBytes??undefined,totalBytes:row.totalBytes,marginBasisPoints:row.marginBasisPoints,drainMilliseconds:cases.localDrainMilliseconds}),row.name).toBe(row.expected);
});

test("every case of the language-agnostic fixture answers as written, inside the claim deadline",async()=>{
 expect(cases.claimMilliseconds).toBe(OFFLOAD_POLICY_V1.beyondHost.claimMilliseconds);
 expect(cases.retryMilliseconds).toBe(OFFLOAD_POLICY_V1.beyondHost.retryMilliseconds);
 for(const row of cases.cases){
  const time=clock();let tries=0;const controller=new AbortController(),extra=row as {localWaitMilliseconds?:number};
  const answer=await awaitBeyondHostV1<Row>({crate:"c",now:time.now,sleep:time.sleep,signal:controller.signal,...extra.localWaitMilliseconds===undefined?{}:{localWaitMilliseconds:()=>extra.localWaitMilliseconds},attempt:async()=>{const step=row.repeat===true?row.attempts[0]!:row.attempts[Math.min(tries,row.attempts.length-1)]!;tries++;if(step==="cancelled")controller.abort();return step==="done"?{kind:"done"}:local(step);},queue:async()=>undefined,report:()=>undefined});
  expect(answer.kind==="done"?"done":answer.reason,row.name).toBe(row.result);
  if("tries" in row)expect(tries,row.name).toBe((row.tries) as never);
  if("minimumTries" in row)expect(tries,row.name).toBeGreaterThanOrEqual(row.minimumTries as number);
  expect(time.now(),row.name).toBeLessThanOrEqual(extra.localWaitMilliseconds===undefined?cases.claimMilliseconds:(row as {maximumWindow?:number}).maximumWindow??cases.claimMaximumMilliseconds);
 }
});


test("broker headroom and physical memory both bound the local wait",()=>{
 const db=new Database(":memory:");expect(validateJsonSchemaSubset(headroomSchema,headroom)).toEqual([]);expect((db.query("SELECT json_valid(?1) AS valid").get(JSON.stringify(headroom)) as {valid:number}).valid).toBe(1);
 try{for(const row of headroom){const oracle=db.query("SELECT CASE WHEN ?1=1 OR ?2=0 THEN 600000 ELSE 0 END AS result").get(row.brokerWait===null?null:Number(row.brokerWait),Number(row.physicalEnough)) as {result:number};expect(oracle.result).toBe(row.expected);expect(expectedLocalWaitMillisecondsV1({peakMegabytes:6144,availableBytes:row.physicalEnough?9663676416:5976850432,totalBytes:17179869184,marginBasisPoints:1500,drainMilliseconds:600000,brokerWait:row.brokerWait??undefined})).toBe(row.expected);}}finally{db.close();}
});

test("asynchronous broker wait is refreshed after a claim timeout and ends when headroom returns",async()=>{
 const time=clock();let tries=0,probes=0;
 const answer=await awaitBeyondHostV1<Row>({crate:"c",now:time.now,sleep:time.sleep,localWaitMilliseconds:async()=>++probes===1?600000:0,attempt:async remaining=>{tries++;time.advance(remaining);return local("queue-timeout");},queue:async()=>undefined,report:()=>undefined});
 expect(answer).toMatchObject({reason:"beyond-host-local"});expect(tries).toBe(2);expect(probes).toBeGreaterThanOrEqual(2);expect(time.now()).toBeLessThanOrEqual(600000);
});


test("cancellation interrupts a pending headroom observation",async()=>{
 const controller=new AbortController();let begin!:()=>void;const started=new Promise<void>(resolve=>{begin=resolve;});
 const result=awaitBeyondHostV1<Row>({crate:"c",signal:controller.signal,localWaitMilliseconds:()=>{begin();return new Promise<number>(()=>{});},attempt:async()=>local("queue-timeout"),queue:async()=>undefined,report:()=>undefined});
 await started;controller.abort();expect(await result).toEqual({kind:"local",reason:"cancelled",detail:""});
});


test("a broker-blocked unit retries remote despite physically free memory",async()=>{
 const time=clock();let tries=0;
 const answer=await awaitBeyondHostV1<Row>({crate:"c",now:time.now,sleep:time.sleep,localWaitMilliseconds:async()=>expectedLocalWaitMillisecondsV1({peakMegabytes:6144,availableBytes:9663676416,totalBytes:17179869184,marginBasisPoints:1500,drainMilliseconds:600000,brokerWait:true}),attempt:async remaining=>{tries++;if(tries===1){time.advance(remaining);return local("queue-timeout");}return {kind:"done"};},queue:async()=>undefined,report:()=>undefined});
 expect(answer).toEqual({kind:"done"});expect(tries).toBe(2);expect(time.now()).toBeGreaterThan(20000);expect(time.now()).toBeLessThan(600000);
});
