import {createHash,randomUUID} from "node:crypto";
import policy from "./mcp-catalog-flight.json" with {type:"json"};
import {isAbsolute,resolve} from "node:path";

/** 🎯️ Stages only the exact configured catalog provider without changing generic build selection. */
export async function tryStageMcpCatalogV1(input:Readonly<{workspace:string;configured:string|undefined;target:string;catalogTarget:string|undefined;mode:string;held:boolean;signal:AbortSignal}>,ports:Readonly<{provider:(workspace:string,configured:string)=>Promise<Readonly<{project:string;generateTarget:string;publication:Readonly<{outputRoot:string}>}>|undefined>;stage:()=>Promise<string>}>):Promise<boolean>{
 input.signal.throwIfAborted();
 if(input.held||input.mode!=="prototype"||!input.configured||!isAbsolute(input.configured)||!input.catalogTarget||input.target!==`${input.catalogTarget}:${input.mode}`)return false;
 const owner=await ports.provider(input.workspace,input.configured);input.signal.throwIfAborted();
 if(!owner||input.catalogTarget!==`${owner.project}:${owner.generateTarget}`||resolve(input.workspace,owner.publication.outputRoot)!==input.configured)return false;
 const output=await ports.stage();input.signal.throwIfAborted();
 if(resolve(output)!==input.configured)throw Error("The staged MCP catalog has a different publication");
 return true;
}

/** 🪢️ Shares exact receipt verification and any necessary repair within one catalog flight. */
export async function coalesceMcpCatalogV1(signal:AbortSignal,current:(signal:AbortSignal)=>Promise<boolean>,schedule:(work:(signal:AbortSignal)=>Promise<void>)=>Promise<void>,build:(signal:AbortSignal)=>Promise<void>):Promise<void>{
 signal.throwIfAborted();
 await schedule(async owner=>{
  const verify=async()=>{
   owner.throwIfAborted();
   const ready=await current(owner);
   owner.throwIfAborted();
   return ready;
  };
  if(await verify())return;
  for(let attempt=0;attempt<policy.maximumAttempts;attempt++){
   await build(owner);
   if(await verify())return;
  }
  throw Error("MCP catalog receipt did not hold after preparation");
 });
 signal.throwIfAborted();
}

/** 🔑️ Binds catalog sharing to the verification protocol, exact runtime, authority and verified build environment. */
export function mcpCatalogFingerprintV1(runtime:string,authority:readonly string[],environment:readonly (readonly [string,string])[]|undefined):string{
 return environment===undefined?"unverified:"+randomUUID():createHash("sha256").update(JSON.stringify(["verified-receipt-v1",runtime,authority,environment])).digest("hex");
}
