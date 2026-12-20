import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import vectors from "./🔣️.json" with {type:"json"};
import {gcBoundNeedBytesV1,gcBoundV1,gcPressureV1,planGcV1} from "../../🟦️.ts";
import {requirePinnedTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

const GIB=1024**3;
const oracle=():{bounds:([number,number]|null)[];needs:number[];pressure:string[]}=>{
 const run=spawnSync(requirePinnedTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("../../../🧬️schema/🔣️.json",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);
};

test("the bound, its need and the pressure equal the independent Python oracle",()=>{
 const expected=oracle();
 vectors.volumes.forEach((row,index)=>{
  const bound=gcBoundV1(row.volume);
  expect(bound===undefined?null:[bound.startBytes,bound.targetBytes],row.name).toEqual(expected.bounds[index]);
  expect(gcBoundNeedBytesV1(row.volume,row.free),row.name).toBe(expected.needs[index]);
 });
 vectors.pressure.forEach((row,index)=>expect(gcPressureV1({volumeBytes:row.volume,freeBytes:row.free,emergencyBytes:row.emergency,nowMs:row.nowMs,lastLaunchMs:row.lastLaunchMs}),JSON.stringify(row)).toBe(expected.pressure[index]));
});

test("a 32 GiB image collects before the lane minimum refuses a lane and frees to 14 GiB",()=>{
 expect(gcBoundV1(32*GIB)).toEqual({startBytes:10*GIB,targetBytes:14*GIB});
 expect(gcBoundNeedBytesV1(32*GIB,7.5*GIB)).toBe(6.5*GIB);
 expect(gcPressureV1({volumeBytes:32*GIB,freeBytes:9*GIB,emergencyBytes:4*GIB,nowMs:2e9,lastLaunchMs:null})).toBe("launch");
});

test("idle lanes go oldest first until the bound is met and live lanes stay",()=>{
 const lane=(id:string,live:boolean,lastUsedMs:number)=>({id,bytes:3*GIB,incrementalBytes:0,lastUsedMs,live});
 const plan=planGcV1({capacityBytes:32*GIB,volumeBytes:32*GIB,freeBytes:7.5*GIB,nowMs:1e9,lanes:[lane("a",true,1e9-5),lane("b",false,1e9-40),lane("c",false,1e9-30),lane("d",false,1e9-20),lane("e",false,1e9-10)]});
 expect(plan.removeLanes).toEqual(["b","c","d"]);
});
