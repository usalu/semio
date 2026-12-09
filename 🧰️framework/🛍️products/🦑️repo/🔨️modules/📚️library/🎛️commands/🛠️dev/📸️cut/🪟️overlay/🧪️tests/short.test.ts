import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {tmpdir} from "node:os";
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./short.json" with {type:"json"};
import {sourceOverlayAllocationV1,sourceOverlayCloningV1,sourceOverlaySpaceAllowedV1,sourceOverlayVolumeSharedV1,waitForSourceOverlaySpaceV1,withShortLandSourceOverlayV1} from "../📏️short/🟦️.ts";
import {constants,copyFileSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {materializePlaygroundSourceOverlayV1} from "../🟦️.ts";
import {dirname,join,resolve} from "node:path";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../🏗️build/📥️caller/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createRequestedIssuedResourceControlV1,createIssuedResourceControlV1} from "@semio-tech/process/routing";
import {withOwnedPlaygroundSourceCutV1} from "../../🟦️.ts";

test("source overlay space policy agrees with independent SQLite arithmetic",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){const oracle=db.query("select ?1 >= ?2 + ?3 as allowed").get(row.free,row.bytes,row.floor) as {allowed:number};expect(sourceOverlaySpaceAllowedV1(row.free,row.bytes,row.floor)).toBe(Boolean(oracle.allowed));expect(Boolean(oracle.allowed)).toBe(row.allowed);}}finally{db.close();}
 expect(sourceOverlaySpaceAllowedV1(Infinity,1,1)).toBe(false);
 expect(sourceOverlaySpaceAllowedV1(1,-1,0)).toBe(false);
});

test("real land workspace is retained and cleaned on failure and cancellation",async()=>{
 const base=tmpdir();mkdirSync(base,{recursive:true});
 const directory=mkdtempSync(join(base,"short-")),live=join(directory,"live"),old=process.env.SEMIO_LAND_CACHE,argv=["dev","playground","sourcing","react","prototype","--source-cut"];
 process.env.SEMIO_LAND_CACHE=join(directory,"cache");
 try{
  mkdirSync(live);writeFileSync(join(live,"input"),"fixture");
  const capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:short-land",maximumElapsedMilliseconds:10000},capabilities,Date.now()),original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{
   let created="";
   const oversized=Math.floor(Number.MAX_SAFE_INTEGER/2);
   await expect(withShortLandSourceOverlayV1(live,cut.sourceRoot,{bytes:oversized,files:1},control,async()=>{throw Error("Unexpected overlay allocation");})).rejects.toThrow(new RegExp(String.raw`Insufficient source overlay volume space \(\d+ bytes available, \d+ bytes for the source, \d+ bytes reserved\)`));
   await expect(withShortLandSourceOverlayV1(live,cut.sourceRoot,{bytes:7,files:1},control,async root=>{created=dirname(root);expect(existsSync(created)).toBe(true);throw Error("fixture failure");})).rejects.toThrow("fixture failure");
   expect(existsSync(created)).toBe(false);
   const stop=new AbortController(),cancelled=createRequestedIssuedResourceControlV1(control,0,stop.signal);
   await expect(withShortLandSourceOverlayV1(live,cut.sourceRoot,{bytes:7,files:1},cancelled,async root=>{created=dirname(root);stop.abort(Error("fixture cancelled"));})).rejects.toThrow("fixture cancelled");
   expect(existsSync(created)).toBe(false);
  }));
 }finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(directory,{recursive:true,force:true});}
});


test("bounded overlay volume wait follows current telemetry and cancellation",async()=>{
 const caps=createNativeBuildCallerCapabilitiesV1(resolve("."),["dev","playground","sourcing","react","prototype","--source-cut"],"nx",{SEMIO_BUILD_MODE:"prototype"});await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:overlay-space",maximumElapsedMilliseconds:10000},caps,Date.now()),async original=>{const control=createIssuedResourceControlV1(original,"test:space",0);for(const row of fixture.waitCases){expect(new Ajv().validate(schema.definitions.SpaceWaitCase,row)).toBe(true);let now=0,index=0,sleeps=0;const ports={now:()=>now,measure:()=>({free:row.free[Math.min(index++,row.free.length-1)]!,total:row.total}),sleep:async(ms:number)=>{now+=ms;sleeps++;}},db=new Database(":memory:");try{const possible=db.query("select ?1 >= ?2 + ?3 as ok").get(row.total,row.bytes,row.floor) as {ok:number};expect(Boolean(possible.ok)).toBe(row.outcome!=="impossible");let outcome="ready";try{await waitForSourceOverlaySpaceV1(row.bytes,row.floor,control,ports,{pollMilliseconds:1,maximumMilliseconds:2});}catch(error){outcome=String(error).includes("Insufficient")?(possible.ok?"timeout":"impossible"):"other";}expect(outcome).toBe(row.outcome);expect(sleeps).toBe(row.sleeps);}finally{db.close();}}
 const stop=new AbortController(),cancelled=createRequestedIssuedResourceControlV1(control,0,stop.signal),reason=Error("space cancelled");await expect(waitForSourceOverlaySpaceV1(50,40,cancelled,{now:()=>0,measure:()=>({free:1,total:200}),sleep:async()=>{stop.abort(reason);}},{pollMilliseconds:1,maximumMilliseconds:2})).rejects.toBe(reason);
 });
});

