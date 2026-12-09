import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import{existsSync}from"node:fs";
import{spawn}from"node:child_process";
import{fileURLToPath,pathToFileURL}from"node:url";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{canonicalJsonV1,compareCodePointsV1 as cp}from"../../🧮️fact-codec/🟨️.mjs";
import{runWholeReadV1}from"../🔁️verifier-loop/🫧️overlay-read/🟨️.mjs";

/** 📏️ The declared budget of a whole read, its fast lane and its import preflight; the schema file is the single source. */
export const READ_BUDGET_POLICY_V1=Object.freeze(structuredClone(schema.definitions.Policy.const));
/** 🗣️ The bilingual texts of the bounded read; the schema file declares the table. */
export const READ_BUDGET_MESSAGES_V1=Object.freeze(structuredClone(schema.definitions.Messages.const));
const P=READ_BUDGET_POLICY_V1,MEGABYTE=1048576,REASONS=["memory","segment","time"],FIELDS=["version","segment","reason","done","total","implementation","environment","at"],BUILD=fileURLToPath(new URL("../../../../",import.meta.url));

/** 💬️ Renders one message in the language the caller resolved; no language is assumed; a `reason` of `memory`, `segment` or `time` is rendered in the same language. */
export function renderReadBudgetMessageV1(key,fields,language){
 const table=READ_BUDGET_MESSAGES_V1[language],template=table?.[key];
 if(template===undefined)throw refuseBuildV1("invalid","graph.known-message-and-language-required",{key:String(key),language:String(language)});
 return template.replace(/\{(\w+)\}/gu,(_,name)=>name==="reason"&&REASONS.includes(fields.reason)?table["reason."+fields.reason]:String(fields[name]));
}

/** ⚖️ The verdict on a read: `time` once the whole budget is used, else `memory` while the resident megabytes exceed the budget, else `segment` once the segment is used up, else undefined (keep going). */
export function decideReadBudgetV1({policy=P,elapsedSeconds,segmentSeconds,residentMegabytes}){
 if(elapsedSeconds>=policy.maximumSeconds)return"time";
 if(residentMegabytes>policy.maximumMegabytes)return"memory";
 if(segmentSeconds>=policy.segmentSeconds)return"segment";
 return undefined;
}

const intervalOf=(run,milliseconds)=>{const timer=setInterval(run,milliseconds);timer.unref?.();return()=>clearInterval(timer);};

/** ⏱️ The meter of one segment: it samples the clock and the resident megabytes every `sampleMilliseconds` (`schedule(run, milliseconds)` answers the function that stops the sampling) and aborts `signal` with the first verdict, which stays in `verdict()`; `check()` samples once at once. */
export function createReadBudgetV1({policy=P,now=Date.now,startedAt=now(),resident=()=>process.memoryUsage().rss/MEGABYTE,schedule=intervalOf}={}){
 const controller=new AbortController(),segmentStartedAt=now();let verdict;
 const check=()=>{
  if(verdict!==undefined)return verdict;
  const at=now(),found=decideReadBudgetV1({policy,elapsedSeconds:(at-startedAt)/1000,segmentSeconds:(at-segmentStartedAt)/1000,residentMegabytes:resident()});
  if(found!==undefined){verdict=found;controller.abort(refuseBuildV1("failed","graph.read-budget-used-up",{found:String(found)}));}
  return verdict;
 };
 const stop=schedule(check,policy.sampleMilliseconds);
 return Object.freeze({signal:controller.signal,verdict:()=>verdict,check,stop});
}

