/** 🧵️ Contract: a volume under its hard or critical host free-space mark is relieved by the idle, unheld lanes of the unit cache, oldest first, however recent they are and wherever their image lives; live lanes and lanes held for a restart stay. The rules are written in production and in the independent Python oracle below; the vectors of `./🔣️.json` are language-agnostic. */
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,truncateSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {NATIVE_IMAGE_RELIEF_V1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts";
import {enterLaneV1,lanePathsV1,laneIdsV1} from "../../../🧵️lane/🟦️.ts";
import {hostReliefNeedBytesV1,laneReliefOrderV1,planGcV1,type GcInputV1,type GcLaneV1} from "../../🟦️.ts";
import {collectIdleLanesV1} from "../../🧵️lanes/🟦️.ts";
import {collectRustImageV1} from "../../♻️auto-reclaim/🟦️.ts";
import {oversizeRetirementDeferralV1} from "../../../../../../🏗️build/🧹️cache-gc/🛌️idle/🟦️.ts";
import corpus from "./🔣️.json";
const noNative=async()=>({code:0,stdout:"bytes=0\n"});

const python=(program:string,input:unknown):unknown=>{const run=spawnSync(testPythonV1()??"python3",["-I","-c",program],{input:JSON.stringify(input),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};

test("the corpus marks are the authored host marks of the image relief",()=>{
 expect(corpus.policy).toEqual({hardHostFreeBytes:NATIVE_IMAGE_RELIEF_V1.hardHostFreeBytes,criticalHostFreeBytes:NATIVE_IMAGE_RELIEF_V1.criticalHostFreeBytes,floorFreeBytes:NATIVE_IMAGE_RELIEF_V1.floorFreeBytes});
});

test("the host need equals the vectors and a Python oracle",()=>{
 const oracle=python(`
import json,sys
v=json.load(sys.stdin);p=v["policy"]
print(json.dumps([p["hardHostFreeBytes"]-r["hostFreeBytes"]+p["floorFreeBytes"] if r["hostFreeBytes"]<p["hardHostFreeBytes"] else 0 for r in v["rows"]]))
`,{policy:corpus.policy,rows:corpus.hostNeed}) as number[];
 corpus.hostNeed.forEach((row,index)=>{expect(hostReliefNeedBytesV1(row.hostFreeBytes),row.name).toBe(row.expect);expect(oracle[index],row.name).toBe(row.expect);});
 expect(hostReliefNeedBytesV1(Infinity)).toBe(0);
});

test("the relief order is oldest first, the non-retained before the retained, never a live or held lane",()=>{
 for(const row of corpus.relief)expect(laneReliefOrderV1(row.lanes as GcLaneV1[],row.allowOwn).reduce<{ids:string[];sum:number}>((state,lane)=>state.sum>=row.needBytes?state:{ids:[...state.ids,lane.id],sum:state.sum+lane.bytes},{ids:[],sum:0}).ids,row.name).toEqual(row.expect);
});

test("the plan removes the idle lanes oldest first under host need and equals a Python oracle",()=>{
 const oracle=python(`
import json,sys
out=[]
for case in json.load(sys.stdin):
 i=case["input"];lanes=sorted([l for l in i["lanes"] if not l["live"] and not l.get("held")],key=lambda l:(l["lastUsedMs"],l["id"]))
 host=i.get("hostNeedBytes",0);need=max(i.get("demandBytes",0),host)
 order=[l for l in lanes if not l.get("retained")]+[l for l in lanes if l.get("retained") and (host>0 or not l.get("own"))]
 removed=[];freed=0
 for l in order:
  if freed>=need:break
  removed.append(l["id"]);freed+=l["bytes"]
 out.append(sorted(removed))
print(json.dumps(out))
`,corpus.gc) as string[][];
 corpus.gc.forEach((row,index)=>{expect(planGcV1(row.input as GcInputV1),row.name).toEqual(row.expect);expect(oracle[index],row.name).toEqual(row.expect.removeLanes);});
});

test("a collection of real idle lanes under need removes the oldest unheld ones until the need is met and keeps held and live lanes",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(base,{recursive:true});
 for(const row of corpus.disk){
  const root=mkdtempSync(join(base,"host-relief-")),now=Date.now(),hour=3600000,holders:Array<{release():void}>=[];
  try{
   for(const lane of row.lanes){
    const entered=enterLaneV1(root,lane.id,undefined,["a"],lane.kind==="recent"?"debug":undefined);
    writeFileSync(join(lanePathsV1(root,lane.id).base,"blob"),Buffer.alloc(10000));
    if(lane.kind==="live")holders.push(entered);else entered.release();
    const paths=lanePathsV1(root,lane.id),at=new Date(now-lane.ageHours*hour),record=JSON.parse(readFileSync(paths.metadata,"utf8"));
    writeFileSync(paths.metadata,JSON.stringify({...record,usedMs:at.getTime(),...lane.kind==="restart"?{holdUntilMs:now+hour}:{}}));utimesSync(paths.metadata,at,at);
   }
   const dry=await collectIdleLanesV1(root,{dryRun:true,needBytes:()=>row.needBytes,nowMs:now});
   expect(dry.removed.map(lane=>lane.id),row.name+" plan").toEqual(row.expect);expect(laneIdsV1(root).length,row.name+" dry run removes nothing").toBe(row.lanes.length);
   const real=await collectIdleLanesV1(root,{dryRun:false,needBytes:()=>row.needBytes,nowMs:now});
   expect(real.removed.map(lane=>lane.id),row.name).toEqual(row.expect);
   expect(laneIdsV1(root).sort(),row.name+" remaining").toEqual(row.lanes.map(lane=>lane.id).filter(id=>!row.expect.includes(id)).sort());
   if(row.needBytes>0)expect(real.freedBytes,row.name).toBeGreaterThanOrEqual(row.needBytes);
  }finally{for(const held of holders)held.release();rmSync(root,{recursive:true,force:true});}
 }
});

test("a lane a running compiler uses is kept even without a live marker",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),root=mkdtempSync(join(base,"host-relief-"));
 try{
  for(const id of["pa","pb"]){enterLaneV1(root,id,undefined,["a"]).release();writeFileSync(join(lanePathsV1(root,id).base,"blob"),Buffer.alloc(10000));}
  const result=await collectIdleLanesV1(root,{dryRun:false,needBytes:()=>1,compilerActive:id=>id==="pa"});
  expect(result.removed.map(row=>row.id)).toEqual(["pb"]);expect(laneIdsV1(root)).toEqual(["pa"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("only a busy, partial or held oversize image retires at a quiescent moment: a journal that does not admit retirement never does",()=>{
 for(const row of corpus.deferral)expect(oversizeRetirementDeferralV1(row.message),row.message).toBe(row.expect as "quiescent"|"never");
});

test("the image collector of `repo cache gc` and the automatic reclaim removes idle lanes oldest first while the host volume is under its relief mark, and none above it",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(base,{recursive:true});
 for(const row of corpus.image){
  const store=mkdtempSync(join(base,"host-image-")),root=join(store,"u"),now=Date.now(),hour=3600000,holders:Array<{release():void}>=[];
  try{
   for(const lane of row.lanes){
    const entered=enterLaneV1(root,lane.id,undefined,["a"]),paths=lanePathsV1(root,lane.id),blob=join(paths.base,"blob");
    writeFileSync(blob,"");truncateSync(blob,row.laneBytes);
    if(lane.kind==="live")holders.push(entered);else entered.release();
    const at=new Date(now-lane.ageHours*hour),record=JSON.parse(readFileSync(paths.metadata,"utf8"));
    writeFileSync(paths.metadata,JSON.stringify({...record,usedMs:at.getTime(),...lane.kind==="restart"?{holdUntilMs:now+hour}:{}}));utimesSync(paths.metadata,at,at);
   }
   const lines:string[]=[];
   await collectRustImageV1(store,{native:noNative,dryRun:false,language:"en",demandBytes:0,quotaBytes:0,measure:()=>({volumeBytes:10**13,freeBytes:10**13}),host:()=>row.hostFreeBytes,control:()=>({}),write:line=>lines.push(line)});
   expect(laneIdsV1(root).sort(),row.name).toEqual(row.lanes.map(lane=>lane.id).filter(id=>!row.expect.includes(id)).sort());
   expect(lines.filter(line=>line.includes("removed idle lane")).length,row.name).toBe(row.expect.length);
  }finally{for(const held of holders)held.release();rmSync(store,{recursive:true,force:true});}
 }
});
