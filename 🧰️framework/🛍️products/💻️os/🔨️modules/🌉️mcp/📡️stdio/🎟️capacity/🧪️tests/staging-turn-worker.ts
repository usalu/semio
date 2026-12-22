import {existsSync,writeFileSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {pathToFileURL} from "node:url";

const [modulePath,directory,manifest,mode,markers,id,purpose]=process.argv.slice(2);
if(!modulePath||!directory||!manifest||!mode||!markers||!id)throw Error("Closed fixture arguments required");
const {mcpStagingAdmissionKeyV1,withMcpBuildCapacityV1}=await import(pathToFileURL(modulePath).href);
let framework=dirname(modulePath);
while(basename(framework)!=="🧰️framework"&&dirname(framework)!==framework)framework=dirname(framework);
const routing=await import(pathToFileURL(join(framework,"🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")).href);
const abort=new AbortController();
const mark=(name:string)=>writeFileSync(join(markers,`${id}.${name}`),"1",{flag:"wx"});
const monitor=setInterval(()=>{if(existsSync(join(markers,`${id}.cancel`)))abort.abort(Error("fixture cancelled"));},10);
try{
 mark("request");
 await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:mcp-turn",maximumElapsedMilliseconds:30000},{workspaceRoot:process.cwd()},Date.now()),async(original:unknown)=>{
 const owner=routing.createIssuedResourceControlV1(original,"test:mcp-turn",0);
 const control=routing.createRequestedIssuedResourceControlV1(owner,0,abort.signal);
 const leases=await import(pathToFileURL(join(framework,"🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts")).href);
 const acquire=()=>leases.acquireQueuedResourceLease({directory,resource:"artifact:"+manifest,mode:"exclusive",owner:id,signal:control.signal,control});
 if(id==="blocker"){
  const held=await acquire();mark("grant");
  try{while(!existsSync(join(markers,`${id}.release`)))await Bun.sleep(10);}finally{held.release();}
  return;
 }
 const host=await import(pathToFileURL(join(framework,"🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts")).href);
 const gate=async(options:any,body:(grant:any)=>Promise<unknown>)=>host.withHostCapacityV1({...options,sample:async()=>({host:{version:1,atMs:Date.now(),platform:process.platform,cores:64,totalMegabytes:262144,availableMegabytes:200000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:1,openFilesMaximum:100000,attachedImages:null},swappedOutMegabytes:0})},async(grant:any)=>{mark("grant");return body(grant);});
  await withMcpBuildCapacityV1("fixture",abort.signal,()=>{},async()=>{
   mark("entered");
   mark("body");
   if(id==="nested"){
    mark("waiting");const held=await acquire();held.release();mark("nested");return;
   }
   while(!existsSync(join(markers,`${id}.release`))){abort.signal.throwIfAborted();await Bun.sleep(10);}
  },{gate,environment:{},directory:join(directory,"broker"),exclusiveKey:mcpStagingAdmissionKeyV1(manifest,mode,purpose)});
 });
 mark("done");
}catch(error){
 if(!abort.signal.aborted)throw error;
 mark("cancelled");
}finally{clearInterval(monitor);}
