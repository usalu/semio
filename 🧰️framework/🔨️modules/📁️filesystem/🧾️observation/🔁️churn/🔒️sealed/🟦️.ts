import {noticeLanguagesV1} from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {concurrentEditOfV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const,holderKey=Symbol.for("semio.sealedPhase.v1");
const depth=():{count:number}=>{const holder=globalThis as unknown as Record<symbol,{count:number}|undefined>;return holder[holderKey]??={count:0};};
const text=(environment:Readonly<Record<string,string|undefined>>,key:"rerun"|"drift",values:Readonly<Record<string,string|number>>):string=>
 noticeLanguagesV1(protocol.languages,environment).map(language=>protocol.texts[language as "en"|"de"][key].replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(values[name]))).join("\n");

/** 🔒️ Enters the sealed phase of this process: from here on a peer edit of the live tree never restarts the command (the restart wrapper rethrows an edit failure instead), because the command runs on inputs it sealed; returns the function that leaves it.
 * @see ./🧬️schema/🔣️.json */
export function enterSealedPhaseV1():()=>void{const row=depth();row.count++;let open=true;return()=>{if(open){open=false;row.count--;}};}
/** 🔎️ Whether this process runs its expensive phase on sealed inputs. */
export function sealedPhaseV1():boolean{return depth().count>0;}
/** 🧭️ Runs `body` as the expensive phase on sealed inputs: a concurrent edit of the live tree that escapes it runs the same phase again (the units it finished are memoized by their owners) up to `maximumReruns` times, announced in the declared languages, and is reported as one drift line when the phase ends; any other failure, or the budget spent, is the phase's failure.
 * @see ./🧬️schema/🔣️.json */
export async function runSealedPhaseV1<T>(body:(rerun:number)=>Promise<T>,options:Readonly<{environment?:Readonly<Record<string,string|undefined>>;report?:(line:string)=>void;signal?:AbortSignal}>={}):Promise<T>{
 const environment=options.environment??process.env,report=options.report??((line:string)=>{try{process.stderr.write(line+"\n");}catch{}}),leave=enterSealedPhaseV1();
 let drift=0,last="";
 try{
  for(let rerun=0;;rerun++){
   options.signal?.throwIfAborted();
   try{const value=await body(rerun);if(drift>0)report(text(environment,"drift",{count:drift,path:last}));return value;}
   catch(error){
    const edit=concurrentEditOfV1(error);
    if(!edit||rerun>=protocol.maximumReruns){if(drift>0)report(text(environment,"drift",{count:drift,path:last}));throw error;}
    drift++;last=edit.path;report(text(environment,"rerun",{path:edit.path,reason:edit.reason,attempt:rerun+1,maximum:protocol.maximumReruns}));
   }
  }
 }finally{leave();}
}
