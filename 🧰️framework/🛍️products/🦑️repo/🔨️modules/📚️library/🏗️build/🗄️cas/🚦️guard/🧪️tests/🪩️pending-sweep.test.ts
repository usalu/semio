/** 🪩️ Contract: writes admitted while a sweep of the store runs for minutes leave nothing behind on it: five thousand control writes against one pending sweep keep the number of live promises flat and start the sweep once. */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";
import {createCasGuardV1,resetCasGuardsV1} from "../🟦️.ts";
import type {collectCasV1} from "../../🧹️collector/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("five thousand control writes against one pending sweep start it once and keep the live promises flat",async()=>{
 resetCasGuardsV1();
 const jsc=await import("bun:jsc") as {heapStats():{objectTypeCounts:Record<string,number>}},live=():number=>{Bun.gc(true);return jsc.heapStats().objectTypeCounts.Promise??0;};
 const root=mkdtempSync(join(tmpdir(),"guard-pending-"));scratch.push(root);mkdirSync(join(root,"v1"),{recursive:true});
 const policy={...CAS_POLICY_V1,capBytes:1_048_576,minimumCapBytes:1,minAgeMs:0},now=Date.now();
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:2_000_000,atMs:now}));
 let sweeps=0,release!:()=>void;const blocked=new Promise<void>(done=>{release=done;});
 const sweeper=(async()=>{sweeps++;await blocked;return {status:"collected",partial:false,dryRun:false,scanned:0,evicted:0,freedBytes:0,busy:0,skipped:0,totals:{},byReason:{}};}) as unknown as typeof collectCasV1;
 const guard=createCasGuardV1({root,policy,refuseOverCap:true,sweeper,partition:()=>({partition:"/v",totalBytes:2**40,freeBytes:2**39,role:"cache-host"})});
 await guard.admit(1000);
 const before=live();
 for(let round=0;round<5;round++)await Promise.all(Array.from({length:1000},()=>guard.admit(1000)));
 const after=live();
 expect(sweeps).toBe(1);
 expect(after-before).toBeLessThan(1000);
 release();await guard.settle();
});

test("a sweep that fails while no write waits for it is no unhandled rejection, and the next write starts a new one",async()=>{
 resetCasGuardsV1();
 const root=mkdtempSync(join(tmpdir(),"guard-failing-"));scratch.push(root);mkdirSync(join(root,"v1"),{recursive:true});
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:2_000_000,atMs:Date.now()}));
 const unhandled:unknown[]=[],listen=(reason:unknown):void=>{unhandled.push(reason);};process.on("unhandledRejection",listen);
 try{
  let sweeps=0;const sweeper=(async()=>{sweeps++;throw Error("sweep failed");}) as unknown as typeof collectCasV1;
  const guard=createCasGuardV1({root,policy:{...CAS_POLICY_V1,capBytes:1_048_576,minimumCapBytes:1,minAgeMs:0},refuseOverCap:true,sweeper,partition:()=>({partition:"/v",totalBytes:2**40,freeBytes:2**39,role:"cache-host"})});
  expect((await guard.admit(1000)).action).toBe("collect-background");await Bun.sleep(50);
  expect((await guard.admit(1000)).action).toBe("collect-background");await Bun.sleep(50);
  expect(sweeps).toBe(2);expect(unhandled).toEqual([]);
 }finally{process.off("unhandledRejection",listen);}
});
