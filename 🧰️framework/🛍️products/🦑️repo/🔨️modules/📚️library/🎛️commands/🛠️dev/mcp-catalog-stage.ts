import {isAbsolute,resolve} from "node:path";

/** 🎯️ Stages only the exact configured catalog provider without changing generic build selection. */
export async function tryStageMcpCatalogV1(input:Readonly<{workspace:string;configured:string|undefined;target:string;catalogTarget:string|undefined;mode:string;held:boolean;signal:AbortSignal}>,ports:Readonly<{provider:(workspace:string,configured:string)=>Promise<Readonly<{project:string;generateTarget:string;publication:Readonly<{outputRoot:string}>}>|undefined>;stage:()=>Promise<string>}>):Promise<boolean>{
 input.signal.throwIfAborted();
 if(input.held||!input.configured||!isAbsolute(input.configured)||!input.catalogTarget||input.target!==`${input.catalogTarget}:${input.mode}`)return false;
 const owner=await ports.provider(input.workspace,input.configured);input.signal.throwIfAborted();
 if(!owner||input.catalogTarget!==`${owner.project}:${owner.generateTarget}`||resolve(input.workspace,owner.publication.outputRoot)!==input.configured)return false;
 const output=await ports.stage();input.signal.throwIfAborted();
 if(resolve(output)!==input.configured)throw Error("The staged MCP catalog does not match the configured catalog");
 return true;
}
