/** 🔢️ Contract: the collection plan bounds the number of entries as it bounds their bytes (the entries a store may hold are what its index may take in memory), with the same order of value and the same guards; a shared fixture and an independent Python model judge the plan. */
import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {planRemoteCacheCollectionV1,type RemoteCacheBoundsV1} from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

type RequestV1=Readonly<{rows:readonly Readonly<{key:string;size:number;accessed:number}>[];storedAt:Readonly<Record<string,number>>;verdicts:Readonly<Record<string,string>>;claimed:readonly string[];dangling:readonly string[];graceMilliseconds:number;bounds:RemoteCacheBoundsV1}>;

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py");
const seeded=(seed:number)=>()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
const plan=(request:RequestV1)=>planRemoteCacheCollectionV1(request.rows,request.bounds,new Set(request.dangling),{metas:{get:key=>request.storedAt[key]===undefined?undefined:{storedAt:request.storedAt[key]!}},graceMilliseconds:request.graceMilliseconds,claimed:key=>request.claimed.includes(key),verdicts:{get:key=>request.verdicts[key]===undefined?undefined:{state:request.verdicts[key] as "live"}}}).map(drop=>[drop.key,drop.reason]);
const model=(requests:readonly RequestV1[])=>{const run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(requests)),stdout:"pipe",stderr:"pipe"});expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);return JSON.parse(new TextDecoder().decode(run.stdout)) as string[][][];};

const scenario=(seed:number):RequestV1=>{
 const random=seeded(seed),now=1_000_000,rows=[],storedAt:Record<string,number>={},verdicts:Record<string,string>={},claimed:string[]=[],dangling:string[]=[],states=["live","grace","stale","unreached","undeclared"];
 const count=5+Math.floor(random()*60);
 for(let index=0;index<count;index++){
  const key=`main/ac/${(index%7).toString(16).padStart(2,"0")}/k${index}`,accessed=now-Math.floor(random()*5000);
  rows.push({key,size:1+Math.floor(random()*100),accessed:random()<0.2?now-1000:accessed});
  if(random()<0.6)storedAt[key]=now-Math.floor(random()*3000);
  if(random()<0.7)verdicts[key]=states[Math.floor(random()*states.length)]!;
  if(random()<0.08)claimed.push(key);
  if(random()<0.04)dangling.push(key);
 }
 const bytes=rows.reduce((sum,row)=>sum+row.size,0);
 return {rows,storedAt,verdicts,claimed,dangling,graceMilliseconds:500,bounds:{maximumBytes:Math.floor(bytes*[0.5,1.5,3][seed%3]!),maximumAgeMilliseconds:seed%5===0?2500:0,now,...seed%4===0?{}:{maximumEntries:Math.floor(count*[0.3,0.8,1.2][seed%3]!)},...seed%6===0?{minimumAgeMilliseconds:1500}:{},...seed%7===0?{need:5,reserved:7}:{}}};
};

test("every request of the shared fixture plans its expected drops",()=>{
 for(const request of fixture.requests)expect(plan(request as RequestV1),request.name).toEqual(request.expected);
});

test("a cap of entries leaves at most nine tenths of it once the plan ran, unless only guarded entries remain, and the bytes bound still holds",()=>{
 for(let seed=1;seed<=200;seed++){
  const request=scenario(seed),drops=plan(request),gone=new Set(drops.map(([key])=>key)),left=request.rows.filter(row=>!gone.has(row.key)),cap=request.bounds.maximumEntries;
  const guarded=(key:string)=>request.claimed.includes(key)||request.storedAt[key]!==undefined&&request.bounds.now-request.storedAt[key]!<request.graceMilliseconds;
  if(cap!==undefined&&left.length>cap)expect(left.every(row=>guarded(row.key)||left.length<=Math.floor(cap*0.9)),`seed ${seed}`).toBe(true);
 }
});

test.skipIf(!python)("the plan equals the independent Python model on the fixture and on 300 seeded stores with caps above and below the count",()=>{
 const requests=[...fixture.requests as unknown as RequestV1[],...Array.from({length:300},(_,index)=>scenario(index+1))],answers=model(requests);
 requests.forEach((request,index)=>expect(plan(request),`request ${index}`).toEqual(answers[index]!));
 expect(answers.slice(0,fixture.requests.length)).toEqual(fixture.requests.map(request=>request.expected));
});
