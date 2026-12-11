/** 🐕️ Contract: a replica that has peers' events ahead of its cursors and applies none of them for `staleMs` writes the typed record `apply-stall.json` (the awaits that were open, the activity, the origins ahead), says so as a failure the fleet shows, and restarts; a caught-up, paused or progressing replica is never judged stalled, and an await that never returns fails with the typed step timeout.
 * @see ../🟦️.ts */
import{afterAll,expect,setDefaultTimeout,test}from"bun:test";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{type StepSchedulerV1,APPLY_STALL_POLICY_V1 as policy,ApplyStepTimeoutV1,applyStallReportableV1,applyStallStepV1,applyStallTokenV1,boundApplyStepV1,createApplyPhaseV1,createApplyStallWatchV1,isApplyStallRecordV1,readApplyStallV1,writeApplyStallV1,type ApplyStallRecordV1,type ApplyStallStateV1}from"../🟦️.ts";
import{closeReplicaV1,joinV1,openReplicaV1,publishOnceV1,runV1,seedV1,type ReplicaEventV1,type ReplicaOptionsV1}from"../../🟦️.ts";
import{localPathsV1}from"../../📇️book/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};

setDefaultTimeout(120_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`apply-stall-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const ajv=new Ajv({strict:false,allowUnionTypes:true}),validRecord=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Record"});
const until=async(condition:()=>boolean,milliseconds=30000):Promise<void>=>{const end=Date.now()+milliseconds;while(!condition()){if(Date.now()>end)throw Error("Timed out");await new Promise(done=>setTimeout(done,20));}};
const put=(root:string,path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const git={present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)};
const fast={pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,sweepMilliseconds:3_600_000,watch:false,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100,restartStableMilliseconds:100,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,viewMilliseconds:300,viewDebounceMilliseconds:50,logFiles:[] as string[]};
const options=(name:string,store:string,extra:Partial<ReplicaOptionsV1>={}):ReplicaOptionsV1=>{const code=temp(`${name}-code`);put(code,"x/🟦️.ts","export const a=1;\n");return {worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",...fast,codeRoot:code,gitState:async()=>git,gitView:async()=>null,selfCheck:async()=>({ok:true}),...extra};};

test("the fixture satisfies the closed schema",()=>{
 const check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("every sequence of the fixture is judged as declared",()=>{
 for(const sequence of fixture.sequences){
  let state:ApplyStallStateV1={token:null,sinceMs:0};
  for(const row of sequence.steps){
   const step=applyStallStepV1(state,row.now,row.token,row.behind,fixture.staleMs);
   state=step.state;
   expect(step.stalled,`${sequence.id} at ${row.now}`).toBe(row.stalled);
  }
 }
});

test("the independent Python oracle agrees with the fixture",()=>{
 const result=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(result.stdout+result.stderr).toContain("22 steps agree");
 expect(result.status).toBe(0);
});

const sample:ApplyStallRecordV1={version:1,originId:"g1-server",pid:4242,atMs:1_800_000_000_000,staleMs:1_300_000,phase:"apply:materialise",open:[{label:"apply:materialise",sinceMs:1_799_998_000_000}],activity:"follow",behind:[{origin:"g1-m15",head:{segment:7,bytes:900},cursor:{segment:6,bytes:1063367}},{origin:"g1-m16",head:{segment:1,bytes:5},cursor:null}],queued:12,action:"restart",forcedExit:true};

test("the record is closed: the declared shape passes in the library and in an independent validator, anything else is refused",()=>{
 expect(validRecord(sample),JSON.stringify(validRecord.errors)).toBe(true);
 expect(isApplyStallRecordV1(sample)).toBe(true);
 for(const broken of [{...sample,action:"killed"},{...sample,extra:1},{...sample,behind:[]},{...sample,phase:""},{...sample,version:2}]){
  expect(validRecord(broken)).toBe(false);
  expect(isApplyStallRecordV1(broken)).toBe(false);
 }
});

test("the record is written next to the other records of the origin and read back; it is reported to the fleet for six hours",async()=>{
 const store=temp("store"),worktree=temp("tree");
 await writeApplyStallV1(store,worktree,sample);
 expect(await readApplyStallV1(store,"g1-server")).toEqual(sample);
 expect(JSON.parse(readFileSync(join(worktree,".cache","f",policy.localName),"utf8"))).toEqual(sample);
 expect(existsSync(join(store,"v1","origins","g1-server",policy.recordName))).toBe(true);
 expect(await readApplyStallV1(store,"g1-m99")).toBeUndefined();
 expect(applyStallReportableV1(sample,sample.atMs+policy.reportMs-1)).toBe(true);
 expect(applyStallReportableV1(sample,sample.atMs+policy.reportMs)).toBe(false);
 expect(applyStallReportableV1(undefined,0)).toBe(false);
});

test("the token follows every cursor and the queue",()=>{
 const base={a:{segment:1,bytes:2}},moved={a:{segment:1,bytes:3}};
 expect(applyStallTokenV1(base,0)).toBe(applyStallTokenV1({a:{segment:1,bytes:2}},0));
 expect(applyStallTokenV1(base,0)).not.toBe(applyStallTokenV1(moved,0));
 expect(applyStallTokenV1(base,0)).not.toBe(applyStallTokenV1(base,1));
 expect(applyStallTokenV1(base,0,0)).not.toBe(applyStallTokenV1(base,0,1));
});

test("an await that never returns fails with the typed step timeout and leaves no open await behind; a finished one passes its value",async()=>{
 const phase=createApplyPhaseV1();
 const never=boundApplyStepV1(phase,"apply:materialise",()=>new Promise<never>(()=>{}),30);
 expect(phase.open().map(row=>row.label)).toEqual(["apply:materialise"]);
 const failure=await never.catch(error=>error as unknown);
 expect(failure).toBeInstanceOf(ApplyStepTimeoutV1);
 expect((failure as ApplyStepTimeoutV1).label).toBe("apply:materialise");
 expect((failure as Error).message).toContain("apply-step-timeout");
 expect((failure as Error).message).toContain("nicht innerhalb");
 expect(phase.open()).toEqual([]);
 expect(await boundApplyStepV1(phase,"apply:fast",async()=>7,30)).toBe(7);
 await expect(boundApplyStepV1(phase,"apply:throws",async()=>{throw Error("boom");},30)).rejects.toThrow("boom");
 expect(phase.open()).toEqual([]);
});

type Harness=Readonly<{watch:ReturnType<typeof createApplyStallWatchV1>;clock:{now:number};moving:{token:string};written:ApplyStallRecordV1[];restarts:number[];phase:ReturnType<typeof createApplyPhaseV1>}>;
function harness(previousAtMs?:number,behind:boolean=true):Harness{
 const clock={now:1_000_000},moving={token:"t0"},written:ApplyStallRecordV1[]=[],restarts:number[]=[],phase=createApplyPhaseV1(()=>clock.now);
 const watch=createApplyStallWatchV1({originId:"g1-server",pid:77,now:()=>clock.now,phase,activity:()=>"follow",queued:()=>3,previousAtMs,forcedExit:()=>true,
  observe:async()=>({token:moving.token,behind:behind?[{origin:"g1-m15",head:{segment:2,bytes:10},cursor:{segment:1,bytes:5}}]:[]}),
  write:async record=>{written.push(record);},restart:()=>{restarts.push(clock.now);}});
 return {watch,clock,moving,written,restarts,phase};
}

test("a hung apply step with heads ahead is detected after the declared time: the record names the open await, a restart is requested once, and the quiet time holds",async()=>{
 const run=harness();
 run.phase.enter("apply:materialise");
 expect(await run.watch.tick()).toBeUndefined();
 run.clock.now+=policy.staleMs-1;
 expect(await run.watch.tick()).toBeUndefined();
 expect(run.restarts).toEqual([]);
 run.clock.now+=1;
 const record=await run.watch.tick();
 expect(record).toBeDefined();
 expect(record).toMatchObject({originId:"g1-server",pid:77,phase:"apply:materialise",activity:"follow",queued:3,action:"restart",forcedExit:true,staleMs:policy.staleMs});
 expect(record!.open).toEqual([{label:"apply:materialise",sinceMs:1_000_000}]);
 expect(record!.behind).toEqual([{origin:"g1-m15",head:{segment:2,bytes:10},cursor:{segment:1,bytes:5}}]);
 expect(validRecord(record),JSON.stringify(validRecord.errors)).toBe(true);
 expect(run.written).toEqual([record!]);
 expect(run.restarts.length).toBe(1);
 run.clock.now+=policy.restartPauseMs-1;
 expect(await run.watch.tick()).toBeUndefined();
 expect(run.restarts.length).toBe(1);
 run.clock.now+=1;
 expect((await run.watch.tick())?.action).toBe("restart");
 expect(run.restarts.length).toBe(2);
});

test("a replica whose cursors move, that is caught up or that restarted for a stall a moment ago is never restarted again at once",async()=>{
 const moving=harness();
 for(let round=0;round<5;round++){moving.moving.token=`t${round}`;moving.clock.now+=policy.staleMs-1;expect(await moving.watch.tick()).toBeUndefined();}
 expect(moving.restarts).toEqual([]);
 const idle=harness(undefined,false);
 await idle.watch.tick();
 idle.clock.now+=policy.staleMs*5;
 expect(await idle.watch.tick()).toBeUndefined();
 const paused=harness(1_000_000-60_000);
 await paused.watch.tick();
 paused.clock.now+=policy.staleMs;
 expect((await paused.watch.tick())?.action).toBe("paused");
 expect(paused.written.length).toBe(1);
 expect(paused.restarts).toEqual([]);
});

test("a daemon whose turn hangs in an await while a peer publishes writes the record, says the stall in both languages and restarts itself",async()=>{
 const store=temp("store"),source=options("src",store);
 put(source.worktree,"seed.txt","seed\n");
 await seedV1(source);
 const events:ReplicaEventV1[]=[];
 let hung=false;
 const stall={...policy,staleMs:400,pollMs:50,restartPauseMs:60_000},receiver=options("dst",store,{applyStall:stall,storeGate:async()=>{if(hung)await new Promise<never>(()=>{});}}),controller=new AbortController();
 await joinV1(receiver);
 const peer=await openReplicaV1(source);
 const done=runV1(receiver,controller.signal,event=>events.push(event));
 try{
  await until(()=>events.some(event=>event.event==="started"));
  put(source.worktree,"a.txt","a\n");
  expect((await publishOnceV1(peer,undefined,["a.txt"])).published).toBe(1);
  await until(()=>existsSync(join(receiver.worktree,"a.txt")));
  hung=true;
  await new Promise(resume=>setTimeout(resume,200));
  put(source.worktree,"b.txt","b\n");
  expect((await publishOnceV1(peer,undefined,["b.txt"])).published).toBe(1);
  await until(()=>events.some(event=>event.event==="restarting"),20000);
  const record=await readApplyStallV1(store,"dst");
  expect(record).toBeDefined();
  expect(record).toMatchObject({originId:"dst",phase:"turn:gate",action:"restart"});
  expect(record!.behind.map(row=>row.origin)).toEqual(["src"]);
  expect(existsSync(join(receiver.worktree,"b.txt"))).toBe(false);
  const said=events.find(event=>event.event==="error"&&event.message?.includes("made no progress"));
  expect(said?.message).toContain("turn:gate");
  expect(said?.message).toContain("nicht voran");
 }finally{controller.abort();await Promise.race([done,new Promise(resume=>setTimeout(resume,3000))]);await closeReplicaV1(peer);}
});

test("a daemon whose loop hangs in the read of the sync switch (a wedged volume) times the await out, and the stall record names it, never an anonymous idle",async()=>{
 if(process.platform==="win32")return;
 const store=temp("store"),source=options("src",store);
 put(source.worktree,"seed.txt","seed\n");
 await seedV1(source);
 const events:ReplicaEventV1[]=[];
 const speed=50,start=Date.now(),clock=():number=>start+(Date.now()-start)*speed,scheduler:StepSchedulerV1=(fire,milliseconds)=>{const timer=setTimeout(fire,milliseconds/speed);return ()=>clearTimeout(timer);};
 const stall={...policy,staleMs:60_000,pollMs:50,restartPauseMs:6_000_000,stepMs:30_000},receiver=options("dst",store,{applyStall:stall,now:clock,stepScheduler:scheduler}),controller=new AbortController();
 await joinV1(receiver);
 const peer=await openReplicaV1(source);
 const done=runV1(receiver,controller.signal,event=>events.push(event));
 try{
  await until(()=>events.some(event=>event.event==="started"));
  put(source.worktree,"a.txt","a\n");
  expect((await publishOnceV1(peer,undefined,["a.txt"])).published).toBe(1);
  await until(()=>existsSync(join(receiver.worktree,"a.txt")));
  const sync=localPathsV1(receiver.worktree).sync;
  mkdirSync(dirname(sync),{recursive:true});
  rmSync(sync,{force:true});
  expect(Bun.spawnSync(["mkfifo",sync]).exitCode).toBe(0);
  put(source.worktree,"b.txt","b\n");
  expect((await publishOnceV1(peer,undefined,["b.txt"])).published).toBe(1);
  await until(()=>events.some(event=>event.event==="restarting"),20000);
  const record=await readApplyStallV1(store,"dst");
  expect(record?.phase).toMatch(/^loop:(switch|pause)$/);
  expect(events.some(event=>event.event==="error"&&event.message?.includes("loop:switch did not finish"))).toBe(true);
 }finally{controller.abort();await Promise.race([done,new Promise(resume=>setTimeout(resume,3000))]);await closeReplicaV1(peer);}
});
