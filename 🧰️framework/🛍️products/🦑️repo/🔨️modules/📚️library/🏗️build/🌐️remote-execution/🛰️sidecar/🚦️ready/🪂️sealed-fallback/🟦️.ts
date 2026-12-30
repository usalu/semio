import {mkdir,readdir,rename,rm,stat,writeFile} from "node:fs/promises";
import {readFileSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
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

/** 🧯️ Whether the role that runs from a sealed snapshot failed there too: its entry is gone (the snapshot was pruned under it) or it crashed at start `crashes` times in a row (counted from its entry into the snapshot) within the startup time. Such a snapshot is refused and the next intact one is tried; a pure function.
 * @see ../🐍️.py @see ../🧪️vectors.json */
export function readySealedFailedV1(input:Readonly<{crashes:number;ranMilliseconds:number|null;present:boolean}>):boolean{
 return !input.present||input.crashes>=policy.crashesBeforeFallback&&input.ranMilliseconds!==null&&input.ranMilliseconds<policy.startupMilliseconds;
}

/** 🎯️ The cause line of a failed import from its error output: the first line that names an error, a missing export or a missing module (never a line of the source excerpt the runtime prints above it, whose identifiers merely contain the word `Error`), else the last non-empty line that is no excerpt, else the bilingual statement that nothing was said; cut to the declared length. */
export function readyFallbackReasonV1(output:string,exit:number|null):string{
 const excerpt=new RegExp(policy.excerptPattern,"u"),named=new RegExp(policy.reasonPattern,"iu"),rows=output.split(/\r?\n/u).map(row=>row.trim()).filter(row=>row.length>0&&!excerpt.test(row)),found=rows.find(row=>named.test(row))??rows.at(-1);
 return (found??fill(policy.texts.en.unknown,{exit:String(exit)})).slice(0,policy.maximumReasonCharacters);
}

/** 🗣️ The bilingual text of one note about a fallback (`fallback`, `returned`, `none`, or `refused` for a snapshot that lacks `file` for the role). */
export function readyFallbackTextV1(note:"fallback"|"returned"|"none"|"refused",values:Readonly<{reason:string;digest:string;role?:string;file?:string}>):Readonly<{en:string;de:string}>{
 const say=(language:"en"|"de"):string=>fill(policy.texts[language][note],{reason:values.reason,digest:values.digest.slice(0,12),role:values.role??"ready",file:values.file??""});
 return{en:say("en"),de:say("de")};
}

/** 🪂️ The record of a fallback to `snapshot` after `crashes` startup crashes ended with `exit`, for `reason`, at `atMs`. */
export function readyFallbackRecordV1(input:Readonly<{snapshot:ReadySealedSnapshotV1;atMs:number;crashes:number;exit:number|null;reason:string;role?:string}>):ReadyFallbackV1{
 return{version:1,source:"sealed",digest:input.snapshot.digest,createdMs:input.snapshot.createdMs,atMs:input.atMs,crashes:input.crashes,exit:input.exit,reason:input.reason,...readyFallbackTextV1("fallback",{reason:input.reason,digest:input.snapshot.digest,...input.role===undefined?{}:{role:input.role}})};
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

/** 🚫️ The typed refusal of an intact snapshot that cannot run the role: `file` is the first file of the role's closure the snapshot lacks (relative to the worktree); the controller says it in both languages (`refused` of the policy texts). */
export type ReadySnapshotRefusalV1=Readonly<{digest:string;file:string}>;

/** 🔭️ How the sealed snapshots are chosen: digests to pass over (refused earlier), the module directories next to the entry that the role imports (`modules`: when given, only a snapshot whose closure of the entry and of those modules and of the files they read at run time is whole qualifies, and every other intact one is reported to `refused`), the role the texts name and the import probe a snapshot has to pass in a fresh process before the role runs from it. */
export type ReadySnapshotChoiceV1=Readonly<{skip?:ReadonlySet<string>;modules?:readonly string[];role?:string;refused?(refusal:ReadySnapshotRefusalV1):void;probe?(entry:string):Promise<ReadyLiveProbeV1>;library?():Promise<ReadySnapshotLibraryV1>}>;

/** 🧰️ The snapshot functions of the replica code that choose and verify a sealed snapshot. */
export type ReadySnapshotLibraryV1=Pick<typeof import("../../../../../../🤝️shared-worktree/🛡️resilience/🟦️.ts"),"claimCodeSnapshotV1"|"listCodeSnapshotsV1"|"verifyCodeSnapshotV1"|"snapshotRoleHolesV1">;
const libraryFile=join(import.meta.dir,"..","..","..","..","..","..","🤝️shared-worktree","🛡️resilience","🟦️.ts"),libraryPath=libraryFile.slice(libraryFile.lastIndexOf(join("🧰️framework","🛍️products")));

/** 🧰️ The snapshot functions of the live tree, or, when that module does not import (code that arrived before its schema), those of the newest of at most `snapshotCandidates` sealed snapshots that carries the module and matches its own seal; `undefined` when neither exists. The one torn file therefore never hides the snapshot that is the way around it.
 * @see ../🧪️tests/🟦️.ts */
export async function readySnapshotLibraryV1(root:string,live:()=>Promise<ReadySnapshotLibraryV1>=()=>import("../../../../../../🤝️shared-worktree/🛡️resilience/🟦️.ts")):Promise<ReadySnapshotLibraryV1|undefined>{
 try{return await live();}catch{}
 const store=join(root,".cache","f","k"),found:{directory:string;createdMs:number}[]=[];
 for(const name of await readdir(store).catch(()=>[] as string[])){
  const directory=join(store,name);
  try{
   const {createdMs}=JSON.parse(readFileSync(join(directory,"sealed.json"),"utf8")) as {createdMs?:unknown};
   if(typeof createdMs==="number"&&(await stat(join(directory,"files",libraryPath))).isFile())found.push({directory,createdMs});
  }catch{}
 }
 for(const {directory} of found.sort((a,b)=>b.createdMs-a.createdMs).slice(0,policy.snapshotCandidates))try{
  const library=await import(pathToFileURL(join(directory,"files",libraryPath)).href) as ReadySnapshotLibraryV1;
  if(await library.verifyCodeSnapshotV1(directory)===null)return library;
 }catch{}
 return undefined;
}

/** 📚️ The newest sealed local code snapshot (`<root>/.cache/f/k/<first 12 hex of the digest>`) that is intact (hashed against its seal), holds the entry of `live`, is not passed over and, when a probe is given, imports cleanly: a snapshot is a copy of a live tree and carries a torn tree (a schema older than its code, a missing export) as faithfully as it carries a good one, so only the import of the role proves that it is a place to stand; at most `snapshotCandidates` snapshots are probed. The replica code is loaded lazily, so a torn replica tree never keeps the supervisor from running live, and comes from a sealed snapshot when the live one is torn (`readySnapshotLibraryV1`). `undefined` when no snapshot qualifies. The process that asks is noted as a user of the snapshot (`claimCodeSnapshotV1`): it starts and watches the child that runs from it. */
export async function newestSealedSnapshotV1(root:string,live:string,choice:ReadySnapshotChoiceV1={}):Promise<ReadySealedSnapshotV1|undefined>{
 try{
  const resilience=await readySnapshotLibraryV1(root,choice.library);
  if(resilience===undefined)return undefined;
  let probed=0;
  for(const snapshot of await resilience.listCodeSnapshotsV1(root)){
   if(choice.skip?.has(snapshot.digest)===true||await resilience.verifyCodeSnapshotV1(snapshot.directory)!==null)continue;
   const entry=join(snapshot.directory,"files",relative(root,live));
   if(choice.modules!==undefined){
    const path=relative(root,live).split(sep).join("/"),directory=path.split("/").slice(0,-1).join("/"),holes=await resilience.snapshotRoleHolesV1(snapshot.directory,[path,...choice.modules.map(name=>`${directory}/${name}/🟦️.ts`)]);
    if(holes.length>0){choice.refused?.({digest:snapshot.digest,file:holes[0]!.target});continue;}
   }
   if(!(await stat(entry).catch(()=>undefined))?.isFile())continue;
   if(choice.probe!==undefined){
    if(probed>=policy.snapshotCandidates)break;
    probed++;
    if(!(await choice.probe(entry)).clean)continue;
   }
   await resilience.claimCodeSnapshotV1?.(root,snapshot.digest).catch(()=>{});
   return{digest:snapshot.digest,createdMs:snapshot.createdMs,entry};
  }
 }catch{}
 return undefined;
}

/** 🔬️ Imports the sidecar entry and the module of the readiness role in a fresh process, as the role would at its start: clean when both load, else the cause line of the failure. Bounded by the declared timeout.
 * @see ../🧪️tests/🟦️.ts */
export async function probeLiveImportV1(entry:string,role:string|readonly string[],environment:Readonly<Record<string,string|undefined>>=process.env,spawn:typeof Bun.spawn=Bun.spawn):Promise<ReadyLiveProbeV1>{
 const modules=(typeof role==="string"?[role]:role).map(name=>join(dirname(entry),name,"🟦️.ts")),script=`await import(${JSON.stringify(pathToFileURL(entry).href)});${modules.map(module=>`await import(${JSON.stringify(pathToFileURL(module).href)});`).join("")}process.exit(0);`;
 try{
  const child=spawn([process.execPath,"-e",script],{windowsHide:true,stdin:"ignore",stdout:"ignore",stderr:"pipe",env:{...environment} as Record<string,string>}),timer=setTimeout(()=>{try{child.kill("SIGKILL");}catch{}},policy.probeTimeoutMilliseconds);
  const [output,code]=await Promise.all([new Response(child.stderr as ReadableStream).text(),child.exited]);
  clearTimeout(timer);
  return code===0?{clean:true,reason:""}:{clean:false,reason:readyFallbackReasonV1(output,code)};
 }catch(error){return{clean:false,reason:readyFallbackReasonV1(String((error as Error)?.message??error),null)};}
}

/** 🔌️ The effects of a fallback controller: the best qualifying snapshot (never one of `skip`), the refusals of the last `snapshot` call (intact snapshots that lack a file of the role), the import probe of the live tree, whether a snapshot entry still exists, the clock and the role the texts name. */
export type ReadyFallbackPortsV1=Readonly<{live:string;snapshot(skip?:ReadonlySet<string>):Promise<ReadySealedSnapshotV1|undefined>;refusals?():readonly ReadySnapshotRefusalV1[];probe():Promise<ReadyLiveProbeV1>;present?(entry:string):boolean;now?():number;probeMilliseconds?:number;role?:string}>;
/** ✅️ What the supervisor starts next: the entry to run, the fallback to stamp into `ready.json` (null for the live tree) and the note about the choice. */
export type ReadyStartV1=Readonly<{entry:string;fallback:ReadyFallbackV1|null;note:ReadyStartNoteV1;text?:Readonly<{en:string;de:string}>}>;

/** 🪂️ The controller of one supervisor, the same for every role: `start` picks the entry of the next child after the last one ended (live at first; the newest qualifying sealed snapshot after startup crashes whose import probe of the live tree fails; live again once a probe is clean), and `tick` probes the live tree at the declared interval while the role runs sealed and says when it imports cleanly. A snapshot whose entry vanished or on which the role itself crashes at start is refused for `refusedMilliseconds` and the next qualifying one is tried, or the live tree when none is left, so a role never loops on a snapshot that does not carry it. It never starts two probes at once.
 * @see ../🧪️tests/🟦️.ts */
export function createReadyFallbackV1(ports:ReadyFallbackPortsV1):Readonly<{start(ended:Readonly<{crashes:number;ranMilliseconds:number;exit:number|null}>|null):Promise<ReadyStartV1>;tick():Promise<boolean>;active():ReadyFallbackV1|null}>{
 const now=ports.now??Date.now,every=ports.probeMilliseconds??policy.probeMilliseconds,role=ports.role??"ready";
 let active:ReadyFallbackV1|null=null,sealed:ReadySealedSnapshotV1|undefined,probing=false,probedMs=-Infinity,clean=false,entered=0;
 const refused=new Map<string,number>(),skipping=():ReadonlySet<string>=>{for(const [digest,until] of refused)if(until<=now())refused.delete(digest);return new Set(refused.keys());};
 const live=(note:ReadyStartNoteV1,text?:Readonly<{en:string;de:string}>):ReadyStartV1=>({entry:ports.live,fallback:null,note,...text===undefined?{}:{text}});
 const none=(reason:string):ReadyStartV1=>{const refused=ports.refusals?.()[0];return live("none",refused===undefined?readyFallbackTextV1("none",{reason,digest:"",role}):readyFallbackTextV1("refused",{reason,digest:refused.digest,role,file:refused.file}));};
 const enter=(snapshot:ReadySealedSnapshotV1,ended:Readonly<{crashes:number;exit:number|null}>,reason:string):ReadyStartV1=>{
  sealed=snapshot;probedMs=now();entered=ended.crashes;
  active=readyFallbackRecordV1({snapshot,atMs:now(),crashes:ended.crashes,exit:ended.exit,reason,role});
  return{entry:snapshot.entry,fallback:active,note:"fallback",text:{en:active.en,de:active.de}};
 };
 return Object.freeze({
  async start(ended){
   if(active!==null){
    const held=active,failed=readySealedFailedV1({crashes:ended===null?0:ended.crashes-entered,ranMilliseconds:ended?.ranMilliseconds??null,present:ports.present?.(sealed!.entry)??true});
    if(failed){
     refused.set(held.digest,now()+policy.refusedMilliseconds);
     const next=await ports.snapshot(skipping());
     if(next!==undefined)return enter(next,{crashes:ended?.crashes??0,exit:ended?.exit??null},held.reason);
     active=null;sealed=undefined;
     return none(held.reason);
    }
    const probe=clean?{clean:true,reason:""}:now()-probedMs<every?{clean:false,reason:active.reason}:await ports.probe();
    clean=false;probedMs=now();
    const choice=readyStartChoiceV1({crashes:0,ranMilliseconds:null,active:true,probe,snapshot:true});
    if(choice.source==="live"){const was=active;active=null;sealed=undefined;return live("returned",readyFallbackTextV1("returned",{reason:"",digest:was.digest,role}));}
    return{entry:sealed!.entry,fallback:active,note:"live"};
   }
   const triggered=ended!==null&&ended.crashes>=policy.crashesBeforeFallback&&ended.ranMilliseconds<policy.startupMilliseconds;
   if(!triggered)return live("live");
   const probe=await ports.probe(),found=probe.clean?undefined:await ports.snapshot(skipping());
   const choice=readyStartChoiceV1({crashes:ended.crashes,ranMilliseconds:ended.ranMilliseconds,active:false,probe,snapshot:found!==undefined});
   if(choice.note==="none")return none(probe.reason);
   if(choice.source==="live")return live("live");
   return enter(found!,ended,probe.reason);
  },
  async tick(){
   if(active===null||probing||now()-probedMs<every)return false;
   probing=true;
   try{const probe=await ports.probe();probedMs=now();clean=probe.clean;return clean;}finally{probing=false;}
  },
  active:()=>active,
 });
}
