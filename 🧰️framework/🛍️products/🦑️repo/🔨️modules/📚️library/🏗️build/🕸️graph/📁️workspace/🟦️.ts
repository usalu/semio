import {ROSTER_RULES_V1} from "../🧭️roster/🟨️.mjs";
import{isOpaqueSourcePathV1}from"../../📥️inputs/👻️opaque-source/🟨️.mjs";
import {selectPackageManagerV1} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/📚️catalog/🟦️.ts";
import * as observationV1 from "../../👁️observation/🟨️.mjs";
import {readInventoryRecordLeanV1,rememberInventoryRecordV1} from "../../📥️inputs/🪶️lean-inventory/🟨️.mjs";
import {createGraphPhaseClockV1,writeGraphPhaseRowV1} from "../⏱️phases/🟨️.mjs";
import {captureInferenceInventoryReferencesV1} from "../../👁️observation/📥️reuse/🟨️.mjs";
import {captureSourceInputInventoryV1,captureCargoLockInventoryV1} from "../../📥️inputs/📋️data/📥️load/🟨️.mjs";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withRepositoryBuildGraphConsumerV1} from "../../📥️inputs/💾️storage/🟨️.mjs";
import {readdir,lstat} from "node:fs/promises";
import {existsSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {checkScriptInvocation,advanceScriptInvocation,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {graphStringInternerV1} from "../../🧠️memory/🟨️.mjs";
import type {PackedRowListV1} from "../../🧠️memory/🗜️packed-rows/🟨️.mjs";
import {GRAPH_LIMITS_V1,graphDeclarationV1,exactSourceReadPolicyV1} from "../🔐️authority/🟦️.ts";
import {closureMissingSetErrorV1,readClosureLeafOfPassV1} from "../🩹️closure-repair/🟨️.mjs";
import {inventoryDirectoriesV1,expandedClosuresV1,rememberExpandedClosureV1} from "../🕊️release/🟦️.ts";


/** 📁️ Discovers real workspace authority while yielding cancellation and progress; with `vanished` a directory that disappeared meanwhile is named to it and walked as empty instead of failing the discovery. */
export async function workspaceBuildFilesV1(root:string,invocation?:ScriptInvocation,volatile:ReadonlySet<string>=new Set(),vanished?:(path:string)=>void):Promise<string[]> {
  const descends=buildWalkDescendsV1(),pending=[""],files:string[]=[],directories:string[]=[];
  let visited=0;
  while(pending.length){
    if(invocation)checkScriptInvocation(invocation);
    const batch=pending.splice(-32),listings=await Promise.all(batch.map(async directory=>{
      try{return {directory,entries:await readdir(join(root,directory),{withFileTypes:true})};}
      catch(error){if(directory&&vanished!==undefined&&["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??"")){vanished(directory);return {directory,entries:[]};}if(directory&&volatile.has(directory)&&["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return {directory,entries:[]};if(directory&&["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))throw Object.assign(Error(`Build directory removed during discovery: ${directory}`),{code:"BUILD_MEMBERSHIP_CHANGED",paths:[directory]});throw error;}
    }));
    if(invocation)checkScriptInvocation(invocation);
    for(const {directory,entries}of listings){
      directories.push(directory||".");
      for(const entry of entries){
        if(entry.isSymbolicLink())continue;
        const path=join(directory,entry.name).replaceAll("\\","/");
        if(entry.isDirectory()){if(descends(entry.name,path,directory))pending.push(path);}
        else if(entry.isFile())files.push(path);
      }
    }
    const previous=visited;visited+=batch.length;if(Math.floor(visited/GRAPH_LIMITS_V1.discoveryProgressStride)!==Math.floor(previous/GRAPH_LIMITS_V1.discoveryProgressStride)&&invocation)await advanceScriptInvocation(invocation,"build:discover","running");
  }
  files.sort();inventoryDirectoriesV1.set(files,directories.sort());if(invocation)await advanceScriptInvocation(invocation,"build:discover","complete");return files;
}


/** 🚶️ Whether the workspace walk enters a directory: not a generated, cache or dependency directory, not a build artifact directory of an extension host, not a collection directory below anything but a module member and not the composition directory. The one rule of the walk of every file inventory and of the advance of the membership frontier. */
export function buildWalkDescendsV1():(name:string,path:string,parent:string)=>boolean {
  return ROSTER_RULES_V1.descends;
}


export type PortableGraphInputTokenV1=Readonly<{key:string;digest:string;directory:"build-input-closures"|"build-lock-closures"}>;

/** 🧬️ Recognizes the exact one-field portable input token produced by the graph writer. */
export function portableGraphInputTokenV1(item:unknown):PortableGraphInputTokenV1|undefined{
    if(!item||typeof item!=="object"||Array.isArray(item))return undefined;
    const object=item as Record<string,unknown>;if(Object.keys(object).length!==1||typeof object.env!=="string")return undefined;
    const match=/^SEMIO_(SOURCE_CLOSURE|CARGO_LOCK)_([a-f0-9]{64})$/u.exec(object.env);
    return match?{key:object.env,digest:match[2]!,directory:match[1]==="SOURCE_CLOSURE"?"build-input-closures":"build-lock-closures"}:undefined;
}

/** 📋️ Collects distinct portable inventory references from admitted graph values. */
export function collectPortableGraphInputsV1(value:unknown,check:()=>void):Map<string,PortableGraphInputTokenV1>{
  const pending:unknown[]=[value],seen=new WeakSet<object>(),tokens=new Map<string,NonNullable<ReturnType<typeof portableGraphInputTokenV1>>>();let visited=0;
  while(pending.length){
    if(visited++%GRAPH_LIMITS_V1.invocationCheckStride===0)check();
    const item=pending.pop();if(!item||typeof item!=="object"||seen.has(item))continue;seen.add(item);
    const compact=portableGraphInputTokenV1(item);if(compact)tokens.set(compact.key,compact);else for(const child of Object.values(item))if(child&&typeof child==="object")pending.push(child);
  }
  return tokens;
}

/** 📌️ Protects the source inventories read by the graph result for this process. */
export async function pinPortableGraphInputsV1(entries:readonly PortableGraphInputTokenV1[]):Promise<void>{
  const pinned=entries.filter(entry=>entry.directory==="build-input-closures").map(entry=>entry.digest);
  if(pinned.length)await import("../../🗄️cas/📂️areas/🟦️.ts").then(module=>module.casPinClosuresV1(pinned)).catch(()=>undefined);
}

/** 🧺️ Expands already validated inventory values in the exact portable graph positions. */
export function expandPortableGraphInputsV1(value:unknown,expanded:ReadonlyMap<string,readonly string[]>,check:()=>void,charge?:(files:readonly string[])=>void):unknown{
    const copies=new WeakMap<object,unknown>();let visited=0;
    const transform=(item:unknown):unknown=>{
      if(visited++%GRAPH_LIMITS_V1.invocationCheckStride===0)check();
      if(!item||typeof item!=="object")return item;
      const compact=portableGraphInputTokenV1(item);if(compact){const files=expanded.get(compact.key);if(files===undefined)throw Error("Held portable graph inventory required");charge?.(files);return files;}
      if(copies.has(item))return copies.get(item);
      if(Array.isArray(item)){
        let result:unknown[]|undefined;
        for(let index=0;index<item.length;index++){const child=item[index],next=transform(child),flatten=portableGraphInputTokenV1(child)!==undefined;if(!result&&(flatten||next!==child))result=item.slice(0,index);if(result){if(flatten)for(const entry of next as unknown[])result.push(entry);else result.push(next);}}
        copies.set(item,result??item);return result??item;
      }
      let result:Record<string,unknown>|undefined;
      for(const[key,child]of Object.entries(item)){const next=transform(child);if(next!==child&&!result)result={...item};if(result)result[key]=next;}
      copies.set(item,result??item);return result??item;
    };
    return transform(value);
}

/** 📥️ Expands private input compaction into portable source declarations; every closure leaf that no longer exists drops its memo and the pass fails once, after the last leaf, with the typed `closure-missing` error (never ENOENT; each key and the projects that name it), which the generation load answers by obtaining the leaves or re-deriving those projects in one round; the closures it names are pinned in the host store while this process lives, so a collection keeps them. */
export function portableInputs(root:string,value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl):unknown|Promise<unknown> {
  captureInferenceInventoryReferencesV1(value);
  const tokens=collectPortableGraphInputsV1(value,()=>{if(invocation)checkScriptInvocation(invocation);});
  if(!tokens.size)return value;
  const expand=async()=>{
    const entries=[...tokens.values()],expanded=new Map<string,string[]>(),absent:{namespace:string;key:string;projects:readonly string[]}[]=[];
    await pinPortableGraphInputsV1(entries);
    await withRepositoryBuildGraphConsumerV1(root,control,async(store,actual)=>{
      const clock=createGraphPhaseClockV1({publish:resource=>actual.publish({resource,mode:"shared",elapsedMs:0}),write:writeGraphPhaseRowV1});
      let bytes=0,readRecords=0;const cadence=exactSourceReadPolicyV1.maximumInventoryRecordsPerYield;
      await store.recheck();checkResourceLeaseControl(actual);
      if(invocation)await advanceScriptInvocation(invocation,"build:portable-inputs","running");
      await clock.begin("expansion",entries.length);
      for(const compact of entries){
        checkScriptInvocation(invocation);checkResourceLeaseControl(actual);
        const directory=join(store.root,compact.directory);let known=expandedClosuresV1.get(root+"\0"+compact.key);
        if(known&&!existsSync(join(directory,compact.digest+".json"))){expandedClosuresV1.delete(root+"\0"+compact.key);known=undefined;}
        if(known)expanded.set(compact.key,known);
        else{
          let file:ReturnType<typeof readInventoryRecordLeanV1>|undefined;
          const named=()=>Object.entries(value&&typeof value==="object"?value as Record<string,unknown>:{}).filter(([,node])=>JSON.stringify(node).includes(compact.digest)).map(([name])=>name).slice(0,256);
          file=await readClosureLeafOfPassV1({absent,namespace:compact.directory,key:compact.digest,read:()=>readInventoryRecordLeanV1(directory,compact.digest,exactSourceReadPolicyV1.maximumClosureBytes),projects:named});
          if(file){
            if(file.sha256!==compact.digest)throw Error(`Build input closure content differs: ${compact.key}`);
            bytes+=file.byteLength;if(bytes>exactSourceReadPolicyV1.maximumSourceBytes)throw Error("Build input closure bytes exceeded");
            const list=compact.directory==="build-input-closures"?captureSourceInputInventoryV1(file.value,root).value.files.map(file=>graphStringInternerV1.share("{workspaceRoot}/"+file)):["{workspaceRoot}/Cargo.lock","{workspaceRoot}/"+captureCargoLockInventoryV1(file.value,root).value.manifest];
            expanded.set(compact.key,list);rememberExpandedClosureV1(root+"\0"+compact.key,list);
            rememberInventoryRecordV1(root,directory,compact.digest,file.stamp);
          }
        }
        if(++readRecords%cadence===0){await store.recheck();await actual.yieldContinuation();checkScriptInvocation(invocation);checkResourceLeaseControl(actual);await clock.advance("expansion",readRecords);if(invocation)await advanceScriptInvocation(invocation,"build:portable-inputs","running");}
      }
      await store.recheck();checkResourceLeaseControl(actual);await clock.advance("expansion",readRecords);await clock.end("expansion",{records:readRecords,bytes});
    });
    if(absent.length)throw closureMissingSetErrorV1(absent);
    const result=expandPortableGraphInputsV1(value,expanded,()=>{if(invocation)checkScriptInvocation(invocation);});
    if(invocation)await advanceScriptInvocation(invocation,"build:portable-inputs","complete");return result;
  };
  return expand();
}


/** 🧳️ Keeps exactly the discovered files whose presence the portable graph consumes, as declared by the build policy. */
export function buildGraphMembersV1(files:readonly string[]):string[] {
  return files.filter(graphMemberPredicateV1());
}


/** 🤔️ Whether one discovered file is a member of the build graph, as declared by the build policy. */
export function graphMemberPredicateV1():(file:string)=>boolean {
  const {basenames,suffixes,lockEcosystems}=graphDeclarationV1("../🔣️policy.json").graphMembers as {basenames:string[];suffixes:string[];lockEcosystems:string[]},names=new Set([...basenames,...lockEcosystems.flatMap(ecosystem=>selectPackageManagerV1(ecosystem).lockFileNames())]);
  return file=>names.has(file.slice(file.lastIndexOf("/")+1))||suffixes.some(suffix=>file.endsWith(suffix));
}


/** 🫥️ Reconciles remembered member files with the tree they are read from: the files that are regular files of `root` stay in `kept`, every other one (absent, retyped, a link) is named in `absent`. A snapshot holds exactly its own cut, so a member that an owner memo, a checkpoint or the admission memo of an earlier cut of the same folder still names is dropped here and never reaches the membership hash.
 * @see ../📥️load/🔁️inventory-rounds/🧪️tests/🫥️snapshot-membership */
export async function buildGraphPresentMembersV1(root:string,files:readonly string[],invocation?:ScriptInvocation):Promise<{kept:string[];absent:string[]}>{
  const kept:string[]=[],absent:string[]=[];
  for(let index=0;index<files.length;index+=64){
    if(invocation)checkScriptInvocation(invocation);
    const batch=files.slice(index,index+64),present=await Promise.all(batch.map(async file=>{try{return (await lstat(join(root,file))).isFile();}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return false;throw error;}}));
    batch.forEach((file,at)=>(present[at]?kept:absent).push(file));
  }
  return {kept,absent};
}

/** 🫥️ Witnesses missing or retyped remembered members so a live cut refuses their later return. */
export async function buildGraphWitnessedMembersV1(root:string,files:readonly string[],invocation?:ScriptInvocation):Promise<{kept:string[];absent:string[];observations:readonly unknown[]}>{
  const {kept,absent}=await buildGraphPresentMembersV1(root,files,invocation);
  const witnessed=await observationV1.captureObservedSourceInputsV1(async()=>{
    for(let index=0;index<absent.length;index+=64){
      if(invocation)checkScriptInvocation(invocation);
      for(const file of absent.slice(index,index+64)){
        try{if(observationV1.observedFs.lstatSync(join(root,file)).isFile())throw Object.assign(Error(`Build membership changed during discovery: ${file}`),{code:"BUILD_MEMBERSHIP_CHANGED",paths:[file]});}
        catch(error){if(!["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
      }
      if(index+64<absent.length)await new Promise<void>(resolve=>setTimeout(resolve,0));
    }
  },undefined,false);
  return {kept,absent,observations:witnessed.observations};
}


/** 🧾️ Identifies complete admitted physical membership, types and modes independently of implementation bytes; with `vanished` (the last attempt of a read that follows a tree no round of which stays still) a member that vanished or changed type is named to it and left out instead of failing the round; a `volatile` member or directory (root-relative, forward slashes) that kept changing is left out of the hash with everything below it. Every member that vanished or changed type is collected in one pass and named once by `paths`, so a single follow-up round answers all changes seen so far.
 * @see ../📥️load/🧪️tests/🧲️membership-follow */
export async function buildGraphMembershipV1(root:string,files:string[],invocation?:ScriptInvocation,volatile:ReadonlySet<string>=new Set(),vanished?:(path:string)=>void,reuse?:{cached:(entry:string)=>string|undefined;learn:(entry:string,record:string)=>void}):Promise<string> {
  const records:string[]=[],changed:string[]=[],within=(file:string)=>{for(let at=file.length;at>0;at=file.lastIndexOf("/",at-1))if(volatile.has(file.slice(0,at)))return true;return false;},entries=[...files.map(file=>({file,directory:false})),...(inventoryDirectoriesV1.get(files)??[]).map(file=>({file,directory:true}))].filter(({file})=>![".nxignore","nx.json"].includes(file)&&!(volatile.size>0&&within(file))).sort((a,b)=>a.file.localeCompare(b.file));
  for(let index=0;index<entries.length;index+=64){
    if(invocation)checkScriptInvocation(invocation);
    records.push(...await Promise.all(entries.slice(index,index+64).map(async({file,directory})=>{const kept=reuse?.cached(file);if(kept!==undefined)return kept;let info;try{info=await lstat(join(root,file));}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??"")){(vanished??changed.push.bind(changed))(file);return"";}throw error;}if(info.isSymbolicLink()||(directory?!info.isDirectory():!info.isFile())){(vanished??changed.push.bind(changed))(file);return"";}const record=JSON.stringify([file,info.isDirectory()?"directory":"file",info.mode]);reuse?.learn(file,record);return record;})));
  }
  if(changed.length)changed.sort((a,b)=>a.localeCompare(b));
  if(changed.length)throw Object.assign(Error(`Build membership changed during discovery: ${changed.slice(0,8).join(", ")}${changed.length>8?" (+"+(changed.length-8)+")":""}`),{code:"BUILD_MEMBERSHIP_CHANGED",paths:changed});
  return createHash("sha256").update(records.filter(record=>record!=="").join("\n")).digest("hex");
}


/** 🚪️ Admits content-aware observations through the same owned inference mechanism. */
export async function buildGraphSourceFactsHoldV1(observations:readonly unknown[]|PackedRowListV1,invocation?:ScriptInvocation,onStale?:(row:{kind:string;path:string;fact:unknown})=>void,onVerified?:(rows:number)=>void,withinRound=false,exhaustive=false,clean?:Parameters<typeof observationV1.observationsHold>[8],chunkRows?:number):Promise<boolean>{return withinRound?observationV1.observationsHoldWithinRoundV1(observations,64,invocation?.control.signal,onStale,onVerified,clean,chunkRows):observationV1.observationsHold(observations,64,new Set(),new Set(),invocation?.control.signal,onStale,onVerified,exhaustive,clean,chunkRows);}
