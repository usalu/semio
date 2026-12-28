import{appendFileSync,existsSync}from"node:fs";
import{join}from"node:path";
import{failureTailV1}from"../../⚡️caching/🚀️bootstrap/📦️dependencies/🧾️failure/🟦️.ts";
import{presentInstallDriftV1}from"../../⚡️caching/🚀️bootstrap/📦️dependencies/🧷️standing/🟦️.ts";
import{DEPENDENCY_PROGRESS_VARIABLE_V1,readDependencyProgressV1}from"../../⚡️caching/🚀️bootstrap/📦️dependencies/🗒️progress/🟦️.ts";
import{startRunV1,finishRunDirectoryV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import{dependencyProvisionPortsV1,ensureRootDependenciesV1,requireCurrentRootDependenciesV1,type DependencyProvisionPortsV1}from"../🗂️registry/🥾️provision/🟦️.ts";
import{rootCommandRegistryV1}from"../🗂️registry/🟦️.ts";
import{resolveBuildHelpLanguageV1}from"../../🏗️build/⚙️operations/🗣️language/🟦️.ts";

/** 📣️ The prefix of a line the MCP gateway forwards to its client. */
export const MCP_DEPENDENCY_PREFIX_V1="[semio-os-mcp] dependencies: ";
/** ✅️ The line that says the dependencies no longer keep the server from starting. */
export const MCP_DEPENDENCY_READY_V1="[semio-os-mcp] dependencies ready";

/** 🧱️ The free bytes of the checkout's volume and the bytes a build must leave free. */
export type McpRoomV1=Readonly<{freeBytes:number;floorBytes:number}>;
/** 🚦️ What a starting server does about its dependencies. */
export type McpProvisioningV1="run"|"report"|Readonly<{hold:McpRoomV1}>;

async function measureMcpRoomV1(workspace:string):Promise<McpRoomV1>{
 const{concurrentFreeBytesV1,concurrentFloorBytesV1}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/💾️storage/🟦️.ts");
 return{freeBytes:await concurrentFreeBytesV1(workspace),floorBytes:await concurrentFloorBytesV1(workspace,workspace)};
}

/** 🚪️ With a published server it keeps serving and only the repairing command is named; without one the dependencies are provisioned in the background, but never begun below the floor. */
export async function mcpProvisioningV1(workspace:string,environment:NodeJS.ProcessEnv,binary:(workspace:string,environment:NodeJS.ProcessEnv)=>string|Promise<string>,room:(workspace:string)=>Promise<McpRoomV1>=measureMcpRoomV1):Promise<McpProvisioningV1>{
 if(existsSync(await binary(workspace,environment)))return"report";
 const measured=await room(workspace);
 return measured.freeBytes<measured.floorBytes?{hold:measured}:"run";
}

/** 🛎️ Never silent: every line reaches `tell`, and every provisioning run leaves a run record that says how it ended. */
export async function provisionMcpDependenciesV1(workspace:string,mode:McpProvisioningV1,tell:(line:string)=>void,signal:AbortSignal,environment:NodeJS.ProcessEnv,base:DependencyProvisionPortsV1=dependencyProvisionPortsV1,beatMilliseconds=30_000,present:(workspace:string)=>readonly string[]|undefined=presentInstallDriftV1):Promise<void>{
 const registry=rootCommandRegistryV1(),say=(line:string)=>tell(MCP_DEPENDENCY_PREFIX_V1+line);
 const key=base.stamp?.key(workspace)?.key,current=key!==undefined&&await base.stamp?.sealed(workspace)===key,drift=current?undefined:present(workspace);
 if(drift!==undefined){
  const values={count:String(drift.length),removed:drift.slice(0,8).join(", ")};
  say(Object.entries(values).reduce((text,[name,value])=>text.replaceAll(`{${name}}`,value),registry.labels.dependenciesDrift![resolveBuildHelpLanguageV1(registry.languages,[],environment)]!));
  tell(MCP_DEPENDENCY_READY_V1);return;
 }
 if(typeof mode==="object"){
  const held=registry.labels.dependenciesHeld![resolveBuildHelpLanguageV1(registry.languages,[],environment)]!.replace("{free}",String(Math.floor(mode.hold.freeBytes/1048576))).replace("{floor}",String(Math.ceil(mode.hold.floorBytes/1048576)));
  say(held);throw new Error(held);
 }
 if(mode==="report"){
  try{await requireCurrentRootDependenciesV1(workspace,registry,environment);}catch(error){say(error instanceof Error?error.message:String(error));throw error;}
  return;
 }
 const language=resolveBuildHelpLanguageV1(registry.languages,[],environment),running=registry.labels.provisioningRunning![language]!,unreported=registry.labels.provisioningUnreported![language]!;
 const ports:DependencyProvisionPortsV1={...base,write:say,run:async(command,args,cwd,label,child,cancelled)=>{
  const record=startRunV1(workspace,{command:"repo dependencies ensure (mcp start)"}),started=base.now();
  const note=(line:string)=>appendFileSync(record.outputPath,line+"\n");
  const progress=join(record.directory,"progress.txt"),tail=failureTailV1();
  let step="",since=started;
  const beat=setInterval(()=>{const at=base.now(),noted=readDependencyProgressV1(progress)??unreported,unchanged=noted===step;if(!unchanged){step=noted;since=at;}const line=running.replaceAll("{seconds}",String(Math.round((at-started)/1000)))+" "+noted+(unchanged?" "+registry.labels.provisioningStepUnchanged![language]!.replaceAll("{seconds}",String(Math.round((at-since)/1000))):"");say(line);note(line);},beatMilliseconds);
  try{await base.run(command,args,cwd,label,{...child,[DEPENDENCY_PROGRESS_VARIABLE_V1]:progress},cancelled,line=>tail.add(line));finishRunDirectoryV1(record.directory,{exitCode:0});}
  catch(error){for(const line of[...tail.lines(),readDependencyProgressV1(progress)??unreported,error instanceof Error?error.message:String(error)])note(line);finishRunDirectoryV1(record.directory,{exitCode:signal.aborted?130:1});throw error;}
  finally{clearInterval(beat);}
 }};
 await ensureRootDependenciesV1(workspace,registry,"dev",signal,environment,ports);
 tell(MCP_DEPENDENCY_READY_V1);
}
