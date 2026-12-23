/** 🧹️ Contract: a cache collection is reserved at what its own class holds, never at the assembly or plan size other runs learned; an independent Python reading of the same observed store agrees. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readHostCapacityPolicyV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import schema from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {withBuildCapacityV1} from "../../🟦️.ts";
import {excludedPhaseClassesV1} from "../../🎯️planned-commands/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:14000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const oracle=()=>{
 const run=spawnSync(requirePinnedTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({...fixture,rules:policy.estimates,outlierBasisPoints:schema.definitions.Protocol.const.outlierBasisPoints}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout) as {exclusions:string[][];admissions:number[]};
};

test("which learned phases count for a run equals the Python reading",()=>{
 const expected=fixture.exclusions.map(row=>row.excluded);
 expect(fixture.exclusions.map(row=>excludedPhaseClassesV1(row.operation,row.planned))).toEqual(expected);
 expect(oracle().exclusions).toEqual(expected);
});

test("the observed cache collection is admitted at what it holds, not at 4066 MB of another run's assembly",async()=>{
 const python=oracle().admissions;
 for(const [index,row] of fixture.admissions.entries()){
  const directory=mkdtempSync(join(tmpdir(),"gcm-"));roots.push(directory);
  const now=Date.now(),kept=row.classes??Object.keys(fixture.classes);
  writeFileSync(join(directory,"estimates.json"),JSON.stringify({version:1,measure:"footprint",classes:Object.fromEntries(Object.entries(fixture.classes).filter(([name])=>kept.includes(name)).map(([name,samples])=>[name,{samples:samples.map(({ageMilliseconds,...sample})=>({atMs:now-ageMilliseconds,...sample}))}]))}));
  const environment:NodeJS.ProcessEnv={SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:String(fixture.totalMegabytes),LANG:"en_US.UTF-8"},lines:string[]=[];
  let reserved=0;
  await withBuildCapacityV1(row.arguments,environment,async granted=>{reserved=granted.handle!.reservedMegabytes;},{directory,policy,sample:async()=>({host:host(),swappedOutMegabytes:0}),observe:async()=>320,write:(line:string)=>lines.push(line),exitCode:()=>0});
  expect(reserved,row.name+"\n"+lines.join("\n")).toBeLessThan(1024);
  expect(reserved,row.name).toBe(python[index]!);
  if(row.reservedMegabytes>0)expect(reserved,row.name).toBe(row.reservedMegabytes);
  expect(lines.join("\n")).not.toContain("assembly phase");
 }
});
