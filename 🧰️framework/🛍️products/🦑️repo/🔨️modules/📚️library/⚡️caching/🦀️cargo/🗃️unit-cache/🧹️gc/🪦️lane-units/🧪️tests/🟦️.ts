import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,sep} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {countedLaneBuildsV1,enterLaneV1,holdLaneV1,lanePathsV1,readLaneBuildsV1,recordLaneBuildV1} from "../../../🧵️lane/🟦️.ts";
import {LANE_UNITS_POLICY_V1 as policy,laneFillPercentV1,measureLaneUnitsV1,planLaneUnitsV1,pruneLaneUnitsV1,type LaneUnitsStateV1} from "../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),schemaPath=join(here,"..","..","..","🧬️schema","🔣️.json"),hour=3_600_000;
const oracle=(states:readonly unknown[],mode:"plan"|"counted"="plan"):unknown[]=>{const run=spawnSync("python3",["-I",join(here,"🐍️.py"),schemaPath,mode],{input:JSON.stringify(states),encoding:"utf8",maxBuffer:1<<28});if(run.status!==0)throw Error(run.stderr);return JSON.parse(run.stdout);};
const validate=(name:"LaneUnitsPrune"|"LaneBuilds")=>new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/"+name});

test("the authored vectors give the planned answer from the code and from the independent Python oracle",()=>{
 const answers=oracle(fixture.cases.map(row=>row.state as LaneUnitsStateV1));
 fixture.cases.forEach((row,index)=>{expect<unknown>(planLaneUnitsV1(row.state as LaneUnitsStateV1),row.name).toEqual(row.expected);expect<unknown>(answers[index],row.name).toEqual(row.expected);});
 expect(policy.referenceBuilds).toBe(4);expect(laneFillPercentV1(1,3)).toBe(33);expect(laneFillPercentV1(5,2)).toBe(100);
});

test("500 seeded random lanes give the same plan from the code and the Python oracle",()=>{
 let seed=20261128;const next=(limit:number)=>{seed=(seed*1103515245+12345)&0x7fffffff;return (seed>>>8)%limit;},states:LaneUnitsStateV1[]=[];
 for(let round=0;round<500;round++){
  const now=200*hour,units=Array.from({length:next(14)},(_,index)=>({path:"u"+index,crate:"c"+next(3),kind:["lib-a","test-a",""][next(3)]!,lastUsedMs:now-next(150*60)*60_000}));
  states.push({nowMs:now,capacityBytes:next(5)*50,usedBytes:next(300),builds:Array.from({length:next(8)},()=>now-next(150*60)*60_000),units});
 }
 const answers=oracle(states);let planned=0,pruned=0;
 states.forEach((state,index)=>{const plan=planLaneUnitsV1(state);planned+=plan.kind==="plan"?1:0;pruned+=plan.superseded.length;expect<unknown>(plan,String(index)).toEqual(answers[index]);});
 expect(planned).toBeGreaterThan(20);expect(pruned).toBeGreaterThan(50);
});

const lane=()=>{
 const base=mkdtempSync(join(tmpdir(),"lane-units-")),root=join(base,"m","u"),id="p123456",paths=lanePathsV1(root,id);mkdirSync(paths.base,{recursive:true});
 const unit=(crate:string,hash:string,kind:string,agoMs:number,now:number)=>{
  const path=join(paths.base,"prototype","build",crate,hash);mkdirSync(join(path,"fingerprint"),{recursive:true});mkdirSync(join(path,"out"),{recursive:true});
  writeFileSync(join(path,"fingerprint","dep-"+kind),"");writeFileSync(join(path,"out","lib.rlib"),"x".repeat(4096));writeFileSync(join(path,".lock"),"");
  const at=new Date(now-agoMs);for(const target of[join(path,"fingerprint","dep-"+kind),join(path,"fingerprint"),join(path,"out","lib.rlib"),join(path,"out"),join(path,".lock"),path])utimesSync(target,at,at);
  return path;
 };
 return {base,root,id,paths,unit};
};
const full={capacityBytes:100,usedBytes:80},free={release:()=>undefined};

