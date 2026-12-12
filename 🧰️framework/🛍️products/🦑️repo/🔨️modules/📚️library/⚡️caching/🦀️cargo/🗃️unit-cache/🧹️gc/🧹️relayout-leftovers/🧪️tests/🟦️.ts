import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {collectRelayoutLeftoversV1,measureRelayoutLeftoversV1,planRelayoutLeftoversV1,RELAYOUT_LEFTOVERS_POLICY_V1 as policy,type RelayoutLeftoverV1} from "../🟦️.ts";
import {UNIT_CACHE_POLICY_V1 as cache} from "../../../🔏️key/🟦️.ts";
import {lanePathsV1} from "../../../🧵️lane/🟦️.ts";
import {reclaimUnitStorageV1} from "../../🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),hour=3_600_000;

test("the authored vectors give the plan from the code and from the independent Python oracle",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",join(here,"🐍️.py")],{input:JSON.stringify(fixture.cases.map(row=>({staleMilliseconds:fixture.staleMilliseconds,nowMs:fixture.nowMs,leftovers:row.leftovers}))),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const answers=JSON.parse(run.stdout);expect(policy.staleMilliseconds).toBe(fixture.staleMilliseconds);
 fixture.cases.forEach((row,index)=>{expect(planRelayoutLeftoversV1({nowMs:fixture.nowMs,leftovers:row.leftovers as RelayoutLeftoverV1[]}),row.name).toEqual(row.expected);expect(answers[index],row.name).toEqual(row.expected);});
});

const aside=(root:string,lane:string,ageMilliseconds:number,nowMs:number)=>{
 const path=join(root,"l",policy.prefix+lane);mkdirSync(join(path,"t"),{recursive:true});writeFileSync(join(path,"t","b.bin"),"x".repeat(4096));
 const at=new Date(nowMs-ageMilliseconds);for(const directory of [join(path,"t"),path])utimesSync(directory,at,at);return path;
};

test("the collector removes a stale aside directory, keeps a young one and one a live holder records itself in, and the unit-storage reclaim finds it",async()=>{
 const store=mkdtempSync(join(tmpdir(),"semio-relayout-gc-")),root=join(store,"u"),nowMs=Date.now();
 try{
  const old=aside(root,"p4fa76d",6*hour,nowMs),young=aside(root,"pdf7c0a",10*60_000,nowMs),held=aside(root,"p0000aa",6*hour,nowMs);
  mkdirSync(join(held,cache.layout.live),{recursive:true});writeFileSync(join(held,cache.layout.live,"m.json"),"not json");const keepStamp=new Date(nowMs-6*hour);utimesSync(held,keepStamp,keepStamp);
  expect(measureRelayoutLeftoversV1(root).map(row=>[row.lane,row.held])).toEqual([["p0000aa",true],["p4fa76d",false],["pdf7c0a",false]]);
  const planned=await collectRelayoutLeftoversV1(root,{dryRun:true,nowMs});
  expect(planned).toMatchObject({removed:1,leftovers:3});expect(existsSync(old)).toBe(true);expect(planned.freedBytes).toBeGreaterThan(0);
  const done=await collectRelayoutLeftoversV1(root,{dryRun:false,nowMs});
  expect(done.removed).toBe(1);expect(existsSync(old)).toBe(false);expect(existsSync(young)).toBe(true);expect(existsSync(held)).toBe(true);
  const second=aside(root,"p9999aa",6*hour,nowMs);
  await reclaimUnitStorageV1(store,1,{});
  expect(existsSync(second),"the reclaim's collector order reaches the leftover").toBe(false);expect(existsSync(young)).toBe(true);
  expect(lanePathsV1(root,"p4fa76d").base).not.toContain(policy.prefix);
 }finally{rmSync(store,{recursive:true,force:true});}
});
