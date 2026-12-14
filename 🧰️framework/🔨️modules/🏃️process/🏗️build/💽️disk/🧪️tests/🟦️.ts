/** 🧪️ Tests for the typed disk refusals: the authored corpus in `🔣️.json` is checked here and the byte format by the independent Python oracle. */
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{afterAll,expect,test}from"bun:test";
import corpus from"./🔣️.json"with{type:"json"};
import serial from"./📋️serial.json"with{type:"json"};
import decisionSchema from"../🧬️schema/🔣️.json"with{type:"json"};
import{reportBoundaryErrorV1}from"../../🗣️language/📣️progress/🟦️.ts";
import{renderRepoErrorV1,repoErrorExitCodeV1}from"../../🗣️language/🚨️error/🟦️.ts";
import{diskAdmissionDecisionV1,diskAdmissionNeedBytesV1,diskAdmissionShortfallBytesV1,formatDiskBytesV1,refuseDiskAdmissionV1,refuseDiskFullV1,refuseLowSpaceV1}from"../🟦️.ts";

const directories:string[]=[];
afterAll(()=>{for(const path of directories)rmSync(path,{recursive:true,force:true});});

test("bytes are written in binary units exactly as the independent Python oracle writes them",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(corpus.bytes.map(row=>row.bytes)),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const python=JSON.parse(run.stdout) as string[];
 corpus.bytes.forEach((row,index)=>{expect(formatDiskBytesV1(row.bytes)).toBe(row.text);expect(python[index]).toBe(row.text);});
});

for(const row of corpus.full)test(`full disk: ${row.name}`,()=>{
 const error=Object.assign(new Error(row.error.message),"code"in row.error?{code:row.error.code}:{},"path"in row.error?{path:row.error.path}:{});
 const refusal=refuseDiskFullV1(error,{free:()=>row.availableBytes===null?undefined:{availableBytes:row.availableBytes,totalBytes:row.totalBytes??undefined},mount:()=>row.partition,probes:["/probe"]});
 expect(refusal?.code).toBe("failed");
 expect(renderRepoErrorV1(refusal!,"en")).toBe(row.en);
 expect(renderRepoErrorV1(refusal!,"de")).toBe(row.de);
 expect(repoErrorExitCodeV1(refusal!.code)).toBe(1);
});

for(const row of corpus.low)test(`low space: ${row.name}`,()=>{
 const refusal=refuseLowSpaceV1({partition:row.partition,freeBytes:row.availableBytes,totalBytes:row.totalBytes,limitFraction:row.limitFraction});
 expect(refusal.code).toBe("refused");
 expect(renderRepoErrorV1(refusal,"en")).toBe(row.en);
 expect(renderRepoErrorV1(refusal,"de")).toBe(row.de);
});

test("the upfront admission needs and misses exactly what the independent Python oracle computes on every case",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️admission.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const python=JSON.parse(run.stdout) as number[][];
 corpus.admission.forEach((row,index)=>{
  const need=diskAdmissionNeedBytesV1(row);
  expect([need.planBytes,need.creditBytes,need.needBytes,diskAdmissionShortfallBytesV1({...row,partition:"/"})],row.name).toEqual([row.planBytes,row.creditBytes,row.needBytes,row.missingBytes]);
  expect(python[index],row.name).toEqual([row.planBytes,row.creditBytes,row.needBytes,row.missingBytes]);
 });
});

test("a build that cannot fit is refused before it starts, naming the partition and what is missing in both languages",()=>{
 const row=corpus.admission[corpus.admissionText.case]!,refusal=refuseDiskAdmissionV1({...row,partition:"/System/Volumes/Data"});
 expect(refusal.code).toBe("refused");
 expect(renderRepoErrorV1(refusal,"en")).toBe(corpus.admissionText.en);
 expect(renderRepoErrorV1(refusal,"de")).toBe(corpus.admissionText.de);
});

test("a failure that is no full disk is not turned into a disk refusal",()=>{
 expect(refuseDiskFullV1(new Error("EACCES: permission denied"))).toBeUndefined();
});

test("the CLI boundary reports a full disk as the typed refusal in both languages, never as an internal error",()=>{
 const root=mkdtempSync(join(tmpdir(),"disk-boundary-"));directories.push(root);
 for(const language of ["en","de"] as const){
  const lines:string[]=[];let status=-1;
  reportBoundaryErrorV1(Object.assign(new Error("ENOSPC: no space left on device, write"),{code:"ENOSPC",path:join(root,"missing","file")}),{environment:{SEMIO_LANGUAGE:language},osLanguages:()=>[],write:line=>lines.push(line),setExitCode:code=>{status=code;}});
  const text=lines.join("\n");
  expect(text).toContain("repo cache cas gc");expect(text).not.toMatch(/Internal error|Interner Fehler/u);
  expect(text).toContain(language==="en"?"The disk is full":"Der Datenträger ist voll");expect(status).toBe(1);
 }
});

test("a cache image that stayed full after every relief attempt is the typed refusal naming image, usable, inside and host bytes in both languages",()=>{
 const{NativeImageFullErrorV1}=require("../../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts");
 const error=new NativeImageFullErrorV1({image:"sealed",partition:"/p",capacityBytes:26*2**30,availableBytes:0,innerFreeBytes:25*2**30,hostFreeBytes:3*2**30,reclaimedBytes:2**30,attempts:3});
 const refusal=refuseDiskFullV1(error)!;
 expect(renderRepoErrorV1(refusal,"en")).toContain("25 GiB free inside");expect(renderRepoErrorV1(refusal,"de")).toContain("25 GiB innen frei");expect(renderRepoErrorV1(refusal,"en")).toContain("repo cache cas gc");
});

test("a critical host volume is the typed bilingual refusal, not an internal error",()=>{
 const{NativeImageHostCriticalErrorV1}=require("../../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts");
 const refusal=refuseDiskFullV1(new NativeImageHostCriticalErrorV1("/p",2*2**30))!;
 expect(renderRepoErrorV1(refusal,"en")).toContain("only 2 GiB free (critical below 8 GiB)");expect(renderRepoErrorV1(refusal,"de")).toContain("kritisch unter 8 GiB");
});

test("disk admission selects whole, serial, or refusal at the physical boundary",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️serial.py",import.meta.url)),fileURLToPath(new URL("./📋️serial.json",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as string[];
 serial.cases.forEach((row,index)=>{
  expect(decisionSchema.enum).toContain(row.expected);
  expect(diskAdmissionDecisionV1({...row,partition:"/"},row.allowSerial) as unknown,row.name).toBe(row.expected);
  expect(oracle[index],row.name).toBe(row.expected);
 });
});