test("a lane prunes only the superseded units of an idle lane above the fill threshold, each under its own lock, and answers typed",async()=>{
 const {base,root,id,paths,unit}=lane(),now=Date.now(),messages:Record<string,string|number>[]=[];
 try{
  for(const ago of[2,3,4,5])recordLaneBuildV1(root,id,now-ago*hour);
  const current=unit("serde","aaaa","lib-serde",hour,now),old=unit("serde","bbbb","lib-serde",30*hour,now),older=unit("serde","cccc","lib-serde",40*hour,now),lone=unit("anyhow","dddd","lib-anyhow",50*hour,now),other=unit("serde","eeee","build-script-build-script-build",45*hour,now),locked=unit("tokio","ffff","lib-tokio",31*hour,now),replacement=unit("tokio","gggg","lib-tokio",hour,now);
  expect(measureLaneUnitsV1(join(base,"m"),paths.base).length).toBe(7);
  const check=validate("LaneUnitsPrune"),volume=()=>full;
  const report=await pruneLaneUnitsV1(root,id,{dryRun:true,nowMs:now,volume});
  expect(report).toMatchObject({kind:"planned",fillPercent:80,units:3,kept:4});expect(report.freedBytes).toBeGreaterThan(0);expect(check(report),JSON.stringify(check.errors)).toBe(true);
  expect([old,older,locked,lone,other,current,replacement].every(existsSync)).toBe(true);
  const below=await pruneLaneUnitsV1(root,id,{nowMs:now,volume:()=>({capacityBytes:100,usedBytes:59})});expect(below.kind).toBe("below");expect(check(below)).toBe(true);
  const held:string[]=[];const result=await pruneLaneUnitsV1(root,id,{nowMs:now,volume,lock:path=>path===join(locked,".lock")?"held":(path.endsWith(sep+".lock")&&held.push(path),free),report:(kind,parameters)=>{expect(kind).toBe("laneUnitsPruned");messages.push(parameters);}});
  expect(result).toMatchObject({kind:"pruned",units:2,heldUnits:1,kept:5});expect(check(result)).toBe(true);
  expect(existsSync(old)||existsSync(older)).toBe(false);expect([current,lone,other,locked,replacement].every(existsSync)).toBe(true);
  expect(held.sort()).toEqual([join(old,".lock"),join(older,".lock")].sort());expect(messages).toEqual([expect.objectContaining({lane:id,units:2,fillPercent:80,builds:4})]);
  expect(await pruneLaneUnitsV1(root,id,{nowMs:now,volume,lock:()=>free})).toMatchObject({kind:"pruned",units:1,heldUnits:0});expect(existsSync(locked)).toBe(false);
  expect((await pruneLaneUnitsV1(root,id,{nowMs:now,volume,lock:()=>free})).kind).toBe("clean");
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("under pressure a lane near its image capacity drops everything no build uses, oldest first, until it is below the target, and reports the reclaim",async()=>{
 const {base,root,id,paths,unit}=lane(),now=Date.now(),messages:Array<[string,Record<string,string|number>]>=[];
 try{
  for(const ago of[2,3])recordLaneBuildV1(root,id,now-ago*hour);
  const current=unit("serde","aaaa","lib-serde",hour,now),lone=unit("anyhow","dddd","lib-anyhow",50*hour,now),older=unit("tokio","ffff","lib-tokio",60*hour,now),oldest=unit("syn","gggg","lib-syn",70*hour,now);
  let used=92;const volume=()=>({capacityBytes:100,usedBytes:used});
  const planned=await pruneLaneUnitsV1(root,id,{dryRun:true,nowMs:now,volume});expect(planned).toMatchObject({kind:"planned",units:3,kept:1});expect(validate("LaneUnitsPrune")(planned)).toBe(true);
  const result=await pruneLaneUnitsV1(root,id,{nowMs:now,volume,lock:()=>({release:()=>{used-=12;}}),report:(kind,parameters)=>{messages.push([kind,parameters]);}});
  expect(result).toMatchObject({kind:"pruned",units:2,kept:2});expect(existsSync(oldest)||existsSync(older)).toBe(false);expect([lone,current].every(existsSync)).toBe(true);
  expect(messages).toEqual([["laneUnitsReclaimed",expect.objectContaining({lane:id,units:2,fillPercent:92,targetPercent:68,builds:2})]]);
  expect(policy.pressureFillPercent).toBeGreaterThan(policy.fillPercent);expect(policy.pressureTargetPercent).toBeLessThan(policy.pressureFillPercent);
  expect(schema.definitions.Messages.const).toHaveProperty("laneUnitsReclaimed");expect(paths.base.length).toBeGreaterThan(0);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a unit a build touched since it was measured stays, a lane a build holds and a lane with too few recorded builds are left alone",async()=>{
 const {base,root,id,paths,unit}=lane(),now=Date.now(),volume=()=>full;
 try{
  const current=unit("serde","aaaa","lib-serde",hour,now),old=unit("serde","bbbb","lib-serde",30*hour,now);
  expect((await pruneLaneUnitsV1(root,id,{nowMs:now,volume})).kind).toBe("no-evidence");
  for(const ago of[2,3,4,5])recordLaneBuildV1(root,id,now-ago*hour);
  const touching=await pruneLaneUnitsV1(root,id,{nowMs:now,volume,lock:path=>{if(path===join(old,".lock")){const at=new Date();for(const target of[join(old,"fingerprint","dep-lib-serde"),join(old,"fingerprint")])utimesSync(target,at,at);}return free;}});
  expect(touching).toMatchObject({kind:"pruned",units:0,heldUnits:1});expect(existsSync(old)&&existsSync(current)).toBe(true);
  const entered=enterLaneV1(root,id);try{expect((await pruneLaneUnitsV1(root,id,{nowMs:Date.now(),volume,lock:()=>free})).kind).toBe("held");expect(existsSync(old)).toBe(true);}finally{entered.release();}
  expect(paths.builds.endsWith("lane.builds")).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("every entry into a lane records its start, newest first, bounded to the recorded builds, in the schema file",()=>{
 const {base,root,id,paths}=lane();
 try{
  for(let index=0;index<policy.recordedBuilds+3;index++)enterLaneV1(root,id).release();
  const builds=readLaneBuildsV1(root,id);expect(builds.length).toBe(policy.recordedBuilds);expect([...builds].sort((left,right)=>right-left)).toEqual([...builds]);
  expect(validate("LaneBuilds")(JSON.parse(readFileSync(paths.builds,"utf8")))).toBe(true);
  writeFileSync(paths.builds,"{broken");expect(readLaneBuildsV1(root,id)).toEqual([]);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("both lane acquisitions prune before a build registers in the lane, and nothing else prunes a held lane",()=>{
 const pool=readFileSync(join(here,"..","..","..","🧵️lane","🏊️pool","🟦️.ts"),"utf8"),product=readFileSync(join(here,"..","..","..","🧵️lane","🏊️pool","🎯️product","🟦️.ts"),"utf8");
 for(const source of[pool,product])expect(source.indexOf("await pruneLaneUnitsBeforeBuildV1(")).toBeGreaterThan(0);
 expect(pool.indexOf("await pruneLaneUnitsBeforeBuildV1(root,id")).toBeLessThan(pool.indexOf("entered=enter(root,id,request.owner"));
 expect(product.indexOf("await pruneLaneUnitsBeforeBuildV1(root,id")).toBeLessThan(product.indexOf("const entered=enterLaneV1(root,id,request.owner"));
});

test("the counted builds are the recorded starts without the interrupted ones, from the code and from the independent Python oracle",()=>{
 const answers=oracle(fixture.counted,"counted");
 fixture.counted.forEach((row,index)=>{expect<unknown>([...countedLaneBuildsV1(row.startedMs,row.interruptedMs)],row.name).toEqual(row.expected);expect<unknown>(answers[index],row.name).toEqual(row.expected);});
});

const sleep=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));
const worker=join(here,"📥️worker","🟦️.ts");
const killedPass=(root:string,id:string,mode:"finish"|"die",count:number)=>{const run=spawnSync(process.execPath,[worker,root,id,mode,String(count)],{encoding:"utf8"});expect(run.status===0,run.stderr).toBe(false);};
const finished=100;

test("the units a pass finished before the host killed it stay reusable when later attempts die before they compile, and an ended-build count would have pruned them",async()=>{
 const volume=()=>full;
 const scenario=async(forget:boolean)=>{
  const {base,root,id,paths,unit}=lane(),later=Date.now()+10*hour;
  try{
   for(const ago of[53,52,51,50])recordLaneBuildV1(root,id,Date.now()-ago*hour);
   killedPass(root,id,"finish",finished);await sleep(25);
   for(let attempt=0;attempt<5;attempt++){killedPass(root,id,"die",0);await sleep(25);}
   const twins=Array.from({length:finished},(_,index)=>unit("c"+index,"twin",`lib-c${index}`,60_000,later)),dead=Array.from({length:finished},(_,index)=>join(paths.base,"prototype","build","c"+index,"dead"+index));
   expect(dead.every(existsSync)).toBe(true);
   if(forget){rmSync(paths.live,{recursive:true,force:true});const row=JSON.parse(readFileSync(paths.builds,"utf8"));delete row.interruptedMs;writeFileSync(paths.builds,JSON.stringify(row));}
   const answer=await pruneLaneUnitsV1(root,id,{nowMs:later,volume,lock:()=>free});
   return {answer,survivors:dead.filter(existsSync).length,twins:twins.filter(existsSync).length,counted:readLaneBuildsV1(root,id).length};
  }finally{rmSync(base,{recursive:true,force:true});}
 };
 const kept=await scenario(false),forgotten=await scenario(true);
 expect(kept.answer).toMatchObject({kind:"clean",units:0});expect(kept.survivors).toBe(finished);expect(kept.twins).toBe(finished);expect(kept.counted).toBe(4);
 expect(forgotten.answer).toMatchObject({kind:"pruned",units:finished});expect(forgotten.survivors).toBe(0);
},60_000);

test("a pass the host killed holds its lane and is not counted, so the retry meets the units it finished, and the next entry clears the hold",async()=>{
 const {base,root,id,unit}=lane(),now=Date.now(),volume=()=>full;
 try{
  for(const ago of[6,5,4,3])recordLaneBuildV1(root,id,now-ago*hour);
  const current=unit("serde","aaaa","lib-serde",hour,now),old=unit("serde","bbbb","lib-serde",30*hour,now);
  const entered=enterLaneV1(root,id);expect(readLaneBuildsV1(root,id).length).toBe(5);
  expect(holdLaneV1(root,id,Date.now())).toBe(true);entered.release();
  expect(readLaneBuildsV1(root,id).length).toBe(4);
  expect((await pruneLaneUnitsV1(root,id,{nowMs:Date.now(),volume,lock:()=>free})).kind).toBe("held");expect(existsSync(old)&&existsSync(current)).toBe(true);
  enterLaneV1(root,id).release();
  expect((await pruneLaneUnitsV1(root,id,{nowMs:Date.now(),volume,lock:()=>free})).kind).toBe("pruned");expect(existsSync(old)).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});
