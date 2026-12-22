import{test,expect}from"bun:test";
import{createHash}from"node:crypto";
import{fileURLToPath,pathToFileURL}from"node:url";
import{resolve,dirname,parse}from"node:path";
import{createRequire}from"node:module";
import Ajv from"ajv";
import originSchema from"./📋️schema.json"with{type:"json"};
import{capturedRuntimeEntryInputFramesV1,runtimeEntrySourcePathV1,readCapturedRuntimeEntryCommandV1,captureRuntimeEntryV1,withCapturedRuntimeEntryProviderV1,capturedRuntimeEntryCommandV1,capturedRuntimeEntryCleanupCommandV1,retainRuntimeEntryCleanupV1}from"../🟦️.ts";
import transport from "./transport.json" with {type:"json"};
import {captureOwnedCommandV1} from "../../../🟦️.ts";
import corpus from"./🔣️.json"with{type:"json"};
import{declareBuildTestEnvelopeV1,withBuildTestInvocationV1}from"../../../../🧪️testing/📥️invocation/🟦️.ts";
import{createIssuedResourceControlV1,withAcceptedPhysicalCleanupV1,beginAcceptedPhysicalCleanupV1}from"../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
declareBuildTestEnvelopeV1({owner:"test:captured-runtime-entry",maximumElapsedMilliseconds:60000,capabilities:{}});
test("neutral runtime Source origins resolve on the actual platform and reject unowned or excessive declarations",()=>{const anchor=resolve("runtime-entry-origin"),ajv=new Ajv({strict:true,allowUnionTypes:true}),validateCase=ajv.compile(originSchema.definitions.Case),admit=ajv.compile(originSchema.definitions.Observation),uri=createRequire(import.meta.resolve("ajv"))("fast-uri")as{resolve(base:string,relative:string):string;parse(value:string):{query?:string;fragment?:string}};for(const row of corpus){expect(validateCase(row),row.name).toBe(true);let modulePath=resolve(anchor,row.modulePath),specifier=row.specifier,expected=row.expectedPath===null?null:resolve(anchor,row.expectedPath);if(row.entryUnits!==undefined){const count=row.entryUnits-dirname(modulePath).length-1;if(count<1)throw Error("Bounded host fixture anchor required");specifier="./"+"e".repeat(count);if(expected!==null)expected=resolve(dirname(modulePath),"e".repeat(count));}if(row.specifierUnits!==undefined)specifier="./"+"e".repeat(row.specifierUnits-2);const moduleURL=pathToFileURL(modulePath).href;let physicalSourceURL=row.physicalSourcePath!==undefined?pathToFileURL(resolve(anchor,row.physicalSourcePath)).href:"physicalOrigin"in row?row.physicalOrigin:undefined;if(row.originUnits!==undefined)physicalSourceURL="file:///"+"e".repeat(row.originUnits-8);const declaration={version:1 as const,moduleURL,...(physicalSourceURL===undefined?{}:{physicalSourceURL}),specifier},origin=physicalSourceURL??moduleURL;let actual:string|null=null,oracle:string|null=null;try{actual=runtimeEntrySourcePathV1(declaration);}catch{}try{const target=uri.resolve(origin,specifier),parts=uri.parse(target),entry=fileURLToPath(target);if(admit({specifier,specifierUnits:specifier.length,origin,originUnits:origin.length,entryUnits:entry.length,query:parts.query??"",fragment:parts.fragment??""}))oracle=entry;}catch{}expect(actual,row.name).toBe(expected);expect(actual,row.name).toBe(oracle);if(actual!==null)expect(parse(actual).root,row.name).toBe(parse(anchor).root);}});
test("captured runtime command hashes and Original custody survive accepted cleanup without a fresh capture",async()=>withBuildTestInvocationV1(async original=>{
 const control=createIssuedResourceControlV1(original,"test:entry",30000),input='{"entry":"original"}',loader='await Bun.stdin.text();',data={version:1 as const,program:process.execPath,arguments:["--eval",loader,"--",hash(input)],input,implementation:hash(input),loader:hash(loader),environment:{BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"as const,SEMIO_CONTENTS_DIRECTORY:"/store"}},declaration={version:1 as const,moduleURL:pathToFileURL(resolve("runtime-entry-origin","original","module.ts")).href,specifier:"./entry.ts"};let captures=0;
 expect(()=>capturedRuntimeEntryCommandV1({}as never,control)).toThrow();
 expect(()=>captureRuntimeEntryV1(declaration,control)).toThrow("provider");
 await withCapturedRuntimeEntryProviderV1({capture:async()=>{captures++;return data;}},async()=>withAcceptedPhysicalCleanupV1(control,{version:1,kind:"native-image",resource:"test:entry-cleanup",reserveMilliseconds:1000},async(cleanup,body)=>{
  const entry=await captureRuntimeEntryV1(declaration,body),command=capturedRuntimeEntryCommandV1(entry,body);expect(command.input).toBe(input);expect(Object.isFrozen(command.arguments)).toBe(true);const retained=retainRuntimeEntryCleanupV1(entry,cleanup,body);await beginAcceptedPhysicalCleanupV1(cleanup);expect(()=>capturedRuntimeEntryCommandV1(entry,body)).toThrow();expect(capturedRuntimeEntryCleanupCommandV1(retained,cleanup)).toBe(command);expect(captures).toBe(1);
 }));
 expect(captures).toBe(1);let reads=0;const accessor={...data,get input(){reads++;return reads===1?input:input+"changed";}};expect(()=>readCapturedRuntimeEntryCommandV1(accessor)).toThrow();expect(reads).toBe(0);expect(()=>readCapturedRuntimeEntryCommandV1(new Proxy(data,{}))).toThrow();for(const mutation of[{...data,input:input+" "},{...data,loader:"0".repeat(64)},{...data,arguments:["--eval",loader,"--","0".repeat(64)]}])expect(()=>readCapturedRuntimeEntryCommandV1(mutation)).toThrow();
}));


test("the ordinary owned capture sends each admitted runtime image to a child byte for byte",async()=>withBuildTestInvocationV1(async original=>{
 const control=createIssuedResourceControlV1(original,"test:runtime-input-frames",30000);
 const loader="const bytes=await Bun.stdin.bytes();console.log(JSON.stringify({bytes:bytes.length,sha256:new Bun.CryptoHasher('sha256').update(bytes).digest('hex')}));";
 for(const row of transport){
  const text="x".repeat(row.prefixBytes)+row.suffix;
  if(row.frames===0){expect(()=>capturedRuntimeEntryInputFramesV1(text),row.name).toThrow();continue;}
  const input=capturedRuntimeEntryInputFramesV1(text);
  expect(input.length,row.name).toBe(row.frames);
  const result=await captureOwnedCommandV1(process.execPath,["--eval",loader],process.cwd(),{control,input});
  expect(JSON.parse(result),row.name).toEqual({bytes:Buffer.byteLength(text),sha256:hash(text)});
 }
}));

test("a refused captured command names its field and limit but never its content, and the real stdin loader fits the declared bound",async()=>{
 const {buildSourceClosureStdinLoaderV1}=await import("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🟦️.ts");
 const {default:entrySchema}=await import("../🧬️schema/🔣️.json",{with:{type:"json"}}),limit=entrySchema.definitions.Policy.const.maximumLoaderBytes,secret="SECRET-IMAGE-CONTENT",input=secret;
 expect(entrySchema.definitions.Command.properties.arguments.items.maxLength).toBe(limit);expect(Buffer.byteLength(buildSourceClosureStdinLoaderV1)).toBeLessThanOrEqual(limit*3/4);
 const loader="y",data={version:1 as const,program:"p".repeat(257),arguments:["--eval",loader,"--",hash(input)],input,implementation:hash(input),loader:hash(loader),environment:{BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"as const,SEMIO_CONTENTS_DIRECTORY:"/store"}};
 let message="";try{readCapturedRuntimeEntryCommandV1(data);}catch(error){message=String(error);}
 expect(message).toContain("/program must contain at most 256 character(s)");expect(message).not.toContain(secret);
});
