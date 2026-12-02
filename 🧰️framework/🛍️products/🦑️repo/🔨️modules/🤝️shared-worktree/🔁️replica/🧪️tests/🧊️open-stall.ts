/** 🧊️ Contract: a store read of the open that never returns (a hard network mount, a folder that waits for consent) neither holds the open nor the daemon: the open returns within its deadline, reports `store-unreachable` with the stalled step, leaves the step to the catch-up and an abort ends the open at once.
 * @see ./🧫️fixtures/🧊️open-stall.json the cases */
import {afterAll,expect,mock,test} from "bun:test";
import * as real from "node:fs/promises";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🧫️fixtures/🧊️open-stall.json" with {type:"json"};
import {StoreStalledV1,withinDeadlineV1} from "../../🛡️resilience/🟦️.ts";
import type {ReplicaEventV1} from "../🟦️.ts";

let hang:((path:string)=>boolean)|undefined;
const originals={...real};
const stalling=(op:string)=>(...args:unknown[])=>{
 const path=String(args[0]);
 if(hang?.(path))return new Promise<never>(()=>{});
 return (originals as unknown as Record<string,(...inner:unknown[])=>unknown>)[op]!(...args);
};
mock.module("node:fs/promises",()=>({...originals,...Object.fromEntries(["stat","lstat","readFile","readdir","open"].map(op=>[op,stalling(op)]))}));
const {catchUpReplicaV1,closeReplicaV1,openReplicaV1,runV1,seedV1}=await import("../🟦️.ts");

const scratch:string[]=[];
const temp=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`replica-open-stall-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const seeded=async(label:string)=>{
 const worktree=temp(`${label}-w`),storeRoot=temp(`${label}-s`);
 writeFileSync(join(worktree,"a.txt"),"a\n");
 const options={worktree,storeRoot,originId:"stall",groupId:"g0",pollMilliseconds:20,watch:false,openStoreMilliseconds:fixture.deadlineMilliseconds};
 await seedV1(options);
 return options;
};

for(const row of fixture.deadline)test(`withinDeadlineV1 ${row.name}`,async()=>{
 const controller=new AbortController(),work=row.work==="value"?async()=>"value":()=>new Promise<string>(()=>{});
 const run=withinDeadlineV1(work,row.milliseconds??Infinity,controller.signal);
 if(row.abort===true)setTimeout(()=>{controller.abort(Error("stop"));},20);
 const outcome=await run.then(value=>value,error=>error instanceof StoreStalledV1?"StoreStalledV1":(error as Error).message==="stop"?"abort":String(error));
 expect(outcome).toBe(row.expect);
});

for(const row of fixture.stalls)test(`the open returns and reports ${row.reason} when ${row.step} never answers`,async()=>{
 const options=await seeded(row.step),events:ReplicaEventV1[]=[],started=Date.now();
 hang=path=>path.startsWith(options.storeRoot)&&path.endsWith(row.match);
 const replica=await openReplicaV1(options,event=>{events.push(event);});
 expect(Date.now()-started).toBeLessThan(fixture.limitMilliseconds);
 expect(events.filter(event=>event.event==="store-unreachable").map(event=>event.reason)).toEqual([row.reason]);
 hang=undefined;
 await catchUpReplicaV1(replica);
 expect(await catchUpReplicaV1(replica)).toBe(0);
 await closeReplicaV1(replica);
});

test("an abort ends a daemon whose open is blocked on the local state",async()=>{
 const options=await seeded("abort"),controller=new AbortController(),events:ReplicaEventV1[]=[];
 hang=path=>path.endsWith("state.ckp");
 const run=runV1({...options,openNoticeMilliseconds:30},controller.signal,event=>{events.push(event);}).then(()=>"returned",()=>"aborted");
 await Bun.sleep(150);
 controller.abort();
 expect(await Promise.race([run,Bun.sleep(fixture.limitMilliseconds).then(()=>"hung")])).toBe("aborted");
 hang=undefined;
 expect(events.some(event=>event.event==="error"&&event.stage==="open")).toBe(true);
});
