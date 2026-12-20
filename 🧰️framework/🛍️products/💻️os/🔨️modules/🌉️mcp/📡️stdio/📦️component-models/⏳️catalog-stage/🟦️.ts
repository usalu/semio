import {FileObservationErrorV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧭️ Holds a model request until the configured catalog stage has succeeded. */
export function createMcpCatalogStageGateV1(){
 let finish!:(status:number)=>void,settled=false;const result=new Promise<number>(resolve=>{finish=resolve;});
 return Object.freeze({settle(status:number){if(!settled){settled=true;finish(status);}},async wait(signal:AbortSignal){signal.throwIfAborted();let abort!:()=>void;const cancelled=new Promise<never>((_,reject)=>{abort=()=>reject(signal.reason);signal.addEventListener("abort",abort,{once:true});});try{const status=await Promise.race([result,cancelled]);signal.throwIfAborted();if(status!==0)throw Error(`Configured MCP catalog stage failed: ${status}`);}finally{signal.removeEventListener("abort",abort);}}});
}

/** 🧾️ The selected catalog receipt no longer describes the observed workspace. */
export class McpCatalogStaleV1 extends Error{constructor(){super("Current selected catalog receipt required");}}

/** 🔁️ Shares an authorized refresh after a stale receipt, then repeats the full observation. */
export function createMcpCatalogRefreshV1(stage:()=>Promise<number>,owner:AbortSignal){
 let pending:Promise<number>|undefined;
 return async<T>(inspect:()=>Promise<T>,signal:AbortSignal):Promise<T>=>{
  signal.throwIfAborted();try{const result=await inspect();signal.throwIfAborted();owner.throwIfAborted();return result;}catch(error){signal.throwIfAborted();owner.throwIfAborted();if(!(error instanceof McpCatalogStaleV1)&&!(error instanceof FileObservationErrorV1&&error.code==="changed"))throw error;}
  signal.throwIfAborted();owner.throwIfAborted();
  if(!pending){const current=Promise.resolve().then(stage);pending=current;void current.then(()=>{if(pending===current)pending=undefined;},()=>{if(pending===current)pending=undefined;});}
  let abort!:()=>void;const cancelled=new Promise<never>((_,reject)=>{abort=()=>reject(signal.reason);signal.addEventListener("abort",abort,{once:true});});
  try{const status=await Promise.race([pending,cancelled]);signal.throwIfAborted();owner.throwIfAborted();if(status!==0)throw Error(`Configured MCP catalog stage failed: ${status}`);for(let attempt=1;;attempt++){try{const result=await inspect();signal.throwIfAborted();owner.throwIfAborted();return result;}catch(error){signal.throwIfAborted();owner.throwIfAborted();if(!(error instanceof FileObservationErrorV1&&error.code==="changed")||attempt>=schema.definitions.Policy.const.maximumObservations-1)throw error;}}}finally{signal.removeEventListener("abort",abort);}
 };
}

