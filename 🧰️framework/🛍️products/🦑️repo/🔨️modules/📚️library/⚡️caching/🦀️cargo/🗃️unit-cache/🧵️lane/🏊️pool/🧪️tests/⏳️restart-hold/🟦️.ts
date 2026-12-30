/** ⏳️ Contract: a pass that the host killed a unit of restarts in the lane it was compiling in. The lane keeps the Cargo fingerprints, the incremental state and the identity stamps of every unit the pass finished, so it is held for a bounded time after the kill: neither the pool's trim nor the collector's idle age or lane share removes it, no other crate set takes its place as the least recently used lane, and the restart takes it again as its warm lane; the restart's entry clears the hold. The rule is written twice, in production and in an independent Python oracle over one corpus.
 * @see ../../🟦️.ts */
import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync,realpathSync}from"node:fs";
import{createHash}from"node:crypto";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{tmpdir}from"node:os";
import{join,resolve}from"node:path";
import{fileURLToPath}from"node:url";
import{requireTestToolV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../🔏️key/🟦️.ts";
import{extendGuardedLaneRestartHoldV1,holdLaneOfBuildDirectoryV1,holdLaneV1,lanePathsV1,laneRestartHeldV1,laneRetainedV1,listLanesV1,readLaneV1,recordLaneSizeV1,removeLaneV1}from"../../../🟦️.ts";
import{acquirePooledLaneV1,boundedPoolV1,planPoolAcquireV1,planPoolTrimV1,poolBoundsV1,readPoolV1,reapOrphanLanesV1,type PoolLaneV1}from"../../🟦️.ts";
import{planGcV1}from"../../../../🧹️gc/🟦️.ts";
import*as lanes from"../../../🟦️.ts";
import{reclaimIdleLaneImageCommitmentV1,reclaimIdleLaneImagesForHostFreeV1,retireClampedLaneImagesV1,type LaneImagePortsV1}from"../../🧩️image/🟦️.ts";
import{pruneLaneUnitsV1}from"../../../../🧹️gc/🪦️lane-units/🟦️.ts";
import{appendNativeImageShardEventV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import corpus from"./🔣️.json";
import guard from"./guard.json";
import guardSchema from"./guard.schema.json";

const base=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());mkdirSync(base,{recursive:true});
const scratch=()=>mkdtempSync(join(base,"lh-")),lanesOf=(rows:readonly Record<string,unknown>[]):PoolLaneV1[]=>rows.map(row=>({retained:row.held===true,...row}) as PoolLaneV1);

test("guarded restart extension only admits the exact idle held lane",async()=>{
 expect(new Ajv({strict:false}).validate(guardSchema,guard)).toBe(true);using db=new Database(":memory:");
 for(const row of guard){
  const root=scratch(),source=join(root,"source"),owner={session:"session",agent:"agent"};mkdirSync(source);const canonical=realpathSync(source),origin=createHash("sha256").update(canonical).digest("hex"),now=Date.now();
  try{
   const lane=await acquirePooledLaneV1(root,{crates:["hub"],workspace:root,origin,owner,quotaBytes:Number.MAX_SAFE_INTEGER}),id=lane.paths.id;
   writeFileSync(join(lane.paths.build,"semio-snapshot-root.json"),JSON.stringify({version:1,root:canonical}));
   expect(holdLaneV1(root,id,now)).toBe(true);if(row.change!=="claim")lane.release();
   const before=readLaneV1(root,id)!,builds=readFileSync(lane.paths.builds,"utf8"),expected={workspace:before.workspace!,crateKey:before.crateKey!,origin,session:owner.session,agent:owner.agent,snapshotRoot:canonical,holdUntilMs:before.holdUntilMs!};
   if(["workspace","crateKey","origin","session","agent"].includes(row.change))expected[row.change as "workspace"]+="-other";
   if(row.change==="source")expected.snapshotRoot=root;
   if(row.change==="deadline")expected.holdUntilMs++;
   const result=extendGuardedLaneRestartHoldV1(root,id,expected,row.change==="expired"?before.holdUntilMs!:now+1);
   expect(result!==undefined,row.change).toBe(row.allowed);expect(row.allowed).toBe(Boolean(db.query("select ?1 = 'none'").values(row.change)[0]![0]));
   expect(readLaneV1(root,id)?.holdUntilMs).toBe(row.allowed?now+1+UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds:before.holdUntilMs);
   expect(readFileSync(lane.paths.builds,"utf8")).toBe(builds);
   if(row.change==="claim")lane.release();
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("the corpus policy is the authored policy",()=>{
 expect(corpus.policy).toEqual({productPrefix:UNIT_CACHE_POLICY_V1.pool.product.prefix,retainMilliseconds:UNIT_CACHE_POLICY_V1.pool.product.retainMilliseconds,restartHoldMilliseconds:UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds});
 expect(UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds).toBeGreaterThan(0);
 expect(UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds).toBeLessThan(UNIT_CACHE_POLICY_V1.gc.laneIdleMilliseconds);
});

test("the production rules and the Python oracle reach the verdict of every corpus case",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const verdicts=JSON.parse(run.stdout);
 for(const[index,row]of corpus.retained.entries()){expect(laneRetainedV1(row.id,row.lastUsedMs,row.nowMs,(row as {holdUntilMs?:number}).holdUntilMs),row.id+" production").toBe(row.expect);expect(verdicts.retained[index],row.id+" oracle").toBe(row.expect);}
 for(const[index,row]of corpus.trim.entries()){expect(planPoolTrimV1(boundedPoolV1(lanesOf(row.lanes)),row.bounds),row.id+" production").toEqual(row.expect);expect(verdicts.trim[index],row.id+" oracle").toEqual(row.expect);}
 for(const[index,{expect:expected,...row}]of corpus.collection.entries()){expect(planGcV1(row)).toEqual(expected);expect(verdicts.collection[index]).toEqual(expected);}
 for(const[index,row]of corpus.acquire.entries()){expect<unknown>(planPoolAcquireV1(lanesOf(row.lanes),row.request,row.bounds),row.id+" production").toEqual(row.expect);expect(verdicts.acquire[index],row.id+" oracle").toEqual(row.expect);}
});

test("a restart takes the lane of the killed pass again although another crate set arrived while it waited, and a lane without a hold is lost to that crate set",async()=>{
 const root=scratch(),bounds=poolBoundsV1(50);
 try{
  const lose=async(held:boolean)=>{
   const first=await acquirePooledLaneV1(root,{crates:[held?"hub-held":"hub-bare"],quotaBytes:bounds.quotaBytes});const id=first.paths.id;first.release();
   recordLaneSizeV1(root,id,1000,0,Date.now());if(held)holdLaneV1(root,id,Date.now());
   const peer=await acquirePooledLaneV1(root,{crates:["peer-"+(held?"held":"bare")],quotaBytes:bounds.quotaBytes});peer.release();
   const restart=await acquirePooledLaneV1(root,{crates:[held?"hub-held":"hub-bare"],quotaBytes:bounds.quotaBytes});restart.release();
   return{id,peer:peer.paths.id,restart:restart.paths.id,choice:restart.choice};
  };
  const bare=await lose(false),held=await lose(true);
  expect(bare.peer).toBe(bare.id);expect(bare.choice).not.toBe("warm");
  expect(held.restart).toBe(held.id);expect(held.choice).toBe("warm");expect(held.peer).not.toBe(held.id);
  expect(readLaneV1(root,held.id)?.holdUntilMs).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a hold marks the lane held for the pool until it expires or the lane is entered",async()=>{
 const root=scratch();
 try{
  const first=await acquirePooledLaneV1(root,{crates:["hub"],quotaBytes:Number.MAX_SAFE_INTEGER}),id=first.paths.id;first.release();
  const now=Date.now();holdLaneV1(root,id,now);
  expect(readPoolV1(root,now).find(lane=>lane.id===id)).toMatchObject({held:true,retained:true});
  expect(readPoolV1(root,now+UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds).find(lane=>lane.id===id)).toMatchObject({held:false,retained:false});
  const again=await acquirePooledLaneV1(root,{crates:["hub"],quotaBytes:Number.MAX_SAFE_INTEGER});again.release();
  expect(again.paths.id).toBe(id);expect(readPoolV1(root,Date.now()).find(lane=>lane.id===id)).toMatchObject({held:false});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the collector sees a held lane as retained, and only the build directory of a pooled lane can be held by the driver",async()=>{
 const root=scratch();
 try{
  const first=await acquirePooledLaneV1(root,{crates:["hub"],quotaBytes:Number.MAX_SAFE_INTEGER});first.release();
  const now=Date.now();
  expect(listLanesV1(root,now).find(lane=>lane.id===first.paths.id)?.retained).toBe(false);
  expect(holdLaneOfBuildDirectoryV1(root,join(root,"x"),now)).toBe(false);
  expect(holdLaneOfBuildDirectoryV1(root,first.paths.target,now)).toBe(false);
  expect(holdLaneOfBuildDirectoryV1(root,first.paths.build,now)).toBe(true);
  expect(listLanesV1(root,now).find(lane=>lane.id===first.paths.id)?.retained).toBe(true);
  expect(listLanesV1(root,now+UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds).find(lane=>lane.id===first.paths.id)?.retained).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("every restart of a failed pass holds its lane: the unit kill, the concurrent edit of the failed pass and the concurrent edit of a stage, so a restart that waits for admission finds the warm lane again",()=>{
 const text=readFileSync(join(import.meta.dir,"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts"),"utf8");
 for(const guarded of["if (failureEdit) { if (options.environment.SEMIO_UNIT_CACHE_ROOT) holdLaneOfBuildDirectoryV1(","if (failureEdit) { holdLaneForRestart(); throw failureEdit; }","if (stageEdit) { holdLaneForRestart(); throw stageEdit; }","    holdLaneForRestart();\n    throw new UnitKilledErrorV1("])expect(text,guarded).toContain(guarded);
 expect(text).not.toContain("  if (failureEdit) throw failureEdit;\n");
 expect(text).not.toContain("  if (stageEdit) throw stageEdit;\n");
});

test("a collector plan cannot remove a lane held after it was measured",async()=>{
 const root=scratch();
 try{
  const lane=await acquirePooledLaneV1(root,{crates:["hub"],quotaBytes:Number.MAX_SAFE_INTEGER});
  const {id,build}=lane.paths,incremental=join(build,"prototype","incremental"),now=Date.now();mkdirSync(incremental,{recursive:true});
  expect(holdLaneV1(root,id,now)).toBe(true);
  lane.release();
  expect(readLaneV1(root,id)?.holdUntilMs).toBe(now+UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds);
  expect(holdLaneV1(root,id,now)).toBe(true);
  expect(removeLaneV1(root,id,"incremental",now)).toBe(false);
  expect(removeLaneV1(root,id,"lane",now)).toBe(false);
  expect(existsSync(incremental)).toBe(true);
  const expired=now+UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds,originalNow=Date.now;
  expect(removeLaneV1(root,id,"lane",expired)).toBe(false);
  try{Date.now=()=>expired;expect(removeLaneV1(root,id,"lane",expired)).toBe(true);}finally{Date.now=originalNow;}
 }finally{rmSync(root,{recursive:true,force:true});}
});

const permissions=process.platform!=="win32"&&process.getuid?.()!==0,hold=UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds;
const idle={census:()=>({cwd:false,open:false})};
const written=(root:string,id:string,text:string,agedMs:number)=>{const paths=lanePathsV1(root,id);mkdirSync(paths.base,{recursive:true});writeFileSync(paths.metadata,text);const at=new Date(Date.now()-agedMs);utimesSync(paths.metadata,at,at);return paths;};

test("a record that is there and cannot be read as the lane's record holds the lane for a bounded time, a missing one holds nothing",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const verdicts=JSON.parse(run.stdout).records;
 for(const[index,row]of corpus.records.entries()){
  expect(verdicts[index],row.id+" oracle").toBe(row.expect);
  if((row.file==="unreadable"||row.file==="sealed")&&!permissions)continue;
  const root=scratch(),id="p000001",paths=lanePathsV1(root,id);
  try{
   if(row.file==="notdir"){mkdirSync(join(paths.base,".."),{recursive:true});writeFileSync(paths.base,"");expect(laneRestartHeldV1(root,id,Date.now()),row.id).toBe(row.expect);continue;}
   mkdirSync(paths.base,{recursive:true});
   if(row.file!=="missing")written(root,id,row.file==="record"?JSON.stringify({version:1,id,createdMs:1,..."holdDeltaMs"in row?{holdUntilMs:Date.now()+row.holdDeltaMs!}:{}}):row.text??"{}",row.agedMs??0);
   if(row.file==="unreadable")chmodSync(paths.metadata,0);
   if(row.file==="sealed")chmodSync(paths.base,0);
   const after=row.checkAfterMs??0;
   expect(laneRestartHeldV1(root,id,Date.now()+after),row.id).toBe(row.expect);
   if(after===0)expect(removeLaneV1(root,id,"lane",Date.now(),undefined,idle),row.id+" collection").toBe(!row.expect);
  }finally{if(row.file==="sealed"&&existsSync(paths.base))chmodSync(paths.base,0o700);rmSync(root,{recursive:true,force:true});}
 }
});

test("modification and change time of an unreadable record bound its hold, also after the clock was set back",()=>{
 for(const row of corpus.times)expect(row.nowMs<lanes.unreadableLaneHoldUntilMsV1(row,row.nowMs),row.id).toBe(row.expect);
});

test("an unreadable record is told once, in both languages, with the lane, the file and the end of the hold",()=>{
 const root=scratch(),lines:string[]=[];
 try{
  const paths=written(root,"p000001","{",1000),now=Date.now(),write=(line:string)=>{lines.push(line);};
  const until=lanes.laneHoldUntilMsV1(root,"p000001",now,write)!;lanes.laneHoldUntilMsV1(root,"p000001",now,write);
  expect(lines).toHaveLength(1);
  for(const part of["p000001",paths.metadata,new Date(until).toISOString(),"counts as held for a restart","für einen Neustart gehalten"])expect(lines[0]).toContain(part);
  expect(lines[0]).not.toContain("{lane}");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("pool, collector, orphan reaper and unit pruning leave a lane with a torn record alone until the hold time has passed",async()=>{
 const root=scratch();
 try{
  const paths=written(root,"p000001","{",1000),lane=()=>readPoolV1(root,Date.now())[0];
  expect(lane()).toMatchObject({held:true,retained:true});
  expect(listLanesV1(root,Date.now())[0]).toMatchObject({held:true,retained:true});
  expect(reapOrphanLanesV1(root,Date.now(),undefined,0).removed).toEqual([]);
  expect((await pruneLaneUnitsV1(root,"p000001",{volume:()=>({capacityBytes:100,usedBytes:0})})).kind).toBe("held");
  expect(existsSync(paths.base)).toBe(true);
  written(root,"p000001","{",hold+1000);
  expect(lane()).toMatchObject({held:false,retained:false});
  expect(removeLaneV1(root,"p000001","lane",Date.now(),undefined,idle)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("every image reclaim counts a lane with a torn record as retained",async()=>{
 const GiB=1073741824;
 const images=(tornGiB:number)=>{
  const base=scratch(),directory=join(base,"r"),root=join(directory,"m","u"),retired:string[]=[];
  mkdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});
  written(root,"ptorn01","{",60000);written(root,"pplain1",JSON.stringify({version:1,id:"pplain1",createdMs:1,usedMs:Date.now()}),0);
  for(const[id,size]of[["ptorn01",tornGiB],["pplain1",64]]as const)appendNativeImageShardEventV1(directory,{type:"born",id,key:id,root:0,path:"u/l/"+id,capacityBytes:size*GiB,atMs:1});
  const ports:LaneImagePortsV1={directory,rule:{enabled:true,headroomPercent:100,volumeBytes:400e9,roots:[{prefix:"u/l",pattern:"^[a-z0-9]{1,12}$",needBytes:2*GiB}]},platform:"darwin",hostFreeBytes:()=>100*GiB,now:Date.now,lock:async body=>body(),lifecycle:{async create(){},async attach(){},async detach(){},async resize(){},async retire(layout){retired.push(layout.id);}}};
  return{base,root,ports,retired};
 };
 const commitment=images(64),hostFree=images(128),clamped=images(64);
 try{
  await reclaimIdleLaneImageCommitmentV1(commitment.root,{...commitment.ports,hostCommitment:()=>({committedBytes:commitment.retired.length===0?100*GiB:0,ceilingBytes:100*GiB})},Date.now());
  expect(commitment.retired,"commitment").toEqual(["pplain1"]);
  await reclaimIdleLaneImagesForHostFreeV1(hostFree.root,{...hostFree.ports,hostFreeBytes:()=>hostFree.retired.length===0?0:1e15},Date.now(),1);
  expect(hostFree.retired,"host free").toEqual(["pplain1"]);
  await retireClampedLaneImagesV1(clamped.root,{...clamped.ports,measure:()=>({usedBytes:GiB,hostFreeBytes:100*GiB})},Date.now(),{exists:()=>false,entries:()=>[],mounted:()=>true,available:()=>GiB/2});
  expect(clamped.retired,"clamped").toEqual(["pplain1"]);
 }finally{for(const world of[commitment,hostFree,clamped])rmSync(world.base,{recursive:true,force:true});}
});
