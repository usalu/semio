import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import fixture from "./cache-entry.json" with {type:"json"};
import schema from "./cache-entry.schema.json" with {type:"json"};
import {materializePlaygroundSourceOverlayV1} from "../🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../🏗️build/📥️caller/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {withOwnedPlaygroundSourceCutV1} from "../../🟦️.ts";

test("overlay excludes only the retained root machine cache under either selected state",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);const db=new Database(":memory:");
 try{for(const row of fixture){
  const directory=mkdtempSync(join(tmpdir(),"overlay-cache-")),live=join(directory,"live"),oldLand=process.env.SEMIO_LAND_CACHE,oldState=process.env.SEMIO_MACHINE_STATE_DIRECTORY,argv=["dev","playground","sourcing","react","prototype","--source-cut"];
  process.env.SEMIO_LAND_CACHE=join(directory,"land");delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  try{
   mkdirSync(join(live,"node_modules"),{recursive:true});mkdirSync(join(live,"nested",".cache"),{recursive:true});writeFileSync(join(live,"input"),"fixture");writeFileSync(join(live,"nested",".cache","keep"),"nested");
   const caps=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
   await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:overlay-cache",maximumElapsedMilliseconds:30000},caps,Date.now()),original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{
    const stale=join(cut.sourceRoot,".cache","w","old");mkdirSync(stale,{recursive:true});writeFileSync(join(stale,"marker"),"excluded");
    if(process.platform!=="win32")symlinkSync(join(cut.sourceRoot,"input"),join(stale,"link"));
    if(row.selectedState){const state=join(directory,"selected-state");mkdirSync(state);process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;}
    const output=join(directory,"overlay");await materializePlaygroundSourceOverlayV1(live,cut.sourceRoot,cut.sourceDigest,output,control);
    const got={cacheCopied:existsSync(join(output,".cache","w","old","marker")),nestedCopied:existsSync(join(output,"nested",".cache","keep"))};
    const expected=db.query("select ?1 as cacheCopied, ?2 as nestedCopied").get(row.cacheCopied?1:0,row.nestedCopied?1:0) as {cacheCopied:number;nestedCopied:number};
    expect(got).toEqual({cacheCopied:Boolean(expected.cacheCopied),nestedCopied:Boolean(expected.nestedCopied)});
   }));
  }finally{if(oldLand===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=oldLand;if(oldState===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=oldState;rmSync(directory,{recursive:true,force:true});}
 }}finally{db.close();}
},120000);

test("tracked links outside the overlay still fail confinement",async()=>{
 if(process.platform==="win32")return;
 const directory=mkdtempSync(join(tmpdir(),"overlay-external-")),live=join(directory,"live"),oldLand=process.env.SEMIO_LAND_CACHE,oldState=process.env.SEMIO_MACHINE_STATE_DIRECTORY,argv=["dev","playground","sourcing","react","prototype","--source-cut"];
 process.env.SEMIO_LAND_CACHE=join(directory,"land");delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{
  mkdirSync(join(live,"node_modules"),{recursive:true});writeFileSync(join(directory,"foreign"),"foreign");symlinkSync(join(directory,"foreign"),join(live,"external"));
  const caps=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:overlay-confined",maximumElapsedMilliseconds:30000},caps,Date.now()),original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{
   await expect(materializePlaygroundSourceOverlayV1(live,cut.sourceRoot,cut.sourceDigest,join(directory,"overlay"),control)).rejects.toThrow(/playground-source-link-escapes-the-overlay|playground-overlay-differs-from-its-source-cut/u);
  }));
 }finally{if(oldLand===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=oldLand;if(oldState===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=oldState;rmSync(directory,{recursive:true,force:true});}
},120000);
