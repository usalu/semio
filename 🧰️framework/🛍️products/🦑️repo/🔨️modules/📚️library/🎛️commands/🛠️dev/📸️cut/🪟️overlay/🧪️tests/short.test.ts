import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {tmpdir} from "node:os";
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./short.json" with {type:"json"};
import {sourceOverlaySpaceAllowedV1,waitForSourceOverlaySpaceV1,withShortLandSourceOverlayV1} from "../📏️short/🟦️.ts";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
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
   await expect(withShortLandSourceOverlayV1(live,cut.sourceRoot,oversized,control,async()=>{throw Error("Unexpected overlay allocation");})).rejects.toThrow(new RegExp(String.raw`Insufficient source overlay volume space \(\d+ bytes available, ${oversized} bytes for the source, \d+ bytes reserved\)`));
   await expect(withShortLandSourceOverlayV1(live,cut.sourceRoot,7,control,async root=>{created=dirname(root);expect(existsSync(created)).toBe(true);throw Error("fixture failure");})).rejects.toThrow("fixture failure");
   expect(existsSync(created)).toBe(false);
   const stop=new AbortController(),cancelled=createRequestedIssuedResourceControlV1(control,0,stop.signal);
   await expect(withShortLandSourceOverlayV1(live,cut.sourceRoot,7,cancelled,async root=>{created=dirname(root);stop.abort(Error("fixture cancelled"));})).rejects.toThrow("fixture cancelled");
   expect(existsSync(created)).toBe(false);
  }));
 }finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(directory,{recursive:true,force:true});}
});


test("bounded overlay volume wait follows current telemetry and cancellation",async()=>{
 const caps=createNativeBuildCallerCapabilitiesV1(resolve("."),["dev","playground","sourcing","react","prototype","--source-cut"],"nx",{SEMIO_BUILD_MODE:"prototype"});await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:overlay-space",maximumElapsedMilliseconds:10000},caps,Date.now()),async original=>{const control=createIssuedResourceControlV1(original,"test:space",0);for(const row of fixture.waitCases){expect(new Ajv().validate(schema.definitions.SpaceWaitCase,row)).toBe(true);let now=0,index=0,sleeps=0;const ports={now:()=>now,measure:()=>({free:row.free[Math.min(index++,row.free.length-1)]!,total:row.total}),sleep:async(ms:number)=>{now+=ms;sleeps++;}},db=new Database(":memory:");try{const possible=db.query("select ?1 >= ?2 + ?3 as ok").get(row.total,row.bytes,row.floor) as {ok:number};expect(Boolean(possible.ok)).toBe(row.outcome!=="impossible");let outcome="ready";try{await waitForSourceOverlaySpaceV1(row.bytes,row.floor,control,ports,{pollMilliseconds:1,maximumMilliseconds:2});}catch(error){outcome=String(error).includes("Insufficient")?(possible.ok?"timeout":"impossible"):"other";}expect(outcome).toBe(row.outcome);expect(sleeps).toBe(row.sleeps);}finally{db.close();}}
 const stop=new AbortController(),cancelled=createRequestedIssuedResourceControlV1(control,0,stop.signal),reason=Error("space cancelled");await expect(waitForSourceOverlaySpaceV1(50,40,cancelled,{now:()=>0,measure:()=>({free:1,total:200}),sleep:async()=>{stop.abort(reason);}},{pollMilliseconds:1,maximumMilliseconds:2})).rejects.toBe(reason);
 });
});
