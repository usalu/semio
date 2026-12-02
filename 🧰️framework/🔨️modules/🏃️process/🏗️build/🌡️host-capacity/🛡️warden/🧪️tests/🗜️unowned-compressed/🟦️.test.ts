import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {decideHostWardenV1,formatHostWardenHoldV1,ownedCompressedWardenV1,swapDepthHostWardenV1,HOST_WARDEN_POLICY_V1,type HostWardenHostV1,type HostWardenRowV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import sample from "./🔣️.json";

const policy=HOST_WARDEN_POLICY_V1;

/** 🗜️ Decides one tick of a row and reduces it to what the rows state. */
const run=(item:(typeof sample.cases)[number])=>{
 const decision=decideHostWardenV1(policy,item.host as HostWardenHostV1,item.subjects as HostWardenSubjectV1[],{level:"calm",calmTicks:0});
 return{level:decision.level,trigger:decision.trigger,cancel:decision.actions.some(action=>action.action==="cancel"),suspend:decision.actions.some(action=>action.action==="suspend")};
};

test("compressed memory nobody can act on never reaches danger, as the rows and the independent oracle say",()=>{
 const oracle=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("../🐍️.py",import.meta.url)),"--compressed"]);
 expect(oracle.exitCode).toBe(0);
 const expected=JSON.parse(oracle.stdout.toString()) as unknown[];
 expect(expected).toHaveLength(sample.cases.length);
 sample.cases.forEach((item,index)=>{
  expect<unknown>(run(item),item.name).toEqual(item.expect);
  expect(expected[index],item.name).toEqual(item.expect);
 });
});

test("the compressed line reads the whole size only under critical pressure, else the owned part while it grows",()=>{
 const host=(over:Partial<HostWardenHostV1>):HostWardenHostV1=>({...sample.cases[0]!.host,...over} as HostWardenHostV1);
 expect(swapDepthHostWardenV1(policy,host({compressedGrowthMegabytesPerMinute:0,compressedOwnedMegabytes:null})).compressed).toBe(0);
 expect(swapDepthHostWardenV1(policy,host({compressedGrowthMegabytesPerMinute:policy.compressedGrowthGuardMegabytesPerMinute-1,compressedOwnedMegabytes:null})).compressed).toBe(0);
 expect(swapDepthHostWardenV1(policy,host({compressedGrowthMegabytesPerMinute:policy.compressedGrowthGuardMegabytesPerMinute,compressedOwnedMegabytes:null})).compressed).toBe(2);
 expect(swapDepthHostWardenV1(policy,host({compressedGrowthMegabytesPerMinute:600,compressedOwnedMegabytes:5000})).compressed).toBe(1);
 expect(swapDepthHostWardenV1(policy,host({pressure:"critical",compressedGrowthMegabytesPerMinute:0})).compressed).toBe(2);
 expect(swapDepthHostWardenV1(policy,host({pressure:"critical",compressedOwnedMegabytes:0})).compressed).toBe(2);
});

test("the decision reason is reported in English and German",()=>{
 const state=(item:(typeof sample.cases)[number])=>{
  const decision=decideHostWardenV1(policy,item.host as HostWardenHostV1,item.subjects as HostWardenSubjectV1[],{level:"calm",calmTicks:0});
  return{level:decision.level,trigger:decision.trigger,host:item.host as HostWardenHostV1};
 };
 const hold=formatHostWardenHoldV1("en","cargo",state(sample.cases[3]!)),holdDe=formatHostWardenHoldV1("de","cargo",state(sample.cases[3]!));
 expect(hold).toContain("compressed memory is above its danger line and is growing in our own processes, or the kernel memory pressure is critical");
 expect(holdDe).toContain("der komprimierte Speicher liegt über seiner Gefahrenlinie und wächst in unseren eigenen Prozessen, oder der Speicherdruck des Kernels ist kritisch");
 expect(formatHostWardenHoldV1("en","cargo",state(sample.cases[0]!))).toContain("memory pressure is warn");
 expect(formatHostWardenHoldV1("de","cargo",state(sample.cases[0]!))).toContain("der Speicherdruck ist Warnung");
});

test("the compressed memory of our own processes is the nonresident part below the subjects, each process once",()=>{
 const row=(pid:number,parent:number,nonresidentKilobytes:number|undefined):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:2048*1024,...nonresidentKilobytes===undefined?{}:{nonresidentKilobytes},stopped:false,elapsedSeconds:60,start:String(pid),command:`worker ${pid}`});
 const rows=[row(10,1,1024*1024),row(11,10,512*1024),row(12,11,undefined),row(101,1,13000*1024)];
 const subjects=[{pid:10,scope:"tree" as const},{pid:11,scope:"tree" as const}];
 expect(ownedCompressedWardenV1(rows,subjects)).toBe(1536);
 expect(ownedCompressedWardenV1(rows,[])).toBeNull();
 expect(ownedCompressedWardenV1([row(10,1,undefined)],[{pid:10,scope:"tree"}])).toBeNull();
});
