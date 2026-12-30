import{appendFileSync,existsSync}from"node:fs";
import{startRunV1,finishRunDirectoryV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import{dependencyProvisionPortsV1,ensureRootDependenciesV1,requireCurrentRootDependenciesV1,type DependencyProvisionPortsV1}from"../🗂️registry/🥾️provision/🟦️.ts";
import{rootCommandRegistryV1}from"../🗂️registry/🟦️.ts";
import{resolveBuildHelpLanguageV1}from"../../🏗️build/⚙️operations/🗣️language/🟦️.ts";

/** 📣️ The prefix of a line the MCP gateway forwards to its client. */
export const MCP_DEPENDENCY_PREFIX_V1="[semio-os-mcp] dependencies: ";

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
export async function provisionMcpDependenciesV1(workspace:string,mode:McpProvisioningV1,tell:(line:string)=>void,signal:AbortSignal,environment:NodeJS.ProcessEnv,base:DependencyProvisionPortsV1=dependencyProvisionPortsV1):Promise<void>{
 const registry=rootCommandRegistryV1(),say=(line:string)=>tell(MCP_DEPENDENCY_PREFIX_V1+line);
 if(typeof mode==="object"){
  const held=registry.labels.dependenciesHeld![resolveBuildHelpLanguageV1(registry.languages,[],environment)]!.replace("{free}",String(Math.floor(mode.hold.freeBytes/1048576))).replace("{floor}",String(Math.ceil(mode.hold.floorBytes/1048576)));
  say(held);throw new Error(held);
 }
 if(mode==="report"){
  try{await requireCurrentRootDependenciesV1(workspace,registry,environment);}catch(error){say(error instanceof Error?error.message:String(error));throw error;}
  return;
 }
 const running=registry.labels.provisioningRunning![resolveBuildHelpLanguageV1(registry.languages,[],environment)]!;
 const ports:DependencyProvisionPortsV1={...base,write:say,run:async(...call)=>{
  const record=startRunV1(workspace,{command:"repo dependencies ensure (mcp start)"}),started=base.now();
  const note=(line:string)=>appendFileSync(record.outputPath,line+"\n");
  const beat=setInterval(()=>{const line=running.replaceAll("{seconds}",String(Math.round((base.now()-started)/1000)));say(line);note(line);},30_000);
  try{await base.run(...call);finishRunDirectoryV1(record.directory,{exitCode:0});}
  catch(error){note(error instanceof Error?error.message:String(error));finishRunDirectoryV1(record.directory,{exitCode:signal.aborted?130:1});throw error;}
  finally{clearInterval(beat);}
 }};
 await ensureRootDependenciesV1(workspace,registry,"dev",signal,environment,ports);
}
