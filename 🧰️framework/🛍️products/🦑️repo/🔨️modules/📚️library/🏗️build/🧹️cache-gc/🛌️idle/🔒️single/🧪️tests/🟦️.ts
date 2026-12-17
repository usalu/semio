/** 🧪️ Tests for the single-instance lease of the idle cache collector: the verdicts against an independent Python model on a language-agnostic corpus, and the lease on a real directory. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import corpus from "./🔣️.json";
import {idleCollectorInvocationV1,liveIdleCollectorV1,tryAcquireIdleCollectorV1,withIdleCollectorAdmissionV1} from "../🟦️.ts";

const roots:string[]=[],fresh=():string=>{const root=mkdtempSync(join(tmpdir(),"idle-gc-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const SELF={pid:7001,startMs:1800000000000},OTHER={pid:7002,startMs:1800000001000};
const record=(directory:string):string=>join(directory,"idle-gc","holder.json");

test("the verdict of a lease and the recognition of the idle command equal the independent Python model on the corpus",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(corpus),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as {cases:string[];invocations:boolean[]};
 expect<string[]>(corpus.cases.map(row=>{
  const directory=fresh();
  if(row.record!==null){mkdirSync(join(directory,"idle-gc"));writeFileSync(record(directory),typeof row.record==="string"?row.record:JSON.stringify(row.record));}
  const lease=tryAcquireIdleCollectorV1(directory,{self:SELF,alive:()=>row.alive});
  return lease.acquired?"acquired":"refused";
 })).toEqual(expected.cases);
 expect(corpus.invocations.map(row=>idleCollectorInvocationV1(row.args))).toEqual(expected.invocations);
});

test("a second idle collector is refused at once while the first lives, and takes over after the first released or died",()=>{
 const directory=fresh(),alive=new Set([SELF.pid]);
 const first=tryAcquireIdleCollectorV1(directory,{self:SELF,alive:holder=>alive.has(holder.pid)});
 expect(first.acquired).toBe(true);
 const second=tryAcquireIdleCollectorV1(directory,{self:OTHER,alive:holder=>alive.has(holder.pid)});
 expect(second).toEqual({acquired:false,holder:SELF});
 expect(liveIdleCollectorV1(directory,{alive:holder=>alive.has(holder.pid)})).toEqual(SELF);
 if(first.acquired)first.release();
 expect(existsSync(record(directory))).toBe(false);
 expect(liveIdleCollectorV1(directory,{alive:()=>true})).toBeUndefined();
 const third=tryAcquireIdleCollectorV1(directory,{self:OTHER,alive:holder=>alive.has(holder.pid)});
 expect(third.acquired).toBe(true);
 alive.delete(OTHER.pid);
 const fourth=tryAcquireIdleCollectorV1(directory,{self:SELF,alive:holder=>alive.has(holder.pid)});
 expect(fourth.acquired).toBe(true);
 expect(JSON.parse(readFileSync(record(directory),"utf8"))).toEqual(SELF);
 if(third.acquired)third.release();
 expect(JSON.parse(readFileSync(record(directory),"utf8"))).toEqual(SELF);
});

test("the liveness is the one of the lane pool: a reused pid does not hold the lease, this process does",()=>{
 const directory=fresh(),first=tryAcquireIdleCollectorV1(directory);
 expect(first.acquired).toBe(true);
 expect(tryAcquireIdleCollectorV1(directory).acquired).toBe(false);
 expect(liveIdleCollectorV1(directory)?.pid).toBe(process.pid);
 const reused=fresh();mkdirSync(join(reused,"idle-gc"));writeFileSync(record(reused),JSON.stringify({pid:process.pid,startMs:1000}));
 expect(liveIdleCollectorV1(reused)).toBeUndefined();
 expect(tryAcquireIdleCollectorV1(reused).acquired).toBe(true);
 if(first.acquired)first.release();
});

test("many collectors that start together leave exactly one holder",async()=>{
 const directory=fresh(),leases=await Promise.all(Array.from({length:12},(_,index)=>Promise.resolve().then(()=>tryAcquireIdleCollectorV1(directory,{self:{pid:9000+index,startMs:1800000000000+index},alive:()=>true}))));
 expect(leases.filter(lease=>lease.acquired).length).toBe(1);
});

test("an idle collector declines capacity immediately while explicit collection keeps ordinary admission",async()=>{
 const messages:string[]=[],mode:boolean[]=[],write=(line:string)=>messages.push(line);
 const refused=Object.assign(new Error("no room for idle collection"),{code:"not-admitted-at-once"});
 const run=async(options:Readonly<{immediate?:true}>)=>{mode.push(options.immediate===true);throw refused;};
 await withIdleCollectorAdmissionV1(["cache","gc","--idle"],run,write);
 await expect(withIdleCollectorAdmissionV1(["cache","gc"],run,write)).rejects.toBe(refused);
 const failure=new Error("collector failed");
 await expect(withIdleCollectorAdmissionV1(["cache","gc","--idle"],async()=>{throw failure;},write)).rejects.toBe(failure);
 expect(mode).toEqual([true,false]);
 expect(messages).toEqual([refused.message]);
});

test("below the disk reserve the idle collector is queued with a priority class and a refusal is still told; above it it is immediate and a refusal is reported as skipped",async()=>{
 const refused=Object.assign(new Error("no room"),{code:"not-admitted-at-once"}),seen:{immediate:boolean;priority:string|undefined}[]=[],variable="SEMIO_HOST_CAPACITY_PRIORITY",kept=process.env[variable];
 delete process.env[variable];
 const run=async(options:Readonly<{immediate?:true}>)=>{seen.push({immediate:options.immediate===true,priority:process.env[variable]});};
 expect(await withIdleCollectorAdmissionV1(["cache","gc","--idle"],run,()=>undefined,()=>true)).toBe("ran");
 expect(await withIdleCollectorAdmissionV1(["cache","gc","--idle"],run,()=>undefined,()=>false)).toBe("ran");
 expect(seen).toEqual([{immediate:false,priority:"interactive"},{immediate:true,priority:undefined}]);
 expect(process.env[variable]).toBeUndefined();
 expect(await withIdleCollectorAdmissionV1(["cache","gc","--idle"],async()=>{throw refused;},()=>undefined)).toBe("skipped");
 if(kept!==undefined)process.env[variable]=kept;
});