/** 📌️ The progress checkpoint of a whole read beside its owner records: where the last run stopped (segment, why, owners done of total) under which implementation and environment. Owner records stay the source of truth for what is finished; the checkpoint tells a new process, in words, what it continues. `save` replaces the file whole, `load` answers the document or undefined for a missing or foreign file, `clear` removes it once a read completed. */
export function createReadCheckpointV1({fs,root,now=Date.now}){
 const path=root+"/"+P.checkpoint,count=value=>Number.isSafeInteger(value)&&value>=0;
 return Object.freeze({
  async save({segment,reason,done,total,implementation,environment=null}){
   const document={version:1,segment,reason,done,total,implementation,environment,at:now()};
   await fs.write(path,Buffer.from(canonicalJsonV1(document)));
   return Object.freeze(document);
  },
  async load(){
   const bytes=await fs.read(path);
   if(!bytes)return undefined;
   try{
    const value=JSON.parse(Buffer.from(bytes).toString("utf8"));
    if(value===null||typeof value!=="object"||Object.keys(value).sort(cp).join()!==[...FIELDS].sort(cp).join())return undefined;
    if(value.version!==1||!count(value.segment)||!count(value.done)||!count(value.total)||!count(value.at)||!REASONS.includes(value.reason)||typeof value.implementation!=="string")return undefined;
    return Object.freeze(value);
   }catch{return undefined;}
  },
  async clear(){await fs.remove(path);},
 });
}

/** 🔁️ Runs a whole read inside the budget. `run({signal, segment})` is one run of the read (the verifier loop) that ends `cancelled` when `signal` aborts. A segment that runs out of time or memory is stopped between owners, a checkpoint is written, `release()` drops the caches of the process and the read continues with the owners that do not hold yet; it ends `budget` (progress kept, a new run continues) when the whole time is used up, the segments are used up, or the memory stays above the budget after the release. A cancellation by `signal` is the caller's and ends the read as it is. A completed read clears the checkpoint. */
export async function runBoundedReadV1({run,release=async()=>undefined,resident=()=>process.memoryUsage().rss/MEGABYTE,checkpoint,policy=P,now=Date.now,signal,say,schedule,implementation="",environment=null}){
 const startedAt=now(),paused=[];
 for(let segment=1;;segment++){
  const budget=createReadBudgetV1({policy,now,startedAt,resident,schedule});
  let out;
  try{out=await run({signal:signal?AbortSignal.any([signal,budget.signal]):budget.signal,segment});}finally{budget.stop();}
  const verdict=budget.verdict(),finish=extra=>Object.freeze({...out,...extra,segments:segment,paused:Object.freeze([...paused])});
  if(out.reason==="complete"&&out.confirmed)await checkpoint?.clear();
  if(out.reason!=="cancelled"||verdict===undefined||signal?.aborted)return finish({});
  const done=Math.max(out.usable??0,out.observed??0),total=out.total??0;
  paused.push(verdict);
  await checkpoint?.save({segment,reason:verdict,done,total,implementation,environment});
  if(verdict==="time"||segment>=policy.maximumSegments)return stopped(finish,say,{reason:verdict,done,total,at:now(),startedAt,resident});
  say?.("paused",{reason:verdict,done,total,segment});
  await release();
  if(resident()>policy.maximumMegabytes)return stopped(finish,say,{reason:"memory",done,total,at:now(),startedAt,resident});
  say?.("resumed",{segment:segment+1,megabytes:Math.round(resident())});
 }
}

const stopped=(finish,say,{reason,done,total,at,startedAt,resident})=>{
 const megabytes=Math.round(resident()),seconds=Math.round((at-startedAt)/1000);
 say?.("overBudget",{reason,done,total,megabytes,seconds});
 return finish({reason:"budget",stopped:reason,confirmed:false,done,megabytes,seconds});
};

/** 🛫️ The module urls of the farm preflight that exist in this installation (a module that is not a file here is skipped, never failed). */
export const preflightModulesV1=(build=BUILD)=>P.preflight.modules.map(path=>build+path).filter(path=>existsSync(path)).map(path=>pathToFileURL(path).href);

const PROBE=`(async()=>{for(const url of JSON.parse(process.env.${P.preflight.environment})){try{await import(url);}catch(error){process.stdout.write(JSON.stringify({module:url,detail:String(error?.message??error).split("\\n")[0].slice(0,300)}));process.exit(1);}}process.exit(0);})();`;

