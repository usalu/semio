import type {ViteRuntimeChannelV1} from "@semio-tech/repo-lib/dev";
import {isAbsolute,resolve} from "node:path";
import schema from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🧬️schema/🔣️.json" with {type:"json"};

/** 🪪️ Requires the authenticated parent channel whenever the server uses cut-qualified products. */
export function requireCutDemandV1(channel:ViteRuntimeChannelV1|undefined):ViteRuntimeChannelV1{if(!channel||channel.name!==schema.definitions.Protocol.const.name)throw Error("Authenticated component demand channel required for source cut");return channel;}

/** 📸️ Requires a retained source for cut demand while preserving ordinary replay semantics. */
export function activationCutSourceRootV1(options:Readonly<{cutDemand?:ViteRuntimeChannelV1;cutSourceRoot?:string;replaySourceRoot?:string}>):string|undefined{
 if(options.cutDemand===undefined){if(options.cutSourceRoot!==undefined)throw Error("Cut source requires its demand channel");return options.replaySourceRoot;}
 requireCutDemandV1(options.cutDemand);const root=options.cutSourceRoot;if(!root||!isAbsolute(root)||resolve(root)!==root||options.replaySourceRoot!==undefined)throw Error("Authenticated cut demand requires its exact retained source");return root;
}

/** 📩️ Requests one declared component from the cut owner and respects caller cancellation. */
export async function requestCutComponentV1(channel:ViteRuntimeChannelV1,id:string,revision:string,signal:AbortSignal,request:typeof fetch=fetch):Promise<void>{
 signal.throwIfAborted();if(!/^[a-f0-9]{64}$/u.test(revision))throw Error("Exact cut revision required");const protocol=schema.definitions.Protocol.const;const response=await request(channel.endpoint,{method:"POST",headers:{"content-type":"application/json",[protocol.header]:channel.secret},body:JSON.stringify({version:1,id,revision}),signal,redirect:"error",cache:"no-store"});if(response.status!==204)throw Error("Cut component demand failed: "+response.status);signal.throwIfAborted();
}

/** 🧩️ Demands the complete selected closure before checking and staging its cut-qualified products. */
export async function materializeCutClosureV1(closure:readonly string[],demand:(id:string)=>Promise<void>,prepared:(id:string)=>boolean,served:(id:string)=>Promise<boolean>,publish:(id:string)=>Promise<void>):Promise<void>{
 for(const id of closure)await demand(id);
 for(const id of closure)if(!prepared(id))throw Error(`Cut component still unprepared after demand: ${id}`);
 const ready=await Promise.all(closure.map(served));
 for(const[id,index]of closure.map((id,index)=>[id,index] as const))if(!ready[index])await publish(id);
}
