import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./short.json" with {type:"json"};
import {sourceOverlaySpaceAllowedV1,withShortLandSourceOverlayV1} from "../📏️short/🟦️.ts";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../🏗️build/📥️caller/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createRequestedIssuedResourceControlV1} from "@semio-tech/process/routing";
import {withOwnedPlaygroundSourceCutV1} from "../../🟦️.ts";

test("source overlay space policy agrees with independent SQLite arithmetic",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){const oracle=db.query("select ?1 >= ?2 + ?3 as allowed").get(row.free,row.bytes,row.floor) as {allowed:number};expect(sourceOverlaySpaceAllowedV1(row.free,row.bytes,row.floor)).toBe(Boolean(oracle.allowed));expect(Boolean(oracle.allowed)).toBe(row.allowed);}}finally{db.close();}
 expect(sourceOverlaySpaceAllowedV1(Infinity,1,1)).toBe(false);
 expect(sourceOverlaySpaceAllowedV1(1,-1,0)).toBe(false);
});

test("real land workspace is retained and cleaned on failure and cancellation",async()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});
 const directory=mkdtempSync(join(base,"short-")),live=join(directory,"live"),old=process.env.SEMIO_LAND_CACHE,argv=["dev","playground","s","react","prototype"];
 process.env.SEMIO_LAND_CACHE=join(directory,"cache");
 try{
  mkdirSync(live);writeFileSync(join(live,"input"),"fixture");
  const capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:short-land",maximumElapsedMilliseconds:10000},capabilities,Date.now()),original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{
   let created="";
   await expect(withShortLandSourceOverlayV1(live,cut.sourceRoot,7,control,async root=>{created=dirname(root);expect(existsSync(created)).toBe(true);throw Error("fixture failure");})).rejects.toThrow("fixture failure");
   expect(existsSync(created)).toBe(false);
   const stop=new AbortController(),cancelled=createRequestedIssuedResourceControlV1(control,0,stop.signal);
   await expect(withShortLandSourceOverlayV1(live,cut.sourceRoot,7,cancelled,async root=>{created=dirname(root);stop.abort(Error("fixture cancelled"));})).rejects.toThrow("fixture cancelled");
   expect(existsSync(created)).toBe(false);
  }));
 }finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(directory,{recursive:true,force:true});}
});
