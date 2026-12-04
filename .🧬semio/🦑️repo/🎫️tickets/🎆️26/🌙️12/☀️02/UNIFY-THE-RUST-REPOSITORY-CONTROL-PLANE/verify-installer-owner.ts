import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd();
const load=(path:string)=>import(pathToFileURL(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript",path,"🟦️.ts")).href);
const routing=await load("🧭️routing");
const execution=await load("🎛️execution");
const files=process.argv.slice(2).map(file=>resolve(file));
if(!files.length)throw Error("At least one installer test file required");
await routing.receiveOrOpenScriptProcessInvocationV1(process.env,"repository:build",async invocation=>{
 const control=routing.createIssuedResourceControlV1(invocation,"repo:installer-acceptance",60000);
 const env=routing.scriptResourceProcessEnvironmentV1(control,routing.scriptInvocationEnvironment(invocation,process.env));
 await execution.runOwnedCommand(process.execPath,["--smol","test",...files],root,"repo:installer-acceptance",60000,{control,signal:control.signal,env});
});
