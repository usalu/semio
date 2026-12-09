import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {machinePathV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {awaitMissingImportV1,implementationPathShownV1,lastChangeOfV1,missingImportOfV1} from "../../🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🔕️quiet/🟨️.mjs";
import {nxBuildEngineClosureV1} from "../../🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;
const sha256=(value:string)=>createHash("sha256").update(value).digest("hex");
const render=(row:string,values:Record<string,string|number>)=>row.replace(/\{(\w+)\}/gu,(_all,name:string)=>String(values[name]));
const fill=(text:{en:string;de:string},values:Record<string,string|number>)=>[text.en,text.de].map(row=>render(row,values)).join(" | ");
const bilingual=(text:{en:string;de:string},values:Record<string,string|number>)=>Object.freeze({en:render(text.en,values),de:render(text.de,values)});

/** 🚫️ The typed refusal of an incomplete command implementation: a boundary renders `texts` in the chosen language and exits non-zero, so a refused gate can never end a command with status 0 and no output.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🧬️schema/🔣️.json TypedRefusals */
export class ImportClosureRefusedV1 extends Error{
 readonly texts:Readonly<{en:string;de:string}>;
 constructor(texts:Readonly<{en:string;de:string}>){super(texts.en);this.name="ImportClosureRefused";this.texts=texts;}
}
const defaultRoot=fileURLToPath(new URL("../../../../../../../",import.meta.url));

/** 🔌️ The one way the gate walks the closure: the root it is relative to and the walk of its files, which throws (a missing relative import throws the loader's refusal text). */
export type ImportClosurePortV1=Readonly<{root:string;files:()=>readonly string[]}>;
/** 🚧️ The verdict of one gate run: `unchanged` when every file of the stamped closure is as it was, `passed` after a complete walk, `failed` with the bilingual text, `skipped` when the walk failed for a reason that is no missing import (the graph read stays the authority). */
export type ImportGateOutcomeV1=Readonly<{state:"unchanged"|"passed"|"failed"|"skipped";attempts:number;files?:number;importer?:string;missing?:string;text?:string;texts?:Readonly<{en:string;de:string}>}>;
/** 🎛️ Everything the gate reads: the invocation root (machine state, display), the closure port, the quiet policy, the author lookup, cancellation and a progress sink. */
export type ImportGateOptionsV1=Readonly<{root:string;closure?:ImportClosurePortV1;quiet?:Readonly<{milliseconds:number;maximumMilliseconds:number}>;heartbeatMilliseconds?:number;lastChange?:typeof lastChangeOfV1;signal?:AbortSignal;write?:(line:string)=>void;stateRoot?:string}>;

/** 🔨️ The default port: the module closure of the private executor, walked through the one resolution law of the build tool (the same walk the graph worker makes later). */
export const engineImportClosurePortV1:ImportClosurePortV1={root:defaultRoot,files:()=>nxBuildEngineClosureV1().files};

const stampOf=(path:string)=>{const row=lstatSync(path,{bigint:true,throwIfNoEntry:false});return row===undefined?"-":row.dev+":"+row.ino+":"+row.size+":"+row.mtimeNs;};
const stampFile=(root:string,closureRoot:string,stateRoot?:string)=>join(stateRoot??machinePathV1(root,".cache",...policy.stateDirectory),sha256(resolve(closureRoot)).slice(0,32)+".json");
function recallV1(file:string,closureRoot:string):boolean{
 try{const stamp=JSON.parse(readFileSync(file,"utf8"));return validateJsonSchemaSubset(schema.definitions.Stamp,stamp,schema).length===0&&stamp.root===closureRoot&&stamp.rows.length>0&&stamp.rows.every(([path,known]:[string,string])=>stampOf(join(closureRoot,path))===known);}catch{return false;}
}
function rememberV1(file:string,closureRoot:string,files:readonly string[]):void{
 const temporary=file+"."+process.pid+".tmp";
 try{mkdirSync(dirname(file),{recursive:true});writeFileSync(temporary,JSON.stringify({version:1,root:closureRoot,rows:files.map(path=>[path,stampOf(join(closureRoot,path))])}));renameSync(temporary,file);}catch{try{rmSync(temporary,{force:true});}catch{}}
}

/** 🚧️ Walks the module closure of the command implementation in seconds before the project graph is read (a missing relative import used to surface only after the graph read, which can take hours).
 * Skips the walk while every file of the last complete closure still has its recorded identity (stamp in the machine state of the original checkout). A missing import waits like the graph worker does (a peer's half-landed edit lands or the importer and the folder stay quiet), walks again when it landed, and refuses only when the replica has settled; the text names importer, import and last editor in en and de.
 * Cancellation rejects with the signal's reason.
 * @see ../../🟨️.mjs `nxBuildEngineClosureOfV1`
 * @see ../../🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🔕️quiet/🟨️.mjs
 * @see ./🧬️schema/🔣️.json */
export async function importClosureGateV1(options:ImportGateOptionsV1):Promise<ImportGateOutcomeV1>{
 const {root,signal}=options,port=options.closure??engineImportClosurePortV1,write=options.write??(()=>undefined),lastChange=options.lastChange??lastChangeOfV1;
 const quiet=options.quiet??{milliseconds:policy.quietMilliseconds,maximumMilliseconds:policy.maximumMilliseconds},heartbeat=options.heartbeatMilliseconds??policy.heartbeatMilliseconds;
 const closure=port,file=stampFile(root,closure.root,options.stateRoot);let waited=0;
 if(recallV1(file,closure.root)){write(fill(policy.texts.unchanged,{}));return {state:"unchanged",attempts:0};}
 write(fill(policy.texts.checking,{}));
 for(let attempt=1;attempt<=policy.attempts;attempt++){
  signal?.throwIfAborted();
  try{
   const files=closure.files();
   rememberV1(file,closure.root,files);
   write(fill(policy.texts.passed,{files:files.length}));
   return {state:"passed",attempts:attempt,files:files.length};
  }catch(error){
   const missing=missingImportOfV1((error as Error).message);
   if(missing===undefined)return {state:"skipped",attempts:attempt};
   const importer=implementationPathShownV1(root,missing.importer),target=implementationPathShownV1(root,missing.target);
   const arrival=await awaitMissingImportV1({missing,policy:{milliseconds:quiet.milliseconds,maximumMilliseconds:Math.max(0,quiet.maximumMilliseconds-waited)},heartbeatMilliseconds:heartbeat,...signal?{signal}:{},announce:(quietFor)=>write(fill(policy.texts.waiting,{importer,missing:target,seconds:Math.floor(quietFor/1000)}))});
   signal?.throwIfAborted();
   waited+=arrival.waited;
   if((arrival.outcome==="settled"||arrival.outcome==="exhausted")){
    const changed=lastChange(missing.importer),row=changed.author===undefined?policy.texts.failedUnattributed:policy.texts.failed,values={importer,missing:target,waited:Math.round(waited/1000),at:changed.at??"",author:changed.author??""},text=fill(row,values);
    return {state:"failed",attempts:attempt,importer,missing:target,text,texts:bilingual(row,values)};
   }
  }
 }
 return {state:"skipped",attempts:policy.attempts};
}
