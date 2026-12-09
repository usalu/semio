import {spawnSync} from "node:child_process";
import {accessSync,constants,statSync} from "node:fs";
import {delimiter,isAbsolute,join} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import { refuseCachingV1 } from "../../../../📖️texts/🟦️.ts";

/** 🔌️ Supplies host facts without placing package execution outside the caller's command port. */
export interface BrowserSystemPortV1 {
 readonly platform:string;
 readonly root:boolean;
 readonly escalate:boolean;
 resolve(name:string):string|null;
 isFile(path:string):boolean;
}
/** 🏃️ Executes a browser prerequisite under the existing dependency phase. */
export type BrowserDependencyCommandV1=(command:string,args:readonly string[],environment:Readonly<Record<string,string|undefined>>)=>Promise<unknown>;

/** 🖥️ Resolves executable host tools using only the caller's explicit environment. */
export function browserSystemPortV1(environment:Readonly<Record<string,string|undefined>>):BrowserSystemPortV1 {
 const resolve=(name:string):string|null=>{
  for(const directory of (environment.PATH??"").split(delimiter)){
   if(!isAbsolute(directory))continue;
   const path=join(directory,name);
   try{accessSync(path,constants.X_OK);if(statSync(path).isFile())return path;}catch(error){if(!["ENOENT","ENOTDIR","EACCES"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
  }
  return null;
 };
 const root=process.getuid?.()===0;
 const sudo=process.platform==="linux"&&!root?resolve("sudo"):null;
 let escalate=process.platform!=="linux"||root;
 if(sudo){try{escalate=spawnSync(sudo,["-n","true"],{windowsHide:true,stdio:"ignore"}).status===0;}catch{escalate=false;}}
 return {platform:process.platform,root,escalate,resolve,isFile(path){try{return statSync(path).isFile();}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return false;throw error;}}};
}

/** 🌐️ Installs Linux browser libraries when noninteractive privileges exist, then downloads Chromium through the same bounded command port. */
export async function prepareBrowserDependenciesV1(port:BrowserSystemPortV1,execute:BrowserDependencyCommandV1,runtime:string,cli:string,environment:Readonly<Record<string,string|undefined>>,signal:AbortSignal,offline:boolean):Promise<void> {
 signal.throwIfAborted();
 if(offline)throw refuseCachingV1("failed","bootstrap.browser-provisioning-requires-online-authority");
 if(port.platform==="linux"&&port.escalate!==false){
  if(!port.isFile(cli))throw refuseCachingV1("invalid","bootstrap.playwright-cli-required");
  let manager:string|undefined,executable:string|null=null;
  for(const candidate of policy.order){const resolved=port.resolve(candidate);if(resolved){manager=candidate;executable=resolved;break;}}
  if(!manager||!executable)throw refuseCachingV1("invalid","bootstrap.supported-linux-package-manager-required");
  const row=policy.packages.find(row=>row.manager===manager),apt=manager==="apt-get";
  let command=apt?runtime:executable,args=apt?[cli,"install-deps","chromium"]:[...row!.arguments,...row!.packages];
  const bounded=apt?{...environment,DEBIAN_FRONTEND:"noninteractive"}:environment;
  if(!port.root){
   const sudo=port.resolve("sudo");if(!sudo)throw refuseCachingV1("invalid","bootstrap.noninteractive-sudo-required");
   if(apt){const env=port.resolve("env");if(!env)throw refuseCachingV1("invalid","bootstrap.system-env-executable-required");args=["-n","--",env,"DEBIAN_FRONTEND=noninteractive",command,...args];}
   else args=["-n","--",command,...args];
   command=sudo;
  }
  signal.throwIfAborted();
  await execute(command,args,bounded);
  signal.throwIfAborted();
 }
 if(port.platform==="linux"&&port.escalate===false&&!port.isFile(cli))throw refuseCachingV1("invalid","bootstrap.playwright-cli-required");
 await execute(runtime,[cli,"install","chromium"],environment);
 signal.throwIfAborted();
}
