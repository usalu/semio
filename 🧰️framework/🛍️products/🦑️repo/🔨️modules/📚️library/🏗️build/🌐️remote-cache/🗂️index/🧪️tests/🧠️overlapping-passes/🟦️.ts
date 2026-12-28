/** 🧠️ Contract: passes that overlap never pin every id freed since the first of them. An id freed while a pass is open is given out again as soon as the passes that were open when it was freed ended, so with one pass always open the highest row id, digest id and the retained strings stay within a few rounds of churn, not within every put of the process. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {heapStats} from "bun:jsc";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {RemoteCacheIndexV1} from "../../🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️oracle","🐍️.py"),sha=(text:string)=>createHash("sha256").update(text).digest("hex");
type Scenario=Readonly<{name:string;rounds:number;perRound:number;live:number}>;
const strings=():number=>{Bun.gc(true);Bun.gc(true);return heapStats().objectTypeCounts.string??0;};

function churn(scenario:Scenario):Readonly<{index:RemoteCacheIndexV1;extent:number;digestExtent:number;parked:number;grown:number}>{
 const index=new RemoteCacheIndexV1(),live:string[]=[];let serial=0,previous=index.pause(),extent=0,digestExtent=0;
 const before=strings();
 for(let round=0;round<scenario.rounds;round++){
  const current=index.pause();
  for(let at=0;at<scenario.perRound;at++){
   const name=sha(`k${serial}`),key=`main/cas/${name.slice(0,2)}/${name}`,row=index.upsert(key,1,1);
   index.setMeta(row,{slot:sha(`s${serial}`),storedAt:1,refs:[sha(`r${serial}`)]});serial++;live.push(key);
   if(live.length>scenario.live)index.remove(live.shift()!);
  }
  index.resume(previous);previous=current;extent=index.extent;digestExtent=index.digests.extent;
 }
 index.resume(previous);
 return {index,extent,digestExtent,parked:index.parked,grown:strings()-before};
}

test("with a pass always open the rows and digests of a churning index stay within a few rounds of puts, and its keys are not kept for ever",()=>{
 for(const scenario of fixtures.scenarios){
  const run=churn(scenario),bound=scenario.live+3*scenario.perRound;
  expect(run.index.size,`${scenario.name}: live rows`).toBe(Math.min(scenario.live,scenario.rounds*scenario.perRound));
  expect(run.extent,`${scenario.name}: row ids ever used`).toBeLessThanOrEqual(bound);
  expect(run.digestExtent,`${scenario.name}: digest ids ever used`).toBeLessThanOrEqual(2*bound);
  expect(run.parked,`${scenario.name}: nothing waits once every pass ended`).toBe(0);
  expect(run.grown,`${scenario.name}: strings the churn left behind`).toBeLessThanOrEqual(12*bound);
 }
},120_000);

test.skipIf(!python)("the highest row id, digest id and the ids left parked equal what the independent Python model of the parking answers",()=>{
 const run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(fixtures)),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const model=JSON.parse(new TextDecoder().decode(run.stdout)) as {name:string;rowExtent:number;digestExtent:number;rowsParked:number;digestsParked:number}[];
 for(const [at,scenario] of fixtures.scenarios.entries()){
  const run=churn(scenario);
  expect({rowExtent:run.extent,digestExtent:run.digestExtent,rowsParked:run.parked},scenario.name).toEqual({rowExtent:model[at]!.rowExtent,digestExtent:model[at]!.digestExtent,rowsParked:model[at]!.rowsParked});
 }
},120_000);

test("a row removed while a pass is open is not reused by a key put during that pass, but is reused after the pass and every older pass ended",()=>{
 const index=new RemoteCacheIndexV1(),first=index.upsert("main/ac/00/one",1,1),older=index.pause(),removed=index.remove("main/ac/00/one"),newer=index.pause();
 expect(removed).toBe(first);expect(index.upsert("main/ac/00/two",1,1)).not.toBe(first);
 index.resume(older);expect(index.parked,"the newer pass began after the removal and cannot hold the row").toBe(0);expect(index.upsert("main/ac/00/three",1,1)).toBe(first);
 index.resume(newer);
});

test("reading unchanged sidecars again while a pass is open keeps their digest and path ids, so a full scan does not grow the tables",()=>{
 const index=new RemoteCacheIndexV1(),shared=sha("toolchain");
 const entries=Array.from({length:2_000},(_,at)=>({key:`main/ac/00/${sha(`k${at}`)}`,meta:{slot:sha(`s${at}`),storedAt:1,refs:[sha(`r${at}`),shared],declaration:{version:2 as const,kind:"rust-unit" as const,self:sha(`u${at}`),toolchain:shared,sources:[{path:`src/${at}.rs`,sha256:sha(`c${at}`)}],externs:[sha(`e${at}`)],units:[sha(`n${at}`)]}}}));
 const read=():void=>{for(const {key,meta} of entries)index.setMeta(index.upsert(key,1,1),meta);};
 read();
 const extent=index.digests.extent,count=index.digests.count,paths=index.paths.extent,pass=index.pause();
 read();read();
 expect({extent:index.digests.extent,count:index.digests.count,paths:index.paths.extent}).toEqual({extent,count,paths});
 expect(count).toBe(new Set(entries.flatMap(({meta})=>[meta.slot,...meta.refs,meta.declaration.self,meta.declaration.toolchain,...meta.declaration.sources.map(source=>source.sha256),...meta.declaration.externs,...meta.declaration.units])).size);
 expect(entries.map(({key})=>index.meta(index.row(key)))).toEqual(entries.map(({meta})=>({version:1,...meta})));
 index.resume(pass);
});
