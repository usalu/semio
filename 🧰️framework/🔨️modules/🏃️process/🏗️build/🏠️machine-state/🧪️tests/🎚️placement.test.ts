import {describe,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {MACHINE_STATE_PROTOCOL_V1,machineStateLibraryDirectoryV1,machineStatePlacementV1,machineStateResolveV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/placement.json" with {type:"json"};

const slash=(path:string)=>path.replaceAll("\\","/");

/** 🎚️ The selectable placement of the machine state: the vectors are language-agnostic data whose hashes were computed by Python's hashlib, the Rust twin reads the same file. */
describe("machine state placement",()=>{
 test("the selection is the environment value, else the policy value, else auto",()=>{
  for(const row of fixture.selection)expect([row,machineStatePlacementV1(row.environment===null?{}:{SEMIO_CACHE_PLACEMENT:row.environment},row.policy??undefined)] as unknown).toEqual([row,row.expected]);
 });
 test("the library directory is below the cache home of the platform and equals the independent hash",()=>{
  for(const row of fixture.library)expect([row.platform,slash(machineStateLibraryDirectoryV1(fixture.root,row.platform,row.home,row.environment)).replace(/^[A-Za-z]:/u,"")]).toEqual([row.platform,row.expected]);
 });
 test("library places a protected and a provisioned checkout alike, checkout never moves, both declare nothing twice",async()=>{
  const home=mkdtempSync(join(tmpdir(),"placement-")),root=join(home,"Documents","semio");
  try{
   const library:Record<string,string|undefined>={SEMIO_CACHE_PLACEMENT:"library"};
   const chosen=await machineStateResolveV1(root,{environment:library,platform:"linux",home});
   expect(chosen.directory).toBe(machineStateLibraryDirectoryV1(root,"linux",home,library));
   expect(library[MACHINE_STATE_PROTOCOL_V1.environment]).toBe(chosen.directory);
   const stay:Record<string,string|undefined>={SEMIO_CACHE_PLACEMENT:"checkout"};
   expect((await machineStateResolveV1(root,{environment:stay,platform:"darwin",home})).directory).toBeUndefined();
   expect(stay[MACHINE_STATE_PROTOCOL_V1.environment]).toBeUndefined();
   const policy:Record<string,string|undefined>={};
   expect((await machineStateResolveV1(root,{environment:policy,platform:"darwin",home,placement:"library"})).directory).toBe(machineStateLibraryDirectoryV1(root,"darwin",home,policy));
   const auto:Record<string,string|undefined>={};
   expect((await machineStateResolveV1(root,{environment:auto,platform:"linux",home})).directory).toBeUndefined();
   const declared:Record<string,string|undefined>={[MACHINE_STATE_PROTOCOL_V1.environment]:"/machines/one",SEMIO_CACHE_PLACEMENT:"library"};
   expect((await machineStateResolveV1(root,{environment:declared,platform:"linux",home})).directory).toBe("/machines/one");
  }finally{rmSync(home,{recursive:true,force:true});}
 });
});
