import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {pathToFileURL} from "node:url";
import {readBoundedRecordV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {nativeRepoLayoutV1} from "../../../../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.FallbackPolicy.const,maximumBytes=schema.definitions.WorkerReadPolicy.const.maximumStatusBytes;
const fill=(text:string,values:Readonly<Record<string,string>>):string=>text.replace(/\{(\w+)\}/gu,(_all,key:string)=>values[key]??"");

/** 🔢️ The declared numbers of the fallback (schema `FallbackPolicy`). */
export const READY_FALLBACK_POLICY_V1=policy;

/** 🪂️ The typed fallback of the readiness role as `ready.json` carries it (schema `Fallback`). */
export type ReadyFallbackV1=Readonly<{version:1;source:"sealed";digest:string;createdMs:number;atMs:number;crashes:number;exit:number|null;reason:string;en:string;de:string}>;
/** 📦️ An intact sealed code snapshot and the entry of the sidecar module inside it. */
export type ReadySealedSnapshotV1=Readonly<{digest:string;createdMs:number;entry:string}>;
/** 🔬️ The verdict of importing the live tree: clean, or the cause line of the failure. */
export type ReadyLiveProbeV1=Readonly<{clean:boolean;reason:string}>;
/** 🧭️ What the next start of the readiness role does and why: `live` (nothing to say), `fallback` (entering the sealed snapshot), `returned` (the live tree imports again), `none` (the live tree fails and no sealed snapshot is intact). */
export type ReadyStartNoteV1="live"|"fallback"|"returned"|"none";
/** 🚦️ The pure choice of the next start. */
export type ReadyStartChoiceV1=Readonly<{source:"live"|"sealed";note:ReadyStartNoteV1}>;

/** 🧬️ The installation generation the `repo` command dispatches to (`current.json` of the native installation root), `undefined` when no installation records one.
 * @see ../🧪️tests/🧬️binary-generation/🟦️.ts */
export function installedRepoGenerationV1(home:string,environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform):string|undefined{
 try{
  const generation=JSON.parse(readFileSync(join(nativeRepoLayoutV1(platform,home,environment.LOCALAPPDATA??"").root,"current.json"),"utf8")).generation;
  return typeof generation==="string"&&/^[a-f0-9]{64}$/u.test(generation)?generation:undefined;
 }catch{return undefined;}
}

/** 🧠️ Decides the next start of the readiness role from what the supervisor saw: startup crashes in a row, how long the last child ran, whether the role already runs from a snapshot, the import probe of the live tree (when one was made) and whether an intact snapshot exists. Only a live tree that fails its own import probe after repeated startup crashes sends the role to a snapshot, and only a clean probe brings it back; a pure function.
 * @see ../🐍️.py @see ../🧪️vectors.json */
export function readyStartChoiceV1(input:Readonly<{crashes:number;ranMilliseconds:number|null;active:boolean;probe:ReadyLiveProbeV1|undefined;snapshot:boolean}>):ReadyStartChoiceV1{
 if(input.active)return input.probe?.clean===true?{source:"live",note:"returned"}:{source:"sealed",note:"live"};
 const crashed=input.crashes>=policy.crashesBeforeFallback&&input.ranMilliseconds!==null&&input.ranMilliseconds<policy.startupMilliseconds;
 if(!crashed||input.probe===undefined||input.probe.clean)return{source:"live",note:"live"};
 return input.snapshot?{source:"sealed",note:"fallback"}:{source:"live",note:"none"};
}

/** 🎯️ The cause line of a failed import from its error output: the first line that names an error, a missing export or a missing module (never a line of the source excerpt the runtime prints above it, whose identifiers merely contain the word `Error`), else the last non-empty line that is no excerpt, else the bilingual statement that nothing was said; cut to the declared length. */
export function readyFallbackReasonV1(output:string,exit:number|null):string{
 const excerpt=new RegExp(policy.excerptPattern,"u"),named=new RegExp(policy.reasonPattern,"iu"),rows=output.split(/\r?\n/u).map(row=>row.trim()).filter(row=>row.length>0&&!excerpt.test(row)),found=rows.find(row=>named.test(row))??rows.at(-1);
 return (found??fill(policy.texts.en.unknown,{exit:String(exit)})).slice(0,policy.maximumReasonCharacters);
}

/** 🗣️ The bilingual text of one note about a fallback (`fallback`, `returned` or `none`). */
export function readyFallbackTextV1(note:"fallback"|"returned"|"none",values:Readonly<{reason:string;digest:string}>):Readonly<{en:string;de:string}>{
 const say=(language:"en"|"de"):string=>fill(policy.texts[language][note],{reason:values.reason,digest:values.digest.slice(0,12)});
 return{en:say("en"),de:say("de")};
}

/** 🪂️ The record of a fallback to `snapshot` after `crashes` startup crashes ended with `exit`, for `reason`, at `atMs`. */
export function readyFallbackRecordV1(input:Readonly<{snapshot:ReadySealedSnapshotV1;atMs:number;crashes:number;exit:number|null;reason:string}>):ReadyFallbackV1{
 return{version:1,source:"sealed",digest:input.snapshot.digest,createdMs:input.snapshot.createdMs,atMs:input.atMs,crashes:input.crashes,exit:input.exit,reason:input.reason,...readyFallbackTextV1("fallback",{reason:input.reason,digest:input.snapshot.digest})};
}

/** 🧮️ Merges a patch into a readiness record: `fallback` and `generation` replace the fields, a `null` fallback removes it; the result is `undefined` when the record already says so. A pure function.
 * @see ../🐍️.py */
export function readyRecordPatchedV1(record:Readonly<Record<string,unknown>>,patch:Readonly<{fallback?:ReadyFallbackV1|null;generation?:string|null}>):Record<string,unknown>|undefined{
 const next:Record<string,unknown>={...record};
 if(patch.fallback===null)delete next.fallback;else if(patch.fallback!==undefined)next.fallback=patch.fallback;
 if(patch.generation!==undefined)next.generation=patch.generation;
 return JSON.stringify(next)===JSON.stringify(record)?undefined:next;
}

/** 📝️ Stamps the fallback and the running generation into the record `ready.json` that a role of older code writes (it knows neither field); a missing or unreadable record stays missing, `updatedMs` stays the role's own, and the write never throws.
 * @see ../../../💓️beat/📖️watch-status/🟦️.ts `publishReadyCrashV1` */
export async function stampReadyRecordV1(statusFile:string,patch:Readonly<{fallback?:ReadyFallbackV1|null;generation?:string|null}>):Promise<boolean>{
 const stage=`${statusFile}.${process.pid}.${Date.now()}.stamp.tmp`;
 try{
  const record=await readBoundedRecordV1(statusFile,maximumBytes);
  if(record===undefined)return false;
  const value=JSON.parse(record.text) as unknown;
  if(value===null||typeof value!=="object"||Array.isArray(value))return false;
  const next=readyRecordPatchedV1(value as Record<string,unknown>,patch);
  if(next===undefined)return true;
  await mkdir(dirname(statusFile),{recursive:true});
  await writeFile(stage,JSON.stringify(next),{flag:"wx"});
  await rename(stage,statusFile);
  return true;
 }catch{await rm(stage,{force:true}).catch(()=>undefined);return false;}
}

/** 📚️ The newest intact local sealed code snapshot (`<root>/.cache/f/k/<first 12 hex of the digest>`, hashed against its seal) and the entry of `live` inside it; the replica code is loaded lazily, so a torn replica tree never keeps the supervisor from running live. `undefined` when no snapshot is intact. */
export async function newestSealedSnapshotV1(root:string,live:string):Promise<ReadySealedSnapshotV1|undefined>{
 try{
  const resilience=await import("../../../../../../🤝️shared-worktree/🛡️resilience/🟦️.ts");
  for(const snapshot of await resilience.listCodeSnapshotsV1(root)){
   if(await resilience.verifyCodeSnapshotV1(snapshot.directory)!==null)continue;
   return{digest:snapshot.digest,createdMs:snapshot.createdMs,entry:join(snapshot.directory,"files",relative(root,live))};
  }
 }catch{}
 return undefined;
}

/** 🔬️ Imports the sidecar entry and the module of the readiness role in a fresh process, as the role would at its start: clean when both load, else the cause line of the failure. Bounded by the declared timeout.
 * @see ../🧪️tests/🟦️.ts */
export async function probeLiveImportV1(entry:string,role:string,environment:Readonly<Record<string,string|undefined>>=process.env,spawn:typeof Bun.spawn=Bun.spawn):Promise<ReadyLiveProbeV1>{
 const module=join(dirname(entry),role,"🟦️.ts"),script=`await import(${JSON.stringify(pathToFileURL(entry).href)});await import(${JSON.stringify(pathToFileURL(module).href)});process.exit(0);`;
 try{
  const child=spawn([process.execPath,"-e",script],{windowsHide:true,stdin:"ignore",stdout:"ignore",stderr:"pipe",env:{...environment} as Record<string,string>}),timer=setTimeout(()=>{try{child.kill("SIGKILL");}catch{}},policy.probeTimeoutMilliseconds);
  const [output,code]=await Promise.all([new Response(child.stderr as ReadableStream).text(),child.exited]);
  clearTimeout(timer);
  return code===0?{clean:true,reason:""}:{clean:false,reason:readyFallbackReasonV1(output,code)};
 }catch(error){return{clean:false,reason:readyFallbackReasonV1(String((error as Error)?.message??error),null)};}
}

/** 🔌️ The effects of a fallback controller: the intact snapshot, the import probe of the live tree and the clock. */
export type ReadyFallbackPortsV1=Readonly<{live:string;snapshot():Promise<ReadySealedSnapshotV1|undefined>;probe():Promise<ReadyLiveProbeV1>;now?():number;probeMilliseconds?:number}>;
/** ✅️ What the supervisor starts next: the entry to run, the fallback to stamp into `ready.json` (null for the live tree) and the note about the choice. */
export type ReadyStartV1=Readonly<{entry:string;fallback:ReadyFallbackV1|null;note:ReadyStartNoteV1;text?:Readonly<{en:string;de:string}>}>;

/** 🪂️ The controller of one supervisor: `start` picks the entry of the next child after the last one ended (live at first; the newest intact sealed snapshot after startup crashes whose import probe of the live tree fails; live again once a probe is clean), and `tick` probes the live tree at the declared interval while the role runs sealed and says when it imports cleanly. It never starts two probes at once.
 * @see ../🧪️tests/🟦️.ts */
export function createReadyFallbackV1(ports:ReadyFallbackPortsV1):Readonly<{start(ended:Readonly<{crashes:number;ranMilliseconds:number;exit:number|null}>|null):Promise<ReadyStartV1>;tick():Promise<boolean>;active():ReadyFallbackV1|null}>{
 const now=ports.now??Date.now,every=ports.probeMilliseconds??policy.probeMilliseconds;
 let active:ReadyFallbackV1|null=null,sealed:ReadySealedSnapshotV1|undefined,probing=false,probedMs=-Infinity,clean=false;
 const live=(note:ReadyStartNoteV1,text?:Readonly<{en:string;de:string}>):ReadyStartV1=>({entry:ports.live,fallback:null,note,...text===undefined?{}:{text}});
 return Object.freeze({
  async start(ended){
   if(active!==null){
    const probe=clean?{clean:true,reason:""}:now()-probedMs<every?{clean:false,reason:active.reason}:await ports.probe();
    clean=false;probedMs=now();
    const choice=readyStartChoiceV1({crashes:0,ranMilliseconds:null,active:true,probe,snapshot:true});
    if(choice.source==="live"){const was=active;active=null;sealed=undefined;return live("returned",readyFallbackTextV1("returned",{reason:"",digest:was.digest}));}
    return{entry:sealed!.entry,fallback:active,note:"live"};
   }
   const triggered=ended!==null&&ended.crashes>=policy.crashesBeforeFallback&&ended.ranMilliseconds<policy.startupMilliseconds;
   if(!triggered)return live("live");
   const probe=await ports.probe(),found=probe.clean?undefined:await ports.snapshot();
   const choice=readyStartChoiceV1({crashes:ended.crashes,ranMilliseconds:ended.ranMilliseconds,active:false,probe,snapshot:found!==undefined});
   if(choice.note==="none")return live("none",readyFallbackTextV1("none",{reason:probe.reason,digest:""}));
   if(choice.source==="live")return live("live");
   sealed=found!;probedMs=now();
   active=readyFallbackRecordV1({snapshot:sealed,atMs:now(),crashes:ended.crashes,exit:ended.exit,reason:probe.reason});
   return{entry:sealed.entry,fallback:active,note:"fallback",text:{en:active.en,de:active.de}};
  },
  async tick(){
   if(active===null||probing||now()-probedMs<every)return false;
   probing=true;
   try{const probe=await ports.probe();probedMs=now();clean=probe.clean;return clean;}finally{probing=false;}
  },
  active:()=>active,
 });
}
