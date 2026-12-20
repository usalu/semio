/** 🧟️ Contract: a lane directory without `lane.json` that no claim or live process holds and that is older than the grace is reaped before a lane is chosen and by the collector; the lanes of one workspace are capped (`pool.maximumLanesPerWorkspace`) oldest idle first; and a host volume short of free space is relieved by evicting idle lanes least recently used first, never one a live process holds, before anything is refused. The verdicts are the language-agnostic corpus and a Python oracle.
 * @see ../../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join,resolve}from"node:path";
import{fileURLToPath}from"node:url";
import{requireTestToolV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../🔏️key/🟦️.ts";
import{enterLaneV1,lanePathsV1,readLaneV1,type LaneOwnerV1}from"../../../🟦️.ts";
import{collectIdleLanesV1}from"../../../../🧹️gc/🧵️lanes/🟦️.ts";
import{evictIdleLanesForSpaceV1,shedIdleLanesForHeadroomV1,samePoolFilesystemV1,poolWritableBytesV1,planOrphanLanesV1,planSpaceEvictionV1,planWorkspaceCapV1,poolBoundsV1,reapOrphanLanesV1,trimPoolV1,type PoolLaneV1}from"../../🟦️.ts";
import corpus from"./🔣️.json";

const base=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());mkdirSync(base,{recursive:true});
const GIB=1073741824,layout=UNIT_CACHE_POLICY_V1.layout,scratch:string[]=[],owner:LaneOwnerV1={session:"s.one",agent:"agent-one"};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const area=()=>{const path=mkdtempSync(join(base,"lr-")),root=join(path,"u");scratch.push(path);mkdirSync(join(root,layout.lanes),{recursive:true});mkdirSync(join(root,layout.locks),{recursive:true});return root;};
const stamp=(path:string,ms:number)=>utimesSync(path,new Date(ms),new Date(ms));
const orphan=(root:string,id:string,usedMs:number)=>{const{base:directory}=lanePathsV1(root,id);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"stale.bin"),"x");stamp(directory,usedMs);};
const idle=(root:string,id:string,usedMs:number,workspace?:string)=>{enterLaneV1(root,id,owner,[id],undefined,workspace).release();const paths=lanePathsV1(root,id),record=readLaneV1(root,id)!;writeFileSync(paths.metadata,JSON.stringify({...record,usedMs}));stamp(paths.metadata,0);};
const lanes=(rows:readonly Record<string,unknown>[]):PoolLaneV1[]=>rows.map(row=>({...row}) as PoolLaneV1);

test("the policy declares a positive grace and a positive lane cap per workspace",()=>{
 expect(UNIT_CACHE_POLICY_V1.pool.orphanGraceMilliseconds).toBeGreaterThan(0);
 expect(UNIT_CACHE_POLICY_V1.pool.maximumLanesPerWorkspace).toBeGreaterThan(0);
 expect(UNIT_CACHE_POLICY_V1.pool.maximumLanesPerWorkspace).toBeLessThanOrEqual(UNIT_CACHE_POLICY_V1.pool.maximumLanes);
 expect(corpus.graceMilliseconds).toBe(900000);
});

test("the production rules and the Python oracle reach the verdict of every corpus case",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const verdicts=JSON.parse(run.stdout);
 for(const[index,row]of corpus.orphans.entries()){expect(planOrphanLanesV1(row.lanes,row.nowMs,corpus.graceMilliseconds),row.id+" production").toEqual(row.expect);expect(verdicts.orphans[index],row.id+" oracle").toEqual(row.expect);}
 for(const[index,row]of corpus.cap.entries()){expect(planWorkspaceCapV1(lanes(row.lanes),row.maximum,row.requested),row.id+" production").toEqual(row.expect);expect(verdicts.cap[index],row.id+" oracle").toEqual(row.expect);}
 for(const[index,row]of corpus.spaceSamples.entries()){expect(poolWritableBytesV1(row.logical,row.physical)).toBe(row.expected);expect(verdicts.spaceSamples[index]).toBe(row.expected);}
 for(const[index,row]of corpus.filesystems.entries()){expect(samePoolFilesystemV1(row.target,row.lane)).toBe(row.expected);expect(verdicts.filesystems[index]).toBe(row.expected);}
 for(const[index,row]of corpus.space.entries()){expect(planSpaceEvictionV1(lanes(row.lanes),row.requested),row.id+" production").toEqual(row.expect);expect(verdicts.space[index],row.id+" oracle").toEqual(row.expect);}
});

test("an orphaned lane is reaped, a recorded, young, claimed or live lane never, and the second reaping removes nothing",()=>{
 const root=area(),now=Date.now(),old=now-2*corpus.graceMilliseconds,said:string[]=[];
 orphan(root,"porphan1",old);orphan(root,"pyoung01",now-1000);idle(root,"precord1",old);
 orphan(root,"plive001",old);const live=enterLaneV1(root,"plive001",owner,[]);rmSync(lanePathsV1(root,"plive001").metadata);
 const first=reapOrphanLanesV1(root,now,kind=>{said.push(kind);});
 expect(first.removed.map(row=>row.id)).toEqual(["porphan1"]);expect(first.freedBytes).toBe(1);expect(said).toContain("orphanLanesReaped");
 expect(existsSync(lanePathsV1(root,"porphan1").base)).toBe(false);
 for(const id of["pyoung01","precord1","plive001"])expect(existsSync(lanePathsV1(root,id).base),id).toBe(true);
 expect(reapOrphanLanesV1(root,now).removed).toEqual([]);
 live.release();
});

test("the collector reaps orphans in every run and reports them in a dry run without removing them",async()=>{
 const root=area(),now=Date.now(),old=now-2*corpus.graceMilliseconds,lines:string[]=[];
 orphan(root,"porphan1",old);idle(root,"precord1",old);
 const dry=await collectIdleLanesV1(root,{dryRun:true,needBytes:()=>0,nowMs:now,report:{language:"en",write:line=>lines.push(line)}});
 expect(dry.removed.map(row=>row.id)).toEqual(["porphan1"]);expect(existsSync(lanePathsV1(root,"porphan1").base)).toBe(true);
 expect(lines.some(line=>line.includes("porphan1"))).toBe(true);
 const real=await collectIdleLanesV1(root,{dryRun:false,needBytes:()=>0,nowMs:now});
 expect(real.removed.map(row=>row.id)).toEqual(["porphan1"]);expect(real.kept).toBe(1);
 expect(existsSync(lanePathsV1(root,"porphan1").base)).toBe(false);expect(existsSync(lanePathsV1(root,"precord1").base)).toBe(true);
});

test("a trim caps the lanes of one workspace oldest idle first and never a lane a live process holds",()=>{
 const root=area(),workspace=join(root,"workspace"),now=Date.now(),said:string[]=[];
 idle(root,"pa000001",now-5000,workspace);idle(root,"pa000002",now-4000,workspace);idle(root,"pa000003",now-3000,workspace);idle(root,"pa000004",now-2000,workspace);
 const held=enterLaneV1(root,"pa000005",owner,["pa000005"],undefined,workspace);
 const result=trimPoolV1(root,poolBoundsV1(Number.MAX_SAFE_INTEGER),now,(kind,parameters)=>{said.push(kind+":"+parameters.count);},{workspaceCap:3});
 expect(result.removed).toBe(2);expect(said).toEqual(["laneWorkspaceCapped:2"]);
 for(const id of["pa000001","pa000002"])expect(existsSync(lanePathsV1(root,id).base),id).toBe(false);
 for(const id of["pa000003","pa000004","pa000005"])expect(existsSync(lanePathsV1(root,id).base),id).toBe(true);
 expect(trimPoolV1(root,poolBoundsV1(Number.MAX_SAFE_INTEGER),now,undefined,{workspaceCap:3}).removed).toBe(0);
 held.release();
});

test("the declared lane cap applies to a trim without an explicit cap",()=>{
 const root=area(),workspace=join(root,"workspace"),now=Date.now(),cap=UNIT_CACHE_POLICY_V1.pool.maximumLanesPerWorkspace;
 for(let index=0;index<cap+2;index++)idle(root,"pb"+String(index).padStart(6,"0"),now-10000+index,workspace);
 expect(trimPoolV1(root,poolBoundsV1(Number.MAX_SAFE_INTEGER),now).removed).toBe(2);
});

test("a short host evicts idle lanes oldest first until the gate holds, never the lane a live process holds, and stops once it is met",async()=>{
 const root=area(),now=Date.now(),free={bytes:1*GIB},said:string[]=[];
 idle(root,"pc000001",now-4000);idle(root,"pc000002",now-3000);idle(root,"pc000003",now-2000);
 const held=enterLaneV1(root,"pc000000",owner,["pc000000"]);
 const gate={gateBytes:8*GIB,hostFreeBytes:()=>free.bytes,eligible:()=>true,retire:async()=>{free.bytes+=4*GIB;}};
 const removed=await evictIdleLanesForSpaceV1(root,gate,now,(kind)=>{said.push(kind);});
 expect(removed).toEqual(["pc000001","pc000002"]);expect(said).toContain("lanesEvictedForSpace");
 for(const id of["pc000003","pc000000"])expect(existsSync(lanePathsV1(root,id).base),id).toBe(true);
 expect(await evictIdleLanesForSpaceV1(root,gate,now)).toEqual([]);
 held.release();
});

test("a gate that no eviction can meet removes every idle lane and no held lane, and the caller still refuses",async()=>{
 const root=area(),now=Date.now();
 idle(root,"pd000001",now-2000);idle(root,"pd000002",now-1000);
 const held=enterLaneV1(root,"pd000000",owner,["pd000000"]);
 const removed=await evictIdleLanesForSpaceV1(root,{gateBytes:8*GIB,hostFreeBytes:()=>1*GIB,eligible:()=>true},now);
 expect(removed).toEqual(["pd000001","pd000002"]);expect(existsSync(lanePathsV1(root,"pd000000").base)).toBe(true);
 held.release();
});

test("space recovery skips a lane whose filesystem is unproven",async()=>{
 const root=area(),now=Date.now();
 idle(root,"pe000001",now-2000);idle(root,"pe000002",now-1000);
 const removed=await evictIdleLanesForSpaceV1(root,{gateBytes:8*GIB,hostFreeBytes:()=>1*GIB,eligible:id=>id==="pe000002"},now);
 expect(removed).toEqual(["pe000002"]);expect(existsSync(lanePathsV1(root,"pe000001").base)).toBe(true);
});

test("a compile short of headroom sheds idle lanes oldest first, each reported and measured, never a held lane, and stops once the missing bytes are free",async()=>{
 const root=area(),now=Date.now(),free={bytes:1*GIB},shed:string[]=[];
 idle(root,"pf000001",now-4000);idle(root,"pf000002",now-3000);idle(root,"pf000003",now-2000);
 const held=enterLaneV1(root,"pf000000",owner,["pf000000"]);
 const removed=await shedIdleLanesForHeadroomV1(root,{missingBytes:2*GIB,freeBytes:()=>free.bytes,onShed:id=>{shed.push(id);free.bytes+=GIB;}},now);
 expect(removed).toEqual(["pf000001","pf000002"]);expect<readonly string[]>(shed).toEqual(removed);
 expect(existsSync(lanePathsV1(root,"pf000003").base)).toBe(true);expect(existsSync(lanePathsV1(root,"pf000000").base)).toBe(true);
 held.release();
});

test("a lane whose evidence only the pool can retire is shed by the pool and a satisfied headroom sheds nothing",async()=>{
 const root=area(),now=Date.now();let bytes=1*GIB;
 idle(root,"pg000001",now-3000);idle(root,"pg000002",now-2000);
 const asked:number[]=[],removed=await shedIdleLanesForHeadroomV1(root,{missingBytes:1,freeBytes:()=>{asked.push(bytes);return bytes;},onShed:()=>{bytes+=2*GIB;}},now);
 expect(removed).toEqual(["pg000001"]);expect(existsSync(lanePathsV1(root,"pg000002").base)).toBe(true);
 expect(await shedIdleLanesForHeadroomV1(root,{missingBytes:0,freeBytes:()=>bytes},now)).toEqual([]);
 expect(existsSync(lanePathsV1(root,"pg000002").base)).toBe(true);
});

test("a cancelled shedding stops between lanes",async()=>{
 const root=area(),now=Date.now(),cancel=new AbortController();
 idle(root,"ph000001",now-3000);idle(root,"ph000002",now-2000);
 await expect(shedIdleLanesForHeadroomV1(root,{missingBytes:8*GIB,freeBytes:()=>1*GIB,onShed:()=>cancel.abort(new Error("stop")),signal:cancel.signal},now)).rejects.toThrow("stop");
 expect(existsSync(lanePathsV1(root,"ph000002").base)).toBe(true);
});