/** 🧪️ The production probe of the preflight: one child process of this runtime imports every url in turn and exits at once, `{ok:true}` when all loaded, else the first module and the first line of its error. The child dies with `signal`. */
export function importProbeV1({execPath=process.execPath,spawnProcess=spawn,environment=process.env}={}){
 return(urls,{signal}={})=>new Promise((resolve,reject)=>{
  signal?.throwIfAborted();
  const child=spawnProcess(execPath,["-e",PROBE],{stdio:["ignore","pipe","inherit"],windowsHide:true,env:{...environment,[P.preflight.environment]:JSON.stringify(urls)}});
  let text="";
  const stop=()=>{try{child.kill();}catch{}};
  signal?.addEventListener("abort",stop,{once:true});
  child.stdout?.on("data",chunk=>{text+=chunk;});
  child.on("error",error=>{signal?.removeEventListener("abort",stop);reject(error);});
  child.on("close",code=>{
   signal?.removeEventListener("abort",stop);
   if(signal?.aborted)return reject(signal.reason);
   if(code===0)return resolve({ok:true});
   try{resolve({ok:false,...JSON.parse(text)});}catch{resolve({ok:false,module:urls[0]??"",detail:"exit status "+code});}
  });
 });
}

/** 🚦️ Loads the farm modules once before a long read: `probe(urls, {signal})` answers `{ok}` or `{ok:false, module, detail}`; a failed import refuses within `seconds` with code `GRAPH_READ_PREFLIGHT` and the text in `language`, a probe that takes longer refuses with `GRAPH_READ_PREFLIGHT_TIMEOUT`, the caller's cancellation is rethrown, and nothing is run when no module exists here. */
export async function preflightImportsV1({urls=preflightModulesV1(),probe=importProbeV1(),seconds=P.preflight.seconds,signal,language}){
 if(urls.length===0)return Object.freeze({ok:true,checked:0});
 const controller=new AbortController(),timer=setTimeout(()=>controller.abort(Object.assign(refuseBuildV1("failed","graph.preflight-timeout"),{timeout:true})),seconds*1000);
 timer.unref?.();
 const active=signal?AbortSignal.any([signal,controller.signal]):controller.signal;
 try{
  const out=await probe(urls,{signal:active});
  if(out.ok)return Object.freeze({ok:true,checked:urls.length});
  throw Object.assign(Error(renderReadBudgetMessageV1("preflightFailed",{module:out.module,detail:out.detail},language)),{code:"GRAPH_READ_PREFLIGHT",module:out.module,detail:out.detail});
 }catch(error){
  signal?.throwIfAborted();
  if(controller.signal.aborted)throw Object.assign(Error(renderReadBudgetMessageV1("preflightTimeout",{seconds},language)),{code:"GRAPH_READ_PREFLIGHT_TIMEOUT"});
  throw error;
 }finally{clearTimeout(timer);}
}

/** ⚡️ Answers a small plan from the owner records without waiting for a whole read: the closure of `roots` is read privately (no custody), the owners of that closure that hold under the newest pin are kept as they are, the facts of all of them are observed now and only the owners whose record does not hold are derived and published. Declines (`large`) when there are more roots or owners than the fast lane allows, so a whole read is never started under another name; `confirmed` says every owner of the closure holds. */
export async function serveSmallPlanV1({read,records,pins,parts,roots,implementation,by,now,signal,say,limits=P.fastLane,batch=64}){
 const decline=reason=>Object.freeze({reason,closure:Object.freeze([]),confirmed:false,published:0});
 if(roots.length>limits.maximumRoots)return decline("large");
 const scope=await read(roots,signal),owners=scope.current?.manifest?.owners??{},names=scope.names===undefined?undefined:[...scope.names];
 if(names===undefined)return decline("unknown");
 const closure=names.filter(name=>owners[name]?.kind==="project"&&!owners[name].tag).sort(cp);
 if(closure.length>limits.maximumOwners)return decline("large");
 const out=await runWholeReadV1({read,records,pins,parts,names:()=>closure,implementation,by,now,signal,say,batch,observed:scope});
 return Object.freeze({reason:out.reason,closure:Object.freeze(closure),confirmed:out.confirmed,published:out.published});
}
