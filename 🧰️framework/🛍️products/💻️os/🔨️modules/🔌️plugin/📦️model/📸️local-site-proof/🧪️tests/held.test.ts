import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";
import vectors from "./held-vectors.json" with {type:"json"};
import schema from "./held-schema.json" with {type:"json"};
import {withFrozenLocalSiteModelsV1} from "../🧊️held.ts";

test("an invented lane cannot mint source custody",async()=>{
 await expect(withFrozenLocalSiteModelsV1("/workspace",{} as never,{} as never,{} as never,{version:1,models:[]},async()=>{})).rejects.toThrow("Live frozen release source custody required");
});

test("held source and model custody encloses exact source and descriptor checks",async()=>{
 expect(new Ajv().validate(schema,vectors)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of vectors){
  const expected=(db.query("select ?1='none' as ok").get(row.fault) as {ok:number}).ok===1;
  expect(row.accepted).toBe(expected);
  const events:string[]=[],controller=new AbortController(),signal=controller.signal,control={signal},invocation={},lane={},intent={version:1,mode:"release",pluginId:"demo",cratePath:"crate"},encoder=new TextEncoder();
  if(row.fault==="cancelled")controller.abort();
  let retained=false,published=false;
  const model={intent,control,descriptor:"/model/descriptor.json",descriptorPack:"/model/descriptor.pack",sources:{rows:[],sourceTreeDigest:"x"},recheck:async()=>events.push("model-recheck")};
  const ports={
   schema:{},validateJsonSchemaSubset:()=>[],readComponentModelIntentV1:(value:unknown)=>value,
   requireFrozenReleaseSourceLaneV1:()=>{signal.throwIfAborted();events.push("source-held");if(row.fault==="expired"||row.fault==="after"&&published)throw Error("expired");return {sourceRoot:"/cut",sourceDigest:"a".repeat(64)}},
   withComponentModelV1:async(_w:unknown,_i:unknown,_v:unknown,_c:unknown,body:any)=>{retained=true;events.push("model-held");try{return await body(model)}finally{retained=false;events.push("model-release")}},
   assertComponentCheckoutProvenanceV1:async()=>{expect(retained).toBe(true);events.push("source-check");if(row.fault==="source")throw Error("source")},
   readArtifactBytesV1:async(path:string)=>{expect(retained).toBe(true);const pack=path.endsWith(".pack");const authored=path.startsWith("/cut/");return encoder.encode(authored&&((pack&&row.fault==="pack")||(!pack&&row.fault==="json"))?"different":pack?"pack":"json")},
   requireExactLocalSiteDescriptorV1:(authored:any,actual:any)=>{if(Buffer.compare(authored.json,actual.json)||Buffer.compare(authored.pack,actual.pack))throw Error("descriptor")},
   realpath:async(value:string)=>value,relative:(root:string,path:string)=>path.slice(root.length+1),isAbsolute:(value:string)=>value.startsWith("/"),sep:"/",
   join:(...values:string[])=>values.join("/"),dirname:(value:string)=>value.slice(0,value.lastIndexOf("/")),DESCRIPTOR_JSON_REL_PATH:["descriptor.json"],CATALOG_DESCRIPTOR_PACK_FILENAME:"descriptor.pack",CATALOG_DESCRIPTOR_MAX_BYTES:1024,
  };
  const {withFrozenLocalSiteModelsV1}=await loadProductFunctionsV1(new URL("../🧊️held.ts",import.meta.url),["withFrozenLocalSiteModelsV1"],ports);
  let accepted=true;
  try{await withFrozenLocalSiteModelsV1("/workspace",invocation,control,lane,{version:1,models:row.fault==="duplicate"?[intent,intent]:[intent]},async(_models:unknown,recheck:()=>Promise<void>)=>{await recheck();published=true;});}catch{accepted=false}
  expect(accepted,row.fault).toBe(expected);
  if(events.includes("model-held"))expect(events.at(-1)).toBe("model-release");
  if(row.fault!=="none"&&row.fault!=="after")expect(published).toBe(false);
 }
 }finally{db.close()}
});