test("overlay admission charges clone allocation and full copies with independent SQLite arithmetic",()=>{
 const db=new Database(":memory:"),ajv=new Ajv();
 try{for(const row of fixture.admissionCases){
  expect(ajv.validate(schema.definitions.AdmissionCase,row)).toBe(true);
  const policy=schema.definitions.Policy.const,oracle=db.query("select case when ?3 then ?2 * ?4 + (?1 * ?5 + 999) / 1000 else ?1 end as charge").get(row.bytes,row.files,row.cloning?1:0,policy.cloneMetadataBytesPerEntry,policy.cloneUnsharedPermille) as {charge:number};
  const actual=sourceOverlayAllocationV1(row.bytes,row.files,row.cloning);
  expect(actual.charge).toBe(oracle.charge);expect(actual.charge).toBe(row.charge);expect(actual.floor).toBe(row.floor);
 }}finally{db.close();}
 const logical=1937417089,cloned=sourceOverlayAllocationV1(logical,182830,true);
 expect(cloned.charge+cloned.floor).toBeLessThan(21856071680);
 expect(sourceOverlayAllocationV1(logical,182830,false).charge+schema.definitions.Policy.const.minimumFreeBytes).toBeGreaterThan(21856071680);
 expect(()=>sourceOverlayAllocationV1(-1,0,true)).toThrow();
});

test("overlay clone probe cleans up and agrees with a real clone attempt",()=>{
 const directory=mkdtempSync(join(tmpdir(),"clone-probe-"));
 try{
  const cloning=sourceOverlayCloningV1(directory,directory);
  writeFileSync(join(directory,"a"),"x");
  let real=true;try{copyFileSync(join(directory,"a"),join(directory,"b"),constants.COPYFILE_FICLONE_FORCE);}catch{real=false;}
  expect(cloning).toBe(real);
  expect(readdirSync(directory).filter(name=>name.startsWith(".clone-probe"))).toEqual([]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("an overlay is admitted per actual source and overlay device pair, whatever the live checkout's device is",()=>{
 const devices:Record<string,number>={"/cut":1,"/overlay":1,"/other":2};
 const shared=(source:string,overlay:string)=>sourceOverlayVolumeSharedV1(source,overlay,path=>devices[path]!);
 expect(shared("/cut","/overlay")).toBe(true);
 expect(shared("/other","/overlay")).toBe(false);
 expect(shared("/cut","/other")).toBe(false);
 if(process.platform!=="win32"){
  const directory=mkdtempSync(join(tmpdir(),"clone-pair-"));
  try{
   expect(sourceOverlayVolumeSharedV1(directory,directory)).toBe(true);
   expect(sourceOverlayVolumeSharedV1("/dev",directory)).toBe(statSync("/dev").dev===statSync(directory).dev);
   expect(sourceOverlayCloningV1("/dev",directory)).toBe(statSync("/dev").dev===statSync(directory).dev&&sourceOverlayCloningV1(directory,directory));
   expect(readdirSync(directory).filter(name=>name.startsWith(".clone-probe"))).toEqual([]);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});

test("a cut on another volume than the overlay is refused before anything is created, a cut beside the overlay is admitted",async()=>{
 if(process.platform==="win32"||statSync("/dev").dev===statSync(tmpdir()).dev)return;
 const directory=mkdtempSync(join(tmpdir(),"short-volume-")),live=join(directory,"live"),old=process.env.SEMIO_LAND_CACHE,argv=["dev","playground","sourcing","react","prototype","--source-cut"];
 process.env.SEMIO_LAND_CACHE=join(directory,"cache");
 try{
  mkdirSync(live);writeFileSync(join(live,"input"),"fixture");
  const capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:short-volume",maximumElapsedMilliseconds:10000},capabilities,Date.now()),original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{
   let entered=false;
   await expect(withShortLandSourceOverlayV1(live,"/dev",{bytes:7,files:1},control,async()=>{entered=true;})).rejects.toThrow(/must-share-the-source-volume|must share the volume of the source cut|dasselbe Volume/u);
   expect(entered).toBe(false);
   await withShortLandSourceOverlayV1(live,cut.sourceRoot,{bytes:7,files:1},control,async root=>{entered=true;expect(statSync(cut.sourceRoot).dev).toBe(statSync(dirname(root)).dev);});
   expect(entered).toBe(true);
  }));
 }finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(directory,{recursive:true,force:true});}
});

test("a recipe writes its generated output inside the overlay of a read-only cut",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"short-write-")),live=join(directory,"live"),old=process.env.SEMIO_LAND_CACHE,argv=["dev","playground","sourcing","react","prototype","--source-cut"];
 process.env.SEMIO_LAND_CACHE=join(directory,"cache");
 try{
  mkdirSync(join(live,"generated"),{recursive:true});mkdirSync(join(live,"node_modules"),{recursive:true});writeFileSync(join(live,"generated","kinds.ts"),"export const kinds=[];\n");writeFileSync(join(live,"tool.sh"),"#!/bin/sh\n",{mode:0o755});
  const capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:overlay-writable",maximumElapsedMilliseconds:20000},capabilities,Date.now()),original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{
   const generated=join(cut.sourceRoot,"generated","kinds.ts");
   expect(statSync(generated).mode&0o222).toBe(0);
   const output=join(directory,"overlay");
   await materializePlaygroundSourceOverlayV1(live,cut.sourceRoot,cut.sourceDigest,output,control);
   writeFileSync(join(output,"generated","kinds.ts"),"export const kinds=[1];\n");
   expect(readFileSync(join(output,"generated","kinds.ts"),"utf8")).toBe("export const kinds=[1];\n");
   expect(readFileSync(generated,"utf8")).toBe("export const kinds=[];\n");
   expect(statSync(generated).mode&0o222).toBe(0);
   if(process.platform!=="win32")expect(statSync(join(output,"tool.sh")).mode&0o111).not.toBe(0);
  }));
 }finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(directory,{recursive:true,force:true});}
});
