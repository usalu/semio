/** 🧪️ Runs the retained TS status presenter against the same physical store and transport as the public route. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const checkout=process.env.SEMIO_REMOTE_CACHE_TEST_SOURCE!;
const build=join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {remoteCacheStatusV1}=await import(pathToFileURL(join(build,"🌐️remote-cache","⌨️command","🟦️.ts")).href) as typeof import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/⌨️command/🟦️.ts");
const {buildBackendIdsV1}=await import(pathToFileURL(join(build,"🔌️backends","🟦️.ts")).href);
const {loadBuildBackendV1}=await import(pathToFileURL(join(build,"🔌️backends","🚚️loading","🟦️.ts")).href);
const root=process.cwd();
try{
 const status=await remoteCacheStatusV1(process.argv.slice(2),{root,environment:process.env,signal:new AbortController().signal,progress:async()=>{},write:line=>process.stdout.write(line+"\n"),tools:()=>Promise.all(buildBackendIdsV1().map(async (id:string)=>(await loadBuildBackendV1(id)).remoteCache()))});
 process.stdout.write(JSON.stringify(status,null,2)+"\n");
}catch(error){console.error((error as Error).message);process.exitCode=2;}
