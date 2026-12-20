import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import {requireRemoteExecutionShapeV1} from "../../../../🟦️.ts";
import remote from "../../../../../🏃️execution/🧬️schema/🌐️remote-execution.json" with {type:"json"};
import sidecarSchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {demandYieldsV1,remoteDemandPathV1,remoteDemandYieldsV1,RELEASE_YIELD_POLICY_V1,writeRemoteDemandV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("only fresh positive demand from a living worker defers compiler-heavy refresh",()=>{
 const demand=RELEASE_YIELD_POLICY_V1.demand;
 using db=new Database(":memory:");
 const judge=db.query(`select
  exists(select 1 from json_each(?1) where value=?2)
  and ?3 and json_type(?4)='object' and (select count(*) from json_each(?4))=6
  and ?4->>'version'=1 and json_type(?4,'$.pid')='integer' and ?4->>'pid'>0
  and json_type(?4,'$.updatedMs')='integer' and (?5-(?4->>'updatedMs')) between 0 and ?6
  and json_type(?4,'$.queued')='integer' and json_type(?4,'$.pinned')='integer' and json_type(?4,'$.declined')='integer'
  and min(?4->>'queued',?4->>'pinned',?4->>'declined')>=0
  and ((?4->>'queued')+(?4->>'pinned')+(?4->>'declined'))>0 as yields`);
 for(const row of fixture.local){
  const oracle=judge.get(JSON.stringify(demand.heavyStages),row.stage,Number(row.alive),JSON.stringify(row.row),fixture.now,demand.staleMilliseconds) as {yields:number|null};
  expect(Boolean(oracle.yields),row.name).toBe(row.yield);
  expect(demandYieldsV1(row.row,row.stage,fixture.now,()=>row.alive),row.name).toBe(row.yield);
 }
});

test("demand publication keeps a good row, bounds reads and removes demand after an empty heartbeat",()=>{
 const root=mkdtempSync(join(tmpdir(),"demand-"));
 try{
  writeRemoteDemandV1(root,{queued:1,pinned:0,declined:0},fixture.now,42);
  const path=remoteDemandPathV1(root),exact=readFileSync(path,"utf8");
  expect(remoteDemandYieldsV1(root,"workspace",fixture.now,()=>true)).toBe(true);
  writeRemoteDemandV1(root,{queued:-1,pinned:0,declined:0},fixture.now,42);
  expect(readFileSync(path,"utf8")).toBe(exact);
  writeFileSync(path,exact+" ".repeat(RELEASE_YIELD_POLICY_V1.demand.maximumBytes));
  expect(remoteDemandYieldsV1(root,"workspace",fixture.now,()=>true)).toBe(false);
  writeRemoteDemandV1(root,undefined,fixture.now,42);
  expect(remoteDemandYieldsV1(root,"workspace",fixture.now,()=>true)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("worker heartbeat validates before any register, cancellation or demand callback",async()=>{
 const real=await loadProductFunctionsV1(new URL("../../../../👷️worker/🟦️.ts",import.meta.url),["acceptWorkerHeartbeatV1"],{requireRemoteExecutionShapeV1});
 const validator=new Ajv({strict:false}).compile({definitions:remote.definitions,$ref:"#/definitions/HeartbeatAnswer"});
 for(const row of fixture.heartbeat){
  const events:string[]=[],refused="refused" in row&&row.refused;
  if(row.answer!==undefined)expect(validator(row.answer),row.name).toBe(!refused);
  const accept=()=>real.acceptWorkerHeartbeatV1(row.answer,{
   register:()=>{events.push("register");},cancel:(ids:readonly string[])=>events.push("cancel:"+ids.join(",")),
   demand:(demand:{queued:number}|undefined)=>events.push("demand:"+(demand?.queued??"none")),
  });
  if(refused)expect(accept,row.name).toThrow("Closed heartbeat answer required");
  else expect(accept,row.name).not.toThrow();
  expect(events,row.name).toEqual(row.events);
 }
});

test("the scheduler transport bounds heartbeat bytes before decoding or effects",async()=>{
 const real=await loadProductFunctionsV1(new URL("../../../../👷️worker/🟦️.ts",import.meta.url),["schedulerClient"],{async withDeadline(_ms:number,signal:AbortSignal|undefined,run:(bounded:AbortSignal)=>Promise<unknown>){return run(signal??new AbortController().signal);}});
 using db=new Database(":memory:");
 const judge=db.query("select (?1 is null or ?1<=?2) and (select sum(value) from json_each(?3))<=?2 and ?4=200 as accepted");
 const body='{"version":1,"known":true,"cancel":[]}';
 for(const row of fixture.relay){
  const announced="announced" in row?row.announced:null,status="status" in row?row.status:200;
  expect(Boolean((judge.get(announced,row.limit,JSON.stringify(row.chunks),status) as {accepted:number}).accepted),row.name).toBe(row.accepted);
  let emitted=0,offset=0,cancelled=false;
  const wire=body.padEnd(row.chunks.reduce((count,n)=>count+n,0));
  const transport=async()=>new Response(new ReadableStream<Uint8Array>({
   pull(controller){if(emitted===row.chunks.length){controller.close();return;}const end=offset+row.chunks[emitted++]!;controller.enqueue(new TextEncoder().encode(wire.slice(offset,end)));offset=end;},
   cancel(){cancelled=true;},
  },{highWaterMark:0}),{status,headers:announced===null?{}:{"content-length":String(announced)}});
  const reply=real.schedulerClient("https://scheduler.invalid",undefined,transport)("POST","/v1/workers/worker/heartbeat",{},undefined,1000,row.limit);
  if(row.accepted)await expect(reply,row.name).resolves.toEqual(JSON.parse(body));
  else await expect(reply,row.name).rejects.toThrow(status===400?"Scheduler answered 400":"Scheduler heartbeat response exceeds");
  expect(emitted,row.name).toBe(row.reads);
  expect(cancelled,row.name).toBe(row.cancelled);
 }
});

test("the closed demand row fits its bounded file read and rejects malformed replacement",()=>{
 const root=mkdtempSync(join(tmpdir(),"demand-bound-"));
 try{
  const limits=sidecarSchema.definitions.DemandRow.properties,now=limits.updatedMs.maximum,pid=limits.pid.maximum;
  writeRemoteDemandV1(root,{queued:limits.queued.maximum,pinned:limits.pinned.maximum,declined:limits.declined.maximum},now,pid);
  const path=remoteDemandPathV1(root),exact=readFileSync(path,"utf8");
  expect(Buffer.byteLength(exact,"utf8")).toBeLessThanOrEqual(RELEASE_YIELD_POLICY_V1.demand.maximumBytes);
  expect(remoteDemandYieldsV1(root,"native",now,()=>true)).toBe(true);
  writeRemoteDemandV1(root,{queued:-1,pinned:0,declined:0},now,pid);
  expect(readFileSync(path,"utf8")).toBe(exact);
  expect(demandYieldsV1({...JSON.parse(exact),extra:true},"native",now,()=>true)).toBe(false);
  writeFileSync(path,exact+" ".repeat(RELEASE_YIELD_POLICY_V1.demand.maximumBytes));
  expect(remoteDemandYieldsV1(root,"native",now,()=>true)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
