/** 🔐️ Contract: the command the runtime scope captures for a declared runtime entry (version, program, the four arguments with the loader, the closure text, both digests, the closed environment) satisfies the closed schema of a captured runtime entry, for the admitted and for the compiler role, with the loaders every closure publishes. A loader that outgrew the bound of the schema (65,536 characters and UTF-8 bytes, and 262,144 bytes of the whole command) made every release build refuse with "Closed captured runtime entry command required".
 * @see ../../🟦️.ts
 * @see ../../../../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🧬️schema/🔣️.json */
import{test,expect}from"bun:test";
import{existsSync,readFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{createHash}from"node:crypto";
import{declareLibraryBuildTestEnvelopeV1}from"../../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import{withBuildTestInvocationV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts";
import{createIssuedResourceControlV1,receiveScriptProcessInvocation}from"../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{captureRuntimeEntryV1,capturedRuntimeEntryCommandV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🟦️.ts";
import schema from"../../../../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🧬️schema/🔣️.json";
import json from"../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧬️schema/📥️json.json";
import{nativeDirectoryRuntimeEntryV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/📜️script.ts";
import{buildSourceClosureStdinLoaderV1,buildSourceClosureStreamLoaderV1,buildSourceClosureWarmLoaderV1}from"../../../../🟦️.ts";
import{buildSourceClosureLoaderV1}from"../../../../🍞️bun/📜️file/🟦️.ts";
import{withRepositoryCompilerRuntimeEntriesV1,withRepositoryRuntimeEntriesV1}from"../../🟦️.ts";
declareLibraryBuildTestEnvelopeV1({suite:"build-source-closure",maximumElapsedMilliseconds:300000,scratch:"checkout"});

const repositoryRoot=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const invoke=(body:Parameters<typeof withBuildTestInvocationV1>[0])=>process.env.SEMIO_SCRIPT_PROCESS_INVOCATION===undefined?withBuildTestInvocationV1(body):receiveScriptProcessInvocation(process.env,body as never).then(()=>undefined);
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");

test("every loader a closure publishes fits the bounds of the captured command: characters and UTF-8 bytes of one string, and the whole command",()=>{
 const strings=json.properties.maximumStringUtf8Bytes.const,total=json.properties.maximumTotalUtf8Bytes.const,loader=schema.definitions.Policy.const.maximumLoaderBytes;
 for(const[name,text]of Object.entries({stdin:buildSourceClosureStdinLoaderV1,stream:buildSourceClosureStreamLoaderV1,warm:buildSourceClosureWarmLoaderV1,file:buildSourceClosureLoaderV1})){
  expect(text.length,name+" characters").toBeLessThanOrEqual(schema.definitions.Command.properties.arguments.items.maxLength);
  expect(Buffer.byteLength(text),name+" UTF-8 bytes").toBeLessThanOrEqual(Math.min(strings,loader));
  expect(Buffer.byteLength(text)*2,name+" half of the whole command").toBeLessThanOrEqual(total);
 }
});

test("the admitted and the compiler runtime scope capture a command that satisfies the closed schema (one invocation: a process receives its birth envelope once)",()=>invoke(async original=>{
 for(const role of["admitted","compiler"]as const){
  const control=createIssuedResourceControlV1(original,"test:runtime-entry-schema-"+role,240000),scope=role==="admitted"?withRepositoryRuntimeEntriesV1:withRepositoryCompilerRuntimeEntriesV1;
  await scope(repositoryRoot,original,control,async()=>{
   const token=await captureRuntimeEntryV1(nativeDirectoryRuntimeEntryV1(),control),command=capturedRuntimeEntryCommandV1(token,control);
   expect(validateJsonSchemaSubset(schema.definitions.Command,command,schema),role+" validation problems").toEqual([]);
   expect(command.arguments).toHaveLength(2);expect(command.arguments[0]).toEndWith(command.loader+".loader.js");expect(command.arguments[1]).toBe(command.implementation);
   expect(hash(readFileSync(command.arguments[0]!,"utf8"))).toBe(command.loader);expect(hash(command.input)).toBe(command.implementation);
   expect(Object.keys(command.environment)).toEqual(["BUN_RUNTIME_TRANSPILER_CACHE_PATH","SEMIO_CONTENTS_DIRECTORY"]);
  });
 }
}),560000);
