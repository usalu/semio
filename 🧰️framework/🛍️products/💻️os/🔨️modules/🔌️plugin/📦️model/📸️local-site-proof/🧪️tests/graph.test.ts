import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";
import vectors from "./held-vectors.json" with {type:"json"};
import schema from "./held-schema.json" with {type:"json"};
import {withGraphLocalSiteModelsV1} from "../🧊️held.ts";

test("an invented graph Original cannot mint model source custody",async()=>{
 await expect(withGraphLocalSiteModelsV1("/workspace",{} as never,{} as never,{version:1,models:[]},async()=>{})).rejects.toThrow();
});

test("graph source and model custody reject independent mutation vectors",async()=>{
 expect(new Ajv().validate(schema,vectors)).toBe(true);const db=new Database(":memory:");
 try{for(const row of vectors){
  const expected=(db.query("select ?1='none' as ok").get(row.fault) as {ok:number}).ok===1,controller=new AbortController(),control={signal:controller.signal},intent={version:1,mode:"release",pluginId:"demo",cratePath:"crate"},encoder=new TextEncoder(),events:string[]=[];let held=false,published=false;
  if(row.fault==="cancelled")controller.abort();
  const model={intent,control,descriptor:"/model/descriptor.json",descriptorPack:"/model/descriptor.pack",sources:{rows:[],sourceTreeDigest:"x"},recheck:async()=>events.push("model-recheck")};
  const ports={schema:{},validateJsonSchemaSubset:()=>[],readComponentModelIntentV1:(v:unknown)=>v,readNativeCallerAuthorityV1:()=>({original:{}}),sameCallerCheckoutV1:()=>true,withBuildSiteTaskSourceV1:async(_i:unknown,_c:unknown,body:any)=>{events.push("graph-held");try{return await body("/cut","digest",async()=>{control.signal.throwIfAborted();if(row.fault==="expired"||row.fault==="after"&&published)throw Error("expired")},control)}finally{events.push("graph-release")}},withComponentModelV1:async(_w:unknown,_i:unknown,_v:unknown,_c:unknown,body:any)=>{held=true;try{return await body(model)}finally{held=false;events.push("model-release")}},assertComponentCheckoutProvenanceV1:async()=>{expect(held).toBe(true);if(row.fault==="source")throw Error("source")},readArtifactBytesV1:async(path:string)=>{expect(held).toBe(true);const pack=path.endsWith(".pack"),authored=path.startsWith("/cut/");return encoder.encode(authored&&((pack&&row.fault==="pack")||(!pack&&row.fault==="json"))?"different":pack?"pack":"json")},requireExactLocalSiteDescriptorV1:(a:any,b:any)=>{if(Buffer.compare(a.json,b.json)||Buffer.compare(a.pack,b.pack))throw Error("descriptor")},realpath:async(v:string)=>v,relative:(a:string,b:string)=>b.slice(a.length+1),isAbsolute:(v:string)=>v.startsWith("/"),sep:"/",join:(...v:string[])=>v.join("/"),dirname:(v:string)=>v.slice(0,v.lastIndexOf("/")),DESCRIPTOR_JSON_REL_PATH:["descriptor.json"],CATALOG_DESCRIPTOR_PACK_FILENAME:"descriptor.pack",CATALOG_DESCRIPTOR_MAX_BYTES:1024};
  const api=await loadProductFunctionsV1(new URL("../🧊️held.ts",import.meta.url),["withGraphLocalSiteModelsV1"],ports);let accepted=true;
  try{await api.withGraphLocalSiteModelsV1("/workspace",{},control,{version:1,models:row.fault==="duplicate"?[intent,intent]:[intent]},async(_models:unknown,recheck:()=>Promise<void>)=>{await recheck();published=true})}catch{accepted=false}
  expect(accepted,row.fault).toBe(expected);expect(events.at(-1)).toBe("graph-release");if(row.fault!=="none"&&row.fault!=="after")expect(published).toBe(false);
 }}finally{db.close()}
});
