/** 🪣️ Contract: a stage overlay is collected when its writer lock is free and its agent session is gone, once quiet, oldest first, until its checkout folder is within the budget; a held lock or a living session keeps it. The decision cases are language-agnostic (`./🧫️fixtures/🔣️.json`) and a Python oracle decides them independently.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync,existsSync,utimesSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {cacheLedgerV1,planCacheCollectionV1,readCacheLedgerV1,cacheRootDirectoryV1,type CacheUnitV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import policy from "../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json" with {type:"json"};
import {preparePersistentPhysicalLockV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {cacheRunnerPortsV1,collectCacheV1} from "../../🏃️runner/🟦️.ts";
import {agentSessionReclaimV1} from "../../../🪪️agent-sessions/🟦️.ts";
import {cacheStageHolderV1,cacheStageLockHeldV1,releaseSessionStagesV1,removeStageSidecarsV1,stageBudgetBytesV1,stageFolderV1,stageLabelV1,stageLabelsOfSessionV1} from "../🟦️.ts";

const decide=async(row:typeof fixture.cases[number])=>{
 const locks=new Set(row.stages.filter(stage=>stage.lockHeld).map(stage=>"/base/"+stage.name+".lock")),owners=new Set(row.stages.filter(stage=>stage.ownerAlive).map(stage=>stage.name.split("/")[1]!).map(stageLabelV1));
 const units:CacheUnitV1[]=[];
 for(const stage of row.stages){const held=await cacheStageHolderV1("/base/"+stage.name,{stageLockHeld:lock=>locks.has(lock),stageOwners:()=>owners});units.push({name:stage.name,bytes:stage.bytes,recencyMs:fixture.nowMs-stage.ageMs,...held?{held}:{}});}
 const plan=planCacheCollectionV1([{id:"source-snapshots:stages",kind:"area",budgetBytes:stageBudgetBytesV1(row.areaBudgetBytes,row.otherBytes),unusedAgeMs:fixture.unusedAgeMs,quietMs:fixture.quietMs,units}],fixture.nowMs)[0]!;
 return {id:row.id,evicted:plan.removals.map(removal=>removal.name).sort(),kept:Object.fromEntries(plan.kept.map(unit=>[unit.name,unit.reason==="held"?"held:"+units.find(candidate=>candidate.name===unit.name)!.held!.split(":")[0]:unit.reason]))};
};

test("the shared cases decide which stages go, as the expected rows and the python oracle do",async()=>{
 const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),join(import.meta.dir,"🧫️fixtures","🔣️.json")],{encoding:"utf8"}).stdout);
 expect(oracle.length).toBe(fixture.cases.length);
 for(const[index,row]of fixture.cases.entries()){
  const got=await decide(row);
  expect([row.id,got.evicted,got.kept]).toEqual([row.id,[...row.evicted].sort(),row.kept as Record<string,string>] as never);
  expect(oracle[index]).toEqual(got);
 }
});

test("stage folders are told from their lock, manifest and set-aside files and the lane label is read back",()=>{
 for(const row of fixture.names){expect([row.entry,stageFolderV1(row.entry)]).toEqual([row.entry,row.stage]);if(row.stage)expect(stageLabelV1(row.entry)).toBe(row.label!);}
});

test("a session owns the stage labels of its id, agent and cargo lane",()=>{
 const labels=stageLabelsOfSessionV1({id:"agent-0123456789abcdef0123",agent:{id:"claude-code-9f8e7d6c",client:"claude-code",origin:"process"},resources:{cargo:{lane:"agent-0123456789abcdef0123"}}} as never);
 expect([...labels].sort()).toEqual(["agent-0123456789","claude-code-9f8e"]);
});

test("a real held writer lock is seen, a free or absent one is not",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-stage-sweep-")),lock=join(directory,"st-agent-1-abcdef.lock");
 try{
  expect(cacheStageLockHeldV1(lock)).toBe(false);
  const writer=preparePersistentPhysicalLockV1(lock);
  try{expect(writer.tryLock("exclusive")).toBe(true);expect(cacheStageLockHeldV1(lock)).toBe(true);expect(await cacheStageHolderV1(join(directory,"st-agent-1-abcdef"),{stageOwners:()=>new Set()})).toBe("stage-lock:st-agent-1-abcdef");}finally{writer.close();}
  expect(cacheStageLockHeldV1(lock)).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("closing a session releases its free stages with their files and keeps a held one",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-stage-release-")),base=join(root,"3f08"),session={id:"agent-0123456789abcdef0123",agent:{id:"agent-0123456789abcdef0123",client:"x",origin:"process"},resources:{cargo:{lane:"agent-0123456789abcdef0123"}}} as never;
 try{
  const stage=(name:string)=>{mkdirSync(join(base,name),{recursive:true});writeFileSync(join(base,name,"f"),"x");for(const suffix of [".lock",".sync.json",".real"])writeFileSync(join(base,name+suffix),"");return join(base,name);};
  const free=stage("st-agent-0123456789-aaaaaa"),busy=stage("st-agent-0123456789-bbbbbb"),other=stage("st-someone-else-cccccc");
  expect(releaseSessionStagesV1(session,{root,lockHeld:lock=>lock.startsWith(busy)})).toEqual({released:1,kept:1});
  expect([existsSync(free),existsSync(free+".lock"),existsSync(free+".sync.json"),existsSync(free+".real"),existsSync(busy),existsSync(other)]).toEqual([false,false,false,false,true,true]);
  removeStageSidecarsV1(other);expect(existsSync(other+".lock")).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the host root is the directory under ~/.l",()=>{
 const ledger=readCacheLedgerV1(policy);
 expect(cacheRootDirectoryV1("/workspace",ledger,"host",{})).toBe(join(require("node:os").homedir(),".l"));
 const area=ledger.areas.find(row=>row.id==="source-snapshots")!;
 expect([area.collect?.stages,"3f08".match(new RegExp(area.pattern!,"u"))!==null,"3f08.checkout".match(new RegExp(area.pattern!,"u"))!==null]).toEqual([true,true,true]);
});

test("the session reclaim hook releases the stages of the closed session",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-stage-hook-")),parent=mkdtempSync(join(tmpdir(),"semio-stage-hook-parent-")),stage=join(root,"3f08","st-agent-0123456789-aaaaaa");
 try{
  mkdirSync(stage,{recursive:true});writeFileSync(stage+".lock","");
  const session={id:"agent-0123456789abcdef0123",agent:{id:"agent-0123456789abcdef0123",client:"x",origin:"process"},resources:{cargo:{lane:"agent-0123456789abcdef0123"},tests:{root:"agent-0123456789"}}} as never;
  expect(agentSessionReclaimV1({parent,stages:{root,lockHeld:()=>false}})(session)).toEqual({released:1,kept:0});
  expect([existsSync(stage),existsSync(stage+".lock")]).toEqual([false,false]);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(parent,{recursive:true,force:true});}
});

test("the collector removes the free stale stages of the host root and spares the held and the living ones",async()=>{
 const home=mkdtempSync(join(tmpdir(),"semio-stage-gc-home-")),workspace=mkdtempSync(join(tmpdir(),"semio-stage-gc-ws-"));
 try{
  const base=join(home,".l","3f08"),old=new Date(Date.now()-3*86_400_000),stage=(name:string)=>{mkdirSync(join(base,name),{recursive:true});writeFileSync(join(base,name,"f"),"x".repeat(5000));for(const suffix of [".lock",".sync.json",".real"])writeFileSync(join(base,name+suffix),"");for(const path of [join(base,name,"f"),join(base,name)])utimesSync(path,old,old);return join(base,name);};
  const stale=stage("st-stale-aaaaaa"),locked=stage("st-locked-bbbbbb"),living=stage("st-living-cccccc");
  const lines:string[]=[],ports=cacheRunnerPortsV1({signal:new AbortController().signal,progress:async()=>{},exclusive:async()=>({release(){}}),hostRoot:()=>join(home,".l"),stageLockHeld:lock=>lock===locked+".lock",stageOwners:()=>new Set(["living"])});
  const report=await collectCacheV1(workspace,cacheLedgerV1(),{dryRun:false,only:new Set(["source-snapshots"])},ports,{language:"en",write:(line:string)=>lines.push(line)} as never);
  expect(report.failed).toEqual([]);
  expect([stale,locked,living].map(path=>existsSync(path))).toEqual([false,true,true]);
  expect([existsSync(stale+".lock"),existsSync(stale+".sync.json"),existsSync(stale+".real"),existsSync(locked+".lock"),existsSync(living+".sync.json")]).toEqual([false,false,false,true,true]);
  expect(report.removed.map(row=>row.target+"/"+row.name)).toEqual(["source-snapshots:stages/3f08/st-stale-aaaaaa"]);
 }finally{rmSync(home,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});}
});
