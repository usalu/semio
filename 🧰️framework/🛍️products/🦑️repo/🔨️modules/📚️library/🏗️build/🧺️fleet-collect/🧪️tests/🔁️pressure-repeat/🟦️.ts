/** 🔁️ Contract: a self-started collection that found less than a step is not repeated until something relevant changed, also across restarts of the role, and a really short volume is never suppressed; an independent Python reading of the rule agrees. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createFleetCollectPickupV1,createFleetCollectWorkerStateV1,relieveFleetCollectPressureV1,FLEET_COLLECT_POLICY_V1,fleetCollectPressureVerdictV1,type FleetCollectWorkerPortsV1} from "../../🟦️.ts";
import {fleetCollectPressureFileV1} from "../../🔌️real/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const GiB=1024**3,START=1797964450000;

test("every verdict equals the fixture and the Python reading",()=>{
 const expected=fixture.verdicts.map(row=>row.verdict),now=START;
 expect<string[]>(fixture.verdicts.map(row=>fleetCollectPressureVerdictV1(row.volume,row.last===null?undefined:{version:1,atMs:now-row.last.ageMilliseconds,freeBytes:row.last.freeBytes,floorBytes:row.last.floorBytes,...row.last.freeBytesAfter===undefined?{}:{freeBytesAfter:row.last.freeBytesAfter}},now))).toEqual(expected);
 const run=spawnSync(requirePinnedTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({verdicts:fixture.verdicts,rules:FLEET_COLLECT_POLICY_V1.pressure}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(expected);
});

test("the observed day replayed through the pickup: restarts do not repeat a collection that found nothing",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"fpr-"));roots.push(directory);
 const file=join(directory,"state","pressure.json"),files=new Map<string,string>(),collected:string[]=[];
 let now=START,free=0,left=0,current="";
 const ports:FleetCollectWorkerPortsV1={
  origin:"worker",now:()=>now,busy:()=>null,report:()=>undefined,
  io:{origins:()=>[],files:origin=>[...files.keys()].filter(key=>key.startsWith(origin+"/")).map(key=>key.slice(origin.length+1)),read:(origin,name)=>files.get(origin+"/"+name),present:(origin,name)=>files.has(origin+"/"+name),write:(origin,name,text)=>{files.set(origin+"/"+name,text);},remove:(origin,name)=>{files.delete(origin+"/"+name);}},
  signing:{sign:()=>({origin:"worker",signature:"signed"}),verify:async()=>true},
  collectors:{"cache-images":async()=>{collected.push(current);const gained=Math.max(0,left-free);free=left;return{bytes:gained};}},
  pressure:()=>({freeBytes:free,floorBytes:fixture.replay.floorGiB*GiB,stepBytes:fixture.replay.stepGiB*GiB}),
 };
 const start=()=>createFleetCollectPickupV1({...ports,pressureRecord:fleetCollectPressureFileV1(file)});
 let pickup=start();
 for(const tick of fixture.replay.ticks){
  if(tick.restartBefore)pickup=start();
  now=START+tick.minute*60000;free=Math.floor(tick.freeGiB*GiB);left=Math.floor(tick.leftGiB*GiB);current=tick.at;
  await pickup.tick();
 }
 expect(collected).toEqual(fixture.replay.ticks.filter(tick=>tick.runs).map(tick=>tick.at));
});

test("a store that refuses the request is tried once per cooldown, not on every tick",async()=>{
 let now=START,writes=0;
 const state=createFleetCollectWorkerStateV1(),ports={origin:"worker",now:()=>now,busy:()=>null,report:()=>undefined,signing:{sign:()=>({origin:"worker",signature:"signed"}),verify:async()=>true},io:{origins:()=>[],files:()=>[],read:()=>undefined,present:()=>false,write:()=>{writes++;throw new Error("the shared fleet store has not been probed yet");},remove:()=>undefined},collectors:{},pressure:()=>({freeBytes:37*GiB,floorBytes:41*GiB,stepBytes:GiB})} as unknown as FleetCollectWorkerPortsV1;
 for(const minute of [0,1,2,19,21]){now=START+minute*60000;await relieveFleetCollectPressureV1(ports,state).catch(()=>0);}
 expect(writes).toBe(2);
});

test("a torn or foreign record reads as none",()=>{
 const directory=mkdtempSync(join(tmpdir(),"fpr-"));roots.push(directory);
 const file=join(directory,"pressure.json"),record=fleetCollectPressureFileV1(file);
 expect(record.read()).toBeUndefined();
 writeFileSync(file,"{\"version\":");expect(record.read()).toBeUndefined();
 writeFileSync(file,"{\"version\":2}");expect(record.read()).toBeUndefined();
 record.write({version:1,atMs:1,freeBytes:2,floorBytes:3,freeBytesAfter:4});expect(record.read()).toEqual({version:1,atMs:1,freeBytes:2,floorBytes:3,freeBytesAfter:4});
});
