import {AsyncLocalStorage} from "node:async_hooks";
import {noticeLanguagesV1} from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {concurrentEditOfV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const,holderKey=Symbol.for("semio.sealedPhase.v1");
type SealedPhaseV1={active:AsyncLocalStorage<boolean>;escaped:WeakSet<object>};
const holder=globalThis as unknown as Record<symbol,SealedPhaseV1|undefined>;
const state=holder[holderKey]??={active:new AsyncLocalStorage<boolean>(),escaped:new WeakSet<object>()};
const text=(environment:Readonly<Record<string,string|undefined>>,key:"rerun"|"drift",values:Readonly<Record<string,string|number>>):string=>
 noticeLanguagesV1(protocol.languages,environment).map(language=>protocol.texts[language as "en"|"de"][key].replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(values[name]))).join("\n");

/** 🔎️ Determines whether the current call is sealed or the exact error escaped a sealed phase. */
export function sealedPhaseV1(error?:unknown):boolean{
 return error===undefined?state.active.getStore()===true:typeof error==="object"&&error!==null&&state.escaped.has(error);
}
/** 🧭️ Runs `body` as the expensive phase on sealed inputs: a concurrent edit of the live tree that escapes it runs the same phase again (the units it finished are memoized by their owners) up to `maximumReruns` times, announced in the declared languages, and is reported as one drift line when the phase ends; any other failure, or the budget spent, is the phase's failure.
 * @see ./🧬️schema/🔣️.json */
export async function runSealedPhaseV1<T>(body:(rerun:number)=>Promise<T>,options:Readonly<{environment?:Readonly<Record<string,string|undefined>>;report?:(line:string)=>void;signal?:AbortSignal}>={}):Promise<T>{
 const environment=options.environment??process.env,report=options.report??((line:string)=>{try{process.stderr.write(line+"\n");}catch{}});
 return state.active.run(true,async()=>{
  let drift=0,last="";
  for(let rerun=0;;rerun++){
   options.signal?.throwIfAborted();
   try{const value=await body(rerun);if(drift>0)report(text(environment,"drift",{count:drift,path:last}));return value;}
   catch(error){
    const edit=concurrentEditOfV1(error);
    if(!edit||rerun>=protocol.maximumReruns){
     if(edit&&typeof error==="object"&&error!==null)state.escaped.add(error);
     if(drift>0)report(text(environment,"drift",{count:drift,path:last}));
     throw error;
    }
    drift++;last=edit.path;report(text(environment,"rerun",{path:edit.path,reason:edit.reason,attempt:rerun+1,maximum:protocol.maximumReruns}));
   }
  }
 });
}
