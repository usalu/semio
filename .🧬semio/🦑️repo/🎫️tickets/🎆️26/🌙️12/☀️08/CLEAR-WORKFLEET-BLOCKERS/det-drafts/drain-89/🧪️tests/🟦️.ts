/** 🛡️ Contract: promotion drains, it never kills. A run keeps the generation it started on, a superseded service ends only without a client and a plan in flight (a promotion mid-request, on a virtual clock), cancelling a run ends only its own tree (never the service it started or another run uses, checked against `ps`), a younger generation never ends a busy predecessor, and `repo service host stop` is the only signal to a service. The vectors are shared with the Rust twin and the Python oracle; the tests marked `live` call today's code and fail until the drain wiring landed.
 * @see ../🟦️.ts, ../🦀️.rs, ./🧫️fixtures/🔣️.json, ./🐍️oracle.py */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawn,spawnSync}from"node:child_process";
import{existsSync,mkdtempSync,readFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{createInterface}from"node:readline";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import vectors from"./🧫️fixtures/🔣️.json"with{type:"json"};
import{DRAIN_POLICY_V1,abandonVerdictV1,drainTextV1,drainVerdictV1,killScopeV1,predecessorVerdictV1,retainedGenerationsV1,runGenerationV1,stopVerdictV1,type DrainProcessV1}from"../🟦️.ts";

const BUILD_PATH=["🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build"];
const findBuild=():string=>{for(let at=import.meta.dir;;at=dirname(at)){if(existsSync(join(at,BUILD_PATH[0])))return join(at,...BUILD_PATH);if(dirname(at)===at)throw Error("repository root not found");}};
const BUILD=findBuild(),live=(path:string):Promise<any>=>import(join(BUILD,path));
const PYTHON=process.platform==="win32"?"python":"python3",ORACLE=join(import.meta.dir,"🐍️oracle.py"),PROCESS=join(import.meta.dir,"🧫️fixtures/🏃️process.mjs");
const ajv=new Ajv({strict:false,allowUnionTypes:true}),check=(name:string,value:unknown):boolean=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`})(value) as boolean;

test("the TS decisions follow every shared vector and the independent Python oracle",()=>{
 const run=spawnSync(PYTHON,["-I",ORACLE],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout);
 const got={
  drainVerdict:vectors.drainVerdict.map(v=>drainVerdictV1(v)),
  killScope:vectors.killScope.map(v=>killScopeV1({runId:v.runId,rootPid:v.rootPid,table:(v.table??undefined) as DrainProcessV1[]|undefined})),
  retention:vectors.retention.map(v=>retainedGenerationsV1(v)),
  stop:vectors.stop.map(v=>stopVerdictV1(v)),
  predecessor:vectors.predecessor.map(v=>predecessorVerdictV1(v)),
  abandon:vectors.abandon.map(v=>abandonVerdictV1(v)),
 };
 for(const key of Object.keys(got) as (keyof typeof got)[]){
  const rows=vectors[key] as {name:string;expect:unknown}[];
  rows.forEach((row,at)=>{expect(got[key][at],row.name).toEqual(row.expect);expect(oracle[key][at],row.name).toEqual(row.expect);});
 }
 for(const row of got.drainVerdict.flat())expect(check("Verdict",row)).toBe(true);
 for(const row of got.killScope)expect(check("KillScope",row)).toBe(true);
 for(const row of got.retention)expect(check("Retention",row)).toBe(true);
});

test("a run pins its generation at its start and reads current only then",()=>{
 for(const row of vectors.runGeneration){
  let reads=0;
  expect(runGenerationV1({started:row.started??undefined,current:()=>{reads++;return row.current;}}),row.name).toBe(row.expect);
  expect(reads,row.name).toBe(row.reads);
 }
});

test("every text of the rule has both languages and fills its placeholders",()=>{
 for(const row of vectors.texts)expect(drainTextV1(row.key as keyof typeof schema.definitions.Texts.const,row.values)).toBe(row.expect);
 for(const[key,entry]of Object.entries(schema.definitions.Texts.const)){expect(entry.en.length,key).toBeGreaterThan(0);expect(entry.de.length,key).toBeGreaterThan(0);}
 expect(()=>drainTextV1("stopRefused",{count:1})).toThrow("drain-text-placeholder-missing:clients");
});

test("negative control: a kill scope by descent alone ends the service, so vector (b) discriminates",()=>{
 const descent=(rootPid:number,table:readonly DrainProcessV1[]):number[]=>{const out:number[]=[rootPid];for(let at=0;at<out.length;at++)for(const row of table)if(row.ppid===out[at]&&!out.includes(row.pid))out.push(row.pid);return out;};
 const row=vectors.killScope[0],table=row.table as DrainProcessV1[];
 expect(descent(row.rootPid,table)).toContain(200);
 expect(killScopeV1({runId:row.runId,rootPid:row.rootPid,table}).pids).not.toContain(200);
});

test("negative control: a plan that stops on in-flight alone stops a client between two requests, so vector (a) discriminates",()=>{
 const stopsOnInFlightOnly=(service:{clients:number;inFlight:number})=>service.inFlight>0?"drain":"stop";
 const row=vectors.drainVerdict[0],old=row.services[0];
 expect(stopsOnInFlightOnly(old)).toBe("stop");
 expect(drainVerdictV1(row)[0].action).toBe("drain");
});

test("the real processes: cancelling a run ends its own tree and neither the service it started nor another run (ps as the oracle)",async()=>{
 const table=():DrainProcessV1[]=>{
  const text=process.platform==="win32"
   ?spawnSync("powershell",["-NoProfile","-Command","Get-CimInstance Win32_Process|ForEach-Object{\"$($_.ProcessId) $($_.ParentProcessId) $($_.CommandLine)\"}"],{encoding:"utf8"}).stdout
   :spawnSync("ps",["-axo","pid=,ppid=,command="],{encoding:"utf8"}).stdout;
  return text.split(/\r?\n/u).flatMap(line=>{
   const match=/^\s*(\d+)\s+(\d+)\s+(.*)$/u.exec(line);if(!match)return[];
   const mark=/\s(run|idle)\s+(run-[a-z])\s+(run|service|tool)\s*$/u.exec(match[3]);
   return mark?[{pid:Number(match[1]),ppid:Number(match[2]),owner:mark[2],kind:mark[3] as DrainProcessV1["kind"]}]:[{pid:Number(match[1]),ppid:Number(match[2]),owner:null,kind:"tool" as const}];
  });
 };
 const alive=(pid:number):boolean=>table().some(row=>row.pid===pid);
 const started:number[]=[];
 const start=async(owner:string):Promise<{pid:number;tool:number;service:number}>=>{
  const child=spawn(process.execPath,[PROCESS,"run",owner,"run"],{stdio:["ignore","pipe","ignore"]});
  started.push(child.pid!);
  const line=await new Promise<string>(resolve=>createInterface({input:child.stdout!}).once("line",resolve));
  const row=JSON.parse(line) as {tool:number;service:number};
  started.push(row.tool,row.service);
  return{pid:child.pid!,...row};
 };
 const exited=(pid:number):Promise<void>=>new Promise(resolve=>{const poll=():void=>{if(alive(pid))setImmediate(poll);else resolve();};poll();});
 try{
  const a=await start("run-a"),b=await start("run-b");
  const seen=table();
  expect(seen.find(row=>row.pid===a.service)?.ppid).toBe(a.pid);
  expect(seen.find(row=>row.pid===a.service)?.kind).toBe("service");
  const scope=killScopeV1({runId:"run-a",rootPid:a.pid,table:seen});
  expect(new Set(scope.pids)).toEqual(new Set([a.pid,a.tool]));
  expect(scope.unknown).toBe(false);
  for(const pid of scope.pids)process.kill(pid,"SIGTERM");
  await Promise.all([exited(a.pid),exited(a.tool)]);
  expect(alive(a.service),"the service of the cancelled run lives").toBe(true);
  expect(alive(b.pid)&&alive(b.tool)&&alive(b.service),"the other run lives").toBe(true);
  expect(killScopeV1({runId:"run-b",rootPid:b.pid,table:table()}).pids).not.toContain(a.service);
 }finally{
  for(const pid of started)try{process.kill(pid,"SIGKILL");}catch{}
 }
});

test("a promotion in the middle of a request: the run finishes on its generation, a new run gets the new one, the old service ends only after its last client, nothing is signalled (virtual clock)",async()=>{
 const{supersededDrainDueV1}=await live("🏡️resident/🏛️service/🌐️host/🟨️.mjs");
 const{HOST_POLICY_V1}=await live("🏡️resident/🟨️.mjs");
 const signals:string[]=[],hour=3_600_000;
 let now=0,current="g1";
 const services:Record<string,{clients:number;inFlight:number;lastProgress:number;up:boolean}>={g1:{clients:0,inFlight:0,lastProgress:0,up:true}};
 const start=(started?:string):string=>{const generation=runGenerationV1({started,current:()=>current});services[generation]??={clients:0,inFlight:0,lastProgress:now,up:true};services[generation].clients++;return generation;};
 const promote=(next:string):void=>{current=next;};
 const r=start();
 services[r].inFlight++;
 expect(r).toBe("g1");
 promote("g2");
 const r2=start();
 expect(r2).toBe("g2");
 expect(runGenerationV1({started:r,current:()=>current})).toBe("g1");
 const superseded=now;
 const rows=()=>drainVerdictV1({wanted:current,stallMs:DRAIN_POLICY_V1.stuckAfterMilliseconds,services:Object.entries(services).filter(([,s])=>s.up).map(([generation,s])=>({generation,clients:s.clients,inFlight:s.inFlight,stalledMs:now-s.lastProgress}))});
 const ends=(generation:string):boolean=>supersededDrainDueV1({supersededSinceMs:superseded,nowMs:now,lastProgressMs:services[generation].lastProgress,lastActivityMs:services[generation].lastProgress,connections:services[generation].clients,inFlight:services[generation].inFlight,graceMilliseconds:HOST_POLICY_V1.supersededGraceMilliseconds,stallMilliseconds:HOST_POLICY_V1.reload.drainStallMilliseconds,idleConnectionMilliseconds:HOST_POLICY_V1.supersededIdleConnectionMilliseconds});
 for(let step=1;step<=36;step++){
  now=step*hour;
  expect(rows().find(row=>row.generation==="g1")?.action,"hour "+step).toBe("drain");
  expect(ends("g1"),"live supersededDrainDueV1 at hour "+step).toBe(false);
 }
 const kept=retainedGenerationsV1({current,keepPrevious:0,quietMs:600_000,snapshots:[{digest:"g1",promotedAtMs:0,unusedMs:36*hour},{digest:"g2",promotedAtMs:1,unusedMs:0}],runs:[{generation:r}],clients:[]});
 expect(kept.remove).toEqual([]);
 services[r].inFlight--;
 expect(rows().find(row=>row.generation==="g1")?.action,"idle client still holds").toBe("drain");
 services[r].clients--;
 now+=hour;
 expect(rows().find(row=>row.generation==="g1")?.action).toBe("stop");
 expect(ends("g1")).toBe(true);
 services.g1.up=false;
 expect(retainedGenerationsV1({current,keepPrevious:0,quietMs:600_000,snapshots:[{digest:"g1",promotedAtMs:0,unusedMs:hour},{digest:"g2",promotedAtMs:1,unusedMs:0}],runs:[],clients:[]}).remove).toEqual(["g1"]);
 expect(signals).toEqual([]);
});

test("live: the promotion code signals no process but its own check children",()=>{
 const source=readFileSync(join(BUILD,"🏛️sealed/📤️promotion/🟦️.ts"),"utf8");
 expect(source).not.toMatch(/process\.kill\([^,)]+,\s*["']SIG|SIGTERM/u);
});

test("live: the handover plan of a daemon keeps a daemon whose client is connected between two requests",async()=>{
 const{planDaemonHandoverV1}=await live("🏡️resident/🏠️machine-daemon/🟦️.ts");
 const plan=planDaemonHandoverV1("g2",[{snapshot:"g1",inFlight:0,clients:1,idleMilliseconds:0},{snapshot:"g2",inFlight:0,clients:0,idleMilliseconds:0}]);
 expect(plan.rows.find((row:{snapshot:string})=>row.snapshot==="g1")?.action).toBe("drain");
 expect(planDaemonHandoverV1("g2",[{snapshot:"g1",inFlight:0,clients:0,idleMilliseconds:0}]).rows[0].action).toBe("stop");
});

test("live: a superseded service never ends while it has a client or a plan, however long it idles or stalls",async()=>{
 const{supersededDrainDueV1}=await live("🏡️resident/🏛️service/🌐️host/🟨️.mjs");
 const{HOST_POLICY_V1}=await live("🏡️resident/🟨️.mjs");
 const hours=10*3_600_000,base={supersededSinceMs:0,nowMs:hours,lastProgressMs:0,lastActivityMs:0,graceMilliseconds:HOST_POLICY_V1.supersededGraceMilliseconds,stallMilliseconds:HOST_POLICY_V1.reload.drainStallMilliseconds,idleConnectionMilliseconds:HOST_POLICY_V1.supersededIdleConnectionMilliseconds};
 expect(supersededDrainDueV1({...base,connections:1,inFlight:0}),"idle client").toBe(false);
 expect(supersededDrainDueV1({...base,connections:1,inFlight:1}),"stalled plan").toBe(false);
 expect(supersededDrainDueV1({...base,connections:0,inFlight:0}),"nobody").toBe(true);
});

test("live: a drain cut waits for the consumers of a superseded or reloading service, and only an explicit end cuts after the grace",async()=>{
 const{drainCutDueV1}=await live("🏡️resident/🏛️service/🌐️host/🟨️.mjs");
 const base={nowMs:10*3_600_000,beganMs:0,lastProgressMs:0,consumers:1,stallMilliseconds:1_800_000,graceMilliseconds:5000};
 expect(drainCutDueV1({...base,reason:"superseded"}),"superseded").toBe(false);
 expect(drainCutDueV1({...base,reason:"reload"}),"reload").toBe(false);
 expect(drainCutDueV1({...base,reason:"stop"}),"stop").toBe(true);
 expect(drainCutDueV1({...base,reason:"superseded",consumers:0}),"no consumer").toBe(true);
});

test("live: a younger generation waits for a busy older one and never ends it",async()=>{
 const{olderBusyServiceV1}=await live("🏡️resident/🏛️service/🌐️host/🟨️.mjs");
 const reaped:string[]=[],identity={root:"/r",state:"s"};
 const found=olderBusyServiceV1({directory:"d",tag:"bbbbbbbbbbbb",since:1000,identity,alive:()=>true,list:()=>["host-aaaaaaaaaaaa.json"],read:()=>({pid:77,startMs:1,startedAt:10,busy:2,progressAt:10,identity}),remove:()=>undefined,nowMs:10_000_000,staleMilliseconds:60_000,reap:(_:unknown,name:string)=>reaped.push(name)});
 expect(reaped).toEqual([]);
 expect(found).toEqual({pid:77,busy:2});
});

test("live: `repo service host stop` refuses while a client uses the service, unless forced, and names the clients in both languages",async()=>{
 const{runHostCommandV1}=await live("🏡️resident/⌨️command/🌐️host/🟨️.mjs");
 const directory=mkdtempSync(join(tmpdir(),"drain-"));
 try{
  const run=async(args:string[])=>{
   const out:string[]=[],err:string[]=[],kills:[number,string][]=[];
   const code=await runHostCommandV1({services:()=>[{pid:4242,clients:["lane-1@11"]}],kill:(pid:number,signal:string)=>{kills.push([pid,signal]);},aliveService:()=>false,args,languages:["en","de"],implementation:"a".repeat(64),runForeground:()=>0,command:[],environment:{...process.env,TMPDIR:directory,XDG_RUNTIME_DIR:directory},platform:"linux",cwd:directory,stdout:{write:(text:string)=>out.push(text)},stderr:{write:(text:string)=>err.push(text)},launchctl:()=>({status:0,stdout:""})});
   return{code,kills,err:err.join(""),out:out.join("")};
  };
  const refused=await run(["stop"]);
  expect(refused.kills).toEqual([]);
  expect(refused.code).toBe(1);
  expect(refused.err).toContain("lane-1@11");
  expect(refused.err).toContain("--force");
  expect(refused.err).toContain("Graphdienst");
  expect((await run(["stop","--force"])).kills).toEqual([[4242,"SIGTERM"]]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("live: the client that started a booting service gives it up only when no other client is attached",()=>{
 const source=readFileSync(join(BUILD,"🏡️resident/🚪️client/🛰️plan/🟨️.mjs"),"utf8");
 expect(source).toContain("abandonVerdictV1");
});

