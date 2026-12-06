import {describe,expect,test} from "bun:test";
import {chmodSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {MACHINE_STATE_PROTECTION_V1,MACHINE_STATE_PROTOCOL_V1,machineStateDeclareV1,machineStateDefaultDirectoryV1,machineStateExecProbeV1,machineStateProbeProgramV1,machineStateProtectedV1,machineStateProvisionedV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/protection.json" with {type:"json"};

/** 🛡️ Image volumes in macOS privacy-protected folders hang every exec: the classification is language-agnostic data, the probe turns a hang into a bilingual diagnostic. */
describe("machine state protection",()=>{
 test("every fixture case is classified as authored",()=>{
  for(const row of fixture.cases)expect([row.path,machineStateProtectedV1(row.path,row.platform,fixture.home)]).toEqual([row.path,row.protected]);
 });
 test("the default directory is outside every protected folder, deterministic and short",()=>{
  const d=fixture.default,a=machineStateDefaultDirectoryV1(d.root,d.platform,fixture.home)!;
  expect(a.startsWith(d.prefix)).toBe(true);expect(a.slice(d.prefix.length)).toMatch(new RegExp("^[a-f0-9]{"+d.hashCharacters+"}$"));
  expect(machineStateProtectedV1(a,d.platform,fixture.home)).toBe(false);expect(a.length).toBeLessThanOrEqual(120);
  expect(machineStateDefaultDirectoryV1(d.root,d.platform,fixture.home)).toBe(a);
  expect(machineStateDefaultDirectoryV1(fixture.unprotectedDefault.root,fixture.unprotectedDefault.platform,fixture.home)).toBeUndefined();
 });
 test("declare fills an empty environment, never overrides a declaration",()=>{
  const d=fixture.default,environment:Record<string,string|undefined>={};
  expect(machineStateDeclareV1(d.root,environment,d.platform,fixture.home)).toBe(environment[MACHINE_STATE_PROTOCOL_V1.environment]);
  const own:Record<string,string|undefined>={[MACHINE_STATE_PROTOCOL_V1.environment]:"/machines/one"};
  expect(machineStateDeclareV1(d.root,own,d.platform,fixture.home)).toBe("/machines/one");expect(own[MACHINE_STATE_PROTOCOL_V1.environment]).toBe("/machines/one");
  const free:Record<string,string|undefined>={};expect(machineStateDeclareV1(fixture.unprotectedDefault.root,free,"darwin",fixture.home)).toBeUndefined();expect(free).toEqual({});
 });
 test("every provisioned fixture case is classified as authored",()=>{
  for(const row of fixture.provisioned){
   const root=mkdtempSync(join(tmpdir(),"provisioned-"));
   try{for(const entry of row.directories)mkdirSync(join(root,entry),{recursive:true});for(const entry of row.files)writeFileSync(join(root,entry),"");expect([row,machineStateProvisionedV1(root)]).toEqual([row,row.provisioned]);}
   finally{rmSync(root,{recursive:true,force:true});}
  }
 });
 test("a protected checkout that already holds provisioned state keeps it",()=>{
  const home=realpathSync(mkdtempSync(join(tmpdir(),"home-"))),root=join(home,"Documents","semio");
  try{
   mkdirSync(root,{recursive:true});const fresh:Record<string,string|undefined>={};
   expect(machineStateProvisionedV1(root)).toBe(false);expect(machineStateDeclareV1(root,fresh,"darwin",home)).toBe(machineStateDefaultDirectoryV1(root,"darwin",home));
   mkdirSync(join(root,...MACHINE_STATE_PROTECTION_V1.provisioned),{recursive:true});const kept:Record<string,string|undefined>={};
   expect(machineStateProvisionedV1(root)).toBe(true);expect(machineStateDeclareV1(root,kept,"darwin",home)).toBeUndefined();expect(kept).toEqual({});
  }finally{rmSync(home,{recursive:true,force:true});}
 });
 test("the probe program is the first pinned bun of the tools image",()=>{
  const state=mkdtempSync(join(tmpdir(),"probe-"));try{expect(machineStateProbeProgramV1(state)).toBeUndefined();}finally{rmSync(state,{recursive:true,force:true});}
 });
 test("a program that never exits is a bilingual hung diagnostic within the budget",async()=>{
  const started=Date.now(),never=((()=>{const child=new (require("node:events").EventEmitter)();child.kill=()=>true;return child;}) as unknown) as never,
   result=await machineStateExecProbeV1("/x/b/t/m/bun/h/bun",{milliseconds:50,spawnProgram:never,folder:"/Users/ada/Documents",state:"/s"});
  expect(result.ok).toBe(false);if(!result.ok){expect(result.reason).toBe("hung");expect(result.message).toContain("did not start within 1 s");expect(result.message).toContain("nicht gestartet");expect(result.message).toContain("/Users/ada/Documents");}
  expect(Date.now()-started).toBeLessThan(2000);
 });
 test("a program that exits zero is ok, a missing one is a failed diagnostic",async()=>{
  const directory=mkdtempSync(join(tmpdir(),"probe-"));try{
   if(process.platform!=="win32"){const good=join(directory,"good");writeFileSync(good,"#!/bin/sh\nexit 0\n");chmodSync(good,0o755);expect(await machineStateExecProbeV1(good,{milliseconds:5000})).toEqual({ok:true});}
   const missing=await machineStateExecProbeV1(join(directory,"missing"),{milliseconds:5000,language:"en"});expect(missing.ok).toBe(false);if(!missing.ok)expect(missing.reason).toBe("failed");
  }finally{rmSync(directory,{recursive:true,force:true});}
 });
});
