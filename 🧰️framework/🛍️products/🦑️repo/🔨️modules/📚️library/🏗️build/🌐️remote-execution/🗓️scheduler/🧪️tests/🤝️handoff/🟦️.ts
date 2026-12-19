/** 🤝️ Contract: the process that a scheduler hand-over replaces leaves its final operation table beside the journal (named by its pid, whole or not there, taken once); the successor restores every queued and executing operation of it, so a requester that asks for a name the successor does not know yet is held until the table is taken instead of being told the operation is lost, and the file name and content equal an independent reader. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync,existsSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readSchedulerJournalWriterV1,schedulerHandoffPathV1,takeSchedulerHandoffV1,writeSchedulerHandoffV1,writeSchedulerJournalV1,type SchedulerJournalRowV1} from "../../📓️journal/🟦️.ts";
import {RemoteExecutionSchedulerV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const row=(item:typeof vectors.rows[number]):SchedulerJournalRowV1=>({id:item.id,instance:"main",action:{hash:item.hash,size:1},platform:[],timeoutSeconds:60,stage:item.stage as "QUEUED",attempt:1,failures:0,offload:false,...("worker" in item?{worker:item.worker,runningMilliseconds:5}:{})});
const scheduler=()=>new RemoteExecutionSchedulerV1({content:{} as never,unmatchedSeconds:30,lingerSeconds:30,leaseSeconds:10,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,resumeGraceSeconds:60});
const folder=()=>{const path=mkdtempSync(join(tmpdir(),"handoff-"));scratch.push(path);return path;};

test("the name of the final table is the journal's name with the writer's pid, as the independent reader names it",async()=>{
 for(const item of vectors.names)expect(schedulerHandoffPathV1(item.journal,item.pid)).toBe(item.handoff);
 if(!python)return;
 const child=Bun.spawn([python,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({names:vectors.names})),stdout:"pipe"}),text=await new Response(child.stdout).text();
 expect(JSON.parse(text).names).toEqual(vectors.names.map(item=>item.handoff));
});

test("the final table keeps the queued and executing operations only, is taken once and removed, a stale or damaged one is no table, and the journal names its writer",async()=>{
 const directory=folder(),journal=join(directory,"build-scheduler.operations.json"),file=schedulerHandoffPathV1(journal,4242),rows=vectors.rows.map(row);
 writeSchedulerJournalV1(journal,[],1000,4242);expect(readSchedulerJournalWriterV1(journal)).toBe(4242);expect(readSchedulerJournalWriterV1(join(directory,"none.json"))).toBeUndefined();
 writeSchedulerHandoffV1(file,rows,10_000,4242);
 if(python){
  const child=Bun.spawn([python,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({names:[],file})),stdout:"pipe"}),seen=JSON.parse(await new Response(child.stdout).text()).file;
  expect(seen).toEqual({writer:4242,ids:vectors.kept});
 }
 const taken=takeSchedulerHandoffV1(file,12_000,5000);
 expect(taken?.map(item=>item.id)).toEqual(vectors.kept);expect(existsSync(file)).toBe(false);expect(takeSchedulerHandoffV1(file,12_000,5000)).toBeUndefined();
 writeSchedulerHandoffV1(file,rows,10_000,4242);expect(takeSchedulerHandoffV1(file,60_000,5000),"older than the bound").toEqual([]);expect(existsSync(file)).toBe(false);
 writeFileSync(file,"{not json");expect(takeSchedulerHandoffV1(file,0,5000)).toEqual([]);
});

test("a requester that asks the successor for a name it does not know yet is held until the final table is taken, then attaches to the restored operation",async()=>{
 const first=scheduler(),second=scheduler(),rows=vectors.rows.filter(item=>item.stage!=="COMPLETED").map(row),name=`operations/${rows[0]!.id}`,abort=new AbortController();
 try{
  expect(second.wait(name,abort.signal)).toBeUndefined();
  const table=Promise.withResolvers<void>();second.expectHandoff(table.promise);
  expect(second.handoffPending()).toBeDefined();
  expect(second.restore(rows)).toBe(2);table.resolve();await Bun.sleep(5);
  expect(second.handoffPending(),"the wait ends with the table").toBeUndefined();
  expect(second.wait(name,abort.signal)).toBeDefined();expect(second.wait(`operations/${rows[1]!.id}`,abort.signal)).toBeDefined();
  expect(second.status().counters.restored).toBe(2);
 }finally{abort.abort();first.close();second.close();}
});
