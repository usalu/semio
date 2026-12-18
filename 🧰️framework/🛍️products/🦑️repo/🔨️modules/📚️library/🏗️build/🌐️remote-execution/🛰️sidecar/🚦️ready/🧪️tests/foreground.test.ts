import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {READY_STAGES_V1,readyAgedWaiterV1,readyForegroundDeferV1,readyDecideV1,runReadyV1,emptyReadyStateV1,createReadyPortsV1,type ReadyPortsV1} from "../🟦️.ts";
import {readProcessStartV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./foreground.json" with {type:"json"};
import stagesFixture from "./foreground-stages.json" with {type:"json"};

test("an aged managed waiter defers only a bounded background install",()=>{
 const db=new Database(":memory:");
 try{
  const query=db.query("select case when ?1 then 'adopt' when not ?2 then 'memory' when ?3 and ?4 and ?5 between 0 and 604800000 and ?6 and not ?7 and ?8>=300000 and ?9<>'lent' and not ?10 and not ?11 and not ?12 and not ?13 and not ?14 and ?15 between 0 and 299999 then 'defer' else 'run' end as value");
  for(const row of fixture){
   const now=1000000000,waiters=row.waitAge===null?[]:[{request:{priority:row.priority,quiet:row.quiet,elastic:row.elastic,install:row.install},grow:row.grow,upgrade:row.upgrade,arrivedAtMs:now-row.waitAge}];
   const waiting=readyAgedWaiterV1(waiters as unknown as Parameters<typeof readyAgedWaiterV1>[0],now,300000),foregroundBusy=readyForegroundDeferV1({installed:row.installed,marker:row.marker,readyMs:row.readyAge===null?null:now-row.readyAge,now,installStage:row.installStage,staleLauncher:row.staleLauncher,inflight:row.inflight,waiting,startedMs:now-row.deferElapsed,maximum:300000});
   const result=readyDecideV1({server:false,digest:"new",stages:[{name:"repo-mcp",digest:"new"}],done:{"repo-mcp":"old"},marker:row.marker,repo:row.installed,human:false,lease:"free",inflight:row.inflight?"repo-mcp":null,memoryOk:row.memoryOk,foregroundBusy,failure:null,now});
   const observed=result.action==="wait"&&result.code===null&&foregroundBusy?"defer":result.code==="memory-low"?"memory":row.inflight&&result.action==="run"?"adopt":result.action;
   const oracle=query.get(Number(row.inflight),Number(row.memoryOk),Number(row.installed),Number(row.marker),row.readyAge,Number(row.installStage),Number(row.staleLauncher),row.waitAge,row.priority,Number(row.quiet),Number(row.elastic),Number(row.install),Number(row.grow),Number(row.upgrade),row.deferElapsed) as {value:string};
   expect(observed,row.name).toBe(row.expected);expect(oracle.value,row.name).toBe(row.expected);
  }
 }finally{db.close();}
});

test("the actual readiness loop waits once and starts after its bounded window",async()=>{
 const abort=new AbortController();let now=1000000000,waits=0,starts=0;
 const state={...emptyReadyStateV1(),readyMs:now-100,stages:{native:{digest:"old",doneMs:1}}};
 const stages=[{name:"native",kind:"bootstrap",arguments:[],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false,backgroundInstallation:true},{name:"repo-mcp",kind:"repo",arguments:[],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false,installsBinary:true}];
 const ports={server:false,now:()=>now,jitter:0,cores:4,stages,digests:async()=>({digest:"overall",stages:[{name:"native",digest:"native"},{name:"repo-mcp",digest:"new"}]}),state:{read:()=>state,write:()=>{}},marker:{exists:()=>true,write:()=>{}},repoPresent:()=>true,generation:()=>"a".repeat(64),human:()=>false,foregroundBusy:()=>true,memory:()=>({ok:true,availableMegabytes:8192}),lease:{peek:()=>"free",acquire:()=>"own",renew:()=>{},release:()=>{}},status:{update:(value:{state?:string})=>{if(value.state==="waiting")waits++;}},sleep:async()=>{now+=150000;},say:()=>{},run:async()=>{starts++;abort.abort();return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:null,tail:[]};}};
 await runReadyV1(ports as unknown as ReadyPortsV1,abort.signal);
 expect(waits).toBeGreaterThanOrEqual(2);expect(starts).toBe(1);expect(now).toBeGreaterThanOrEqual(1000300000);
});

test("the default foreground port reads the host-capacity queue, not the readiness directory",async()=>{
 const base=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"ready-fair-")),root=join(base,"root"),capacity=join(base,"host-capacity"),readyQueue=join(root,".cache","f","ready","queue"),capacityQueue=join(capacity,"queue");
 try{
  mkdirSync(readyQueue,{recursive:true});mkdirSync(capacityQueue,{recursive:true});
  const now=Date.now(),start=readProcessStartV1(process.pid,process.platform);expect(typeof start).toBe("number");
  const row={arrivedAtMs:now-400000,pid:process.pid,startMs:start,request:{id:"fixture-queue-123",operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:3072,cpuPerJob:1}};
  const ports=await createReadyPortsV1({root,home:base,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:capacity},origin:"fixture",group:undefined,say:()=>{}});
  writeFileSync(join(capacityQueue,"live.json"),JSON.stringify(row));expect(ports.foregroundBusy?.()).toBe(true);
  rmSync(join(capacityQueue,"live.json"));writeFileSync(join(readyQueue,"decoy.json"),JSON.stringify(row));expect(ports.foregroundBusy?.()).toBe(false);
  writeFileSync(join(capacityQueue,"dead.json"),JSON.stringify({...row,pid:99999999}));writeFileSync(join(capacityQueue,"bad.json"),"{");expect(ports.foregroundBusy?.()).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("authored native background install defers without taking binary ownership",()=>{const db=new Database(":memory:");try{for(const row of stagesFixture){const stage=READY_STAGES_V1.find(stage=>stage.name===row.name);expect(stage).toBeDefined();const background=stage?.backgroundInstallation===true,binary=stage?.installsBinary===true,oracle=db.query("select (?1 or ?2) as defer").get(Number(row.background),Number(row.binary)) as {defer:number};expect(background).toBe(row.background);expect(binary).toBe(row.binary);expect(Boolean(oracle.defer)).toBe(row.defer);expect(background||binary).toBe(row.defer);}expect(READY_STAGES_V1.filter(stage=>stage.installsBinary===true).map(stage=>stage.name)).toEqual(["repo-mcp"]);}finally{db.close();}});
