import {createInterface} from "node:readline";
import {join} from "node:path";
import {writeFileSync} from "node:fs";
import {beginEarlyMcpInputV1,prependEarlyMcpInputV1,handoffEarlyMcpInputV1} from "../🟦️.ts";
const mode=process.argv[2]!,early=beginEarlyMcpInputV1(process.stdin,8);
setTimeout(()=>process.exit(7),15000).unref();
process.stdout.write("ready\n");
if(mode==="queue-real"){
 const base=process.cwd(),module=join(base,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts");
 const {withRootCommandCapacityV1,BUILD_HOST_CAPACITY_POLICY_V1}=await import(module),directory=process.argv[3]!,environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
 const policy={...BUILD_HOST_CAPACITY_POLICY_V1,wait:{...BUILD_HOST_CAPACITY_POLICY_V1.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}};
 const sample=async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:512,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0});
 try{await withRootCommandCapacityV1("root:dev mcp stdio os",async()=>{throw Error("unadmitted body ran")},{environment,directory,policy,signal:early.signal,megabytes:2048,write:(line:string)=>{if(line.includes("waiting"))writeFileSync(join(directory,"queued"),"yes")},sample});process.exitCode=2}catch{process.stdout.write(early.signal.aborted?"cancelled\n":"failed\n")}early.dispose();
}else if(mode==="provision-real"){
 const base=process.cwd(),processModule=join(base,"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript"),library=join(base,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
 const {createScriptProcessEnvelope,withScriptProcessEnvelope,withHandledScriptInvocationSignalV1}=await import(join(processModule,"🧭️routing/🟦️.ts"));
 const {runOwnedCommand}=await import(join(processModule,"🎛️execution/🟦️.ts"));
 const {dependencyProvisionPortsV1,ensureRootDependenciesV1}=await import(join(library,"🎛️commands/🗂️registry/🥾️provision/🟦️.ts"));
 const {rootCommandRegistryV1}=await import(join(library,"🎛️commands/🗂️registry/🟦️.ts"));
 const ports={...dependencyProvisionPortsV1,stamp:undefined,write:()=>{},run:async (_c:string,_a:readonly string[],cwd:string,_l:string,_e:unknown,signal:AbortSignal)=>runOwnedCommand(process.execPath,[join(import.meta.dir,"child.ts"),process.argv[3]!],cwd,"fixture-child",0,{signal,outputStyle:"stream",stdout:"stderr"})};
 const result=await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"early-mcp-test",maximumElapsedMilliseconds:0},{},Date.now()),invocation=>withHandledScriptInvocationSignalV1(invocation,early.signal,actual=>ensureRootDependenciesV1(base,rootCommandRegistryV1(),"dev",actual.control.signal,{SEMIO_LANGUAGE:"en"},ports)));
 process.stdout.write(result.status+"\n");early.dispose();
}else if(mode==="replay"){
 await new Promise<void>(resolve=>setTimeout(resolve,150));
 prependEarlyMcpInputV1(process.stdin,Buffer.from("A"));handoffEarlyMcpInputV1(process.stdin);
 const lines:string[]=[];const reader=createInterface({input:process.stdin});reader.on("line",line=>lines.push(line));await new Promise<void>(resolve=>reader.once("close",resolve));process.stdout.write("bytes:"+lines.join("\n")+"\n");
}else{
 await new Promise<void>(resolve=>{if(early.signal.aborted)return resolve();early.signal.addEventListener("abort",()=>resolve(),{once:true})});
 process.stdout.write("cancelled\n");early.dispose();
}
