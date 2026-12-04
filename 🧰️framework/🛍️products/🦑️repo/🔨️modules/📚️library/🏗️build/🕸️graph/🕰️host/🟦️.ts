import "../📥️inference/🔖️stamps/🟨️.mjs";
import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import type {BuildGraphPartStubV1,BuildGraphV1} from "../📋️model/🟦️.ts";
import * as observationV1 from "../../👁️observation/🟨️.mjs";
import {encodeGenerationPinV1,generationPinOwnerV1} from "../🕰️generations/🧷️pin/🟨️.mjs";
import {isClosedOwnerRegistryInvalidationV1,settleOwnerRegistryV1,withOwnerRegistryCustodyV1} from "../📥️load/🧭️registry-follow/🟦️.ts";
import {createGraphPhaseClockV1,writeGraphPhaseRowV1} from "../⏱️phases/🟨️.mjs";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readBuildOwnerRegistryTextV1,type BuildOwnerRegistryV1} from "../🚪️admission/🟦️.ts";
import {captureBoundedSourceRevisionV1,REVISION_POLICY_V1} from "../../📥️inputs/🔏️revision/🟨️.mjs";
import registryObservation from "../🚪️admission/📇️registry/🧬️schema/🔣️.json" with{type:"json"};
import {readFileSync} from "node:fs";
import {readdir,readFile,lstat} from "node:fs/promises";
import {join,dirname,relative,isAbsolute,resolve,sep} from "node:path";
import {randomBytes,createHash} from "node:crypto";
import {checkScriptInvocation,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {acquireQueuedResourceLease,acquireResourceLease} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {buildGraphWriterResourceV1} from "../../📥️inputs/💾️storage/🔒️writer/🟨️.mjs";
import {withRepositoryCacheStoreV1,type RepositoryCacheStoreV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {GENERATION_POLICY_V1,carriedStagesV1,createFrontierV1,diffFrontiersV1,frontierHoldsV1,stableDirectoriesV1,canonicalJsonV1 as canonicalGenerationJsonV1} from "../🕰️generations/🟨️.mjs";
import {advanceFrontierV1} from "../🕰️generations/🌿️frontier-walk/🟨️.mjs";
import {importProbeV1} from "../🕰️generations/🧾️owner-records/🛡️bounded-read/🟨️.mjs";
import {attachToBuilderV1,renderCustodyMessageV1,type SliceClaimV1} from "../🕰️generations/🔐️custody/🟨️.mjs";
import {markBuildCapacityPhaseV1,upgradeBuildCapacityBeforeRebuildV1} from "../../🌡️host-capacity/🚏️marks/🟦️.ts";
import {renderGenerationMessageV1,renderWholeReadProgressV1,survivingStubsV1} from "../🕰️generations/🔌️load/🟨️.mjs";
import {environmentRowHoldsV1} from "../🕰️generations/🌍️environment/🟨️.mjs";
import {createDirectoryStampsV1} from "../🕰️generations/🗂️directory-stamps/🟨️.mjs";
import {createEpochDoubtV1} from "../🕰️generations/🔎️doubt/🟨️.mjs";
import type {EnvironmentStoredPartsV1} from "../🕰️generations/🧵️edge-reads/🟨️.mjs";

type PublishedGenerationV1<T>=Readonly<{available():Promise<boolean>;restore():Promise<T|undefined>}>;
import {graphStringInternerV1,createMemoryPortsV1} from "../../🧠️memory/🟨️.mjs";
import {journalGraphSeamsV1} from "../../🏡️resident/🕰️graph-hooks/🔌️host/🟨️.mjs";
import {profileMarkV1,profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import {directJournalPortV1,installFingerprintV1,journalCursorStoreV1,renderJournalNoticeV1} from "../../🏡️resident/🕰️graph-hooks/📖️direct/🟦️.ts";
import {graphCursorTextV1,graphJournalPortV1} from "../../🪪️graph-state/📍️cursor/🟦️.ts";
import {requireCurrentFormatStampsV1} from "../../🧷️format-stamps/🟨️.mjs";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {CATALOG_LANGUAGES_V1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {pendingCrateManifestV1,buildGraphGenerationIdentityV1} from "../🏷️retention/🟦️.ts";
import {fleetOriginsV1,remoteGenerationExchangeV1,workspaceClosurePortV1} from "../🕰️generations/🌐️remote-exchange/🟦️.ts";
import {wholeReadGateOfHostV1} from "../🕰️generations/🤝️whole-gate/🟦️.ts";
import {renderFleetMessageV1,type FleetExchangeV1} from "../🕰️generations/🧾️owner-records/🛰️fleet-exchange/🟨️.mjs";
import {indexTextRewriterV1} from "../🕰️generations/🌐️remote-exchange/🧳️portable/🟦️.ts";
import {remoteOwnerExchangeV1} from "../🕰️generations/🧾️owner-records/🛰️fleet-exchange/🔌️remote/🟦️.ts";
import {buildWalkDescendsV1,graphMemberPredicateV1,workspaceBuildFilesV1,buildGraphMembersV1,collectPortableGraphInputsV1,portableInputs} from "../📁️workspace/🟦️.ts";
import {inventoryDirectoriesV1,releaseWaveStateV1} from "../🕊️release/🟦️.ts";
import {sliceChangesOfFrontierV1} from "../🧭️slice-inventory/🟦️.ts";
import {nodeSlicePortsV1} from "../🧭️slice-inventory/🔌️node/🟦️.ts";
import {graphDeclarationV1,graphFormatStampsV1,loadedGraphImplementationRowsV1,GRAPH_LIMITS_V1} from "../🔐️authority/🟦️.ts";
import {setupSharesV1,type GenerationPrefetchRequestV1,builderIdleV1,builderLookV1,wholeBuildBusyV1,previousEnvironmentOwnersV1,prefetchStaleGenerationV1,fleetReadStaleGenerationV1,offerFreshPriorityV1,noteOfferedV1,prefetchBuildGraphProjectsV1,inferRunV1,type OwnerHooksV1} from "../🤝️prefetch/🟦️.ts";
import {closeProjectFarmsV1} from "../📥️inference/📦️project-nodes/🏊️project-farm/🟨️.mjs";
import {withGenerationCustodyV1,withGenerationOverlayV1,generationFilesV1} from "../🛑️custody/🟦️.ts";
import {discoverBuildGraphPartV1} from "../🧭️discovery/🟦️.ts";
import {readBuildGraphLeanV1,readBuildGraphV1} from "../📜️contract/🟦️.ts";
import {recordSealedGenerationPinV1} from "../📍️pin/🟦️.ts";
import {announceGraphWaveV1} from "../📈️wave-row/🟨️.mjs";
import {settleWaveMemoryV1} from "../../🧠️memory/🦶️footprint/🟨️.mjs";
import {registerRetainedCollectionsV1,reportRetainedGraphMemoryV1,settleGraphMemoryV1} from "../../🧠️memory/🧽️settle/🟨️.mjs";
import {leanSliceV1} from "../../🧠️memory/🪜️plan-stage/🟨️.mjs";


/** 🪶️ The fact kinds a generation row is checked with from the file system alone (stamps, hashes, listings, existence): they never need the installed parsers, so a stale one answers before the parser material is imported and installed. */
export const PARSER_FREE_HOLD_KINDS_V1:ReadonlySet<string>=new Set(["file","exists","fileExists","directoryExists","lstat","readdir","readdirNames"]);
/** 🔀️ Splits rows into those answered without the parsers and those that need them; the order inside each part is kept. */
export function splitHoldRowsV1<T extends{kind:string}>(rows:readonly T[]):{free:T[];parsed:T[]}{const free:T[]=[],parsed:T[]=[];for(const row of rows)(PARSER_FREE_HOLD_KINDS_V1.has(row.kind)?free:parsed).push(row);return{free,parsed};}

import{preflightGraphGenerationV1}from"../🚦️current/🛂️preflight/🟦️.ts";
export{preflightGraphGenerationV1}from"../🚦️current/🛂️preflight/🟦️.ts";

/** 🪪️ Checks that this host recognizes the on-disk generation format. */
export function assertGraphGenerationFormatV1(){requireCurrentFormatStampsV1(graphFormatStampsV1,"graph generation","refuse");}

/** 🧬️ Reads the classified implementation facts shared by the retained and native readers. */
export async function readGraphImplementationRowsV1(root:string){const producer=await import("../📥️inference/🟨️.mjs");await producer.libraryBootstrap;const rows:{kind:"digest";path:string;fact:{sha256:string;size:number;mtimeMs:number}}[]=[];for(const row of [...loadedGraphImplementationRowsV1,...producer.loadedImplementationRowsV1]){const inside=relative(root,row.path);if(inside===""||inside.startsWith("..")||isAbsolute(inside))continue;rows.push({...row,path:inside.split(sep).join("/")});}return producer.classifyImplementationRowsV1(rows);}

/** 📣️ Writes the localized notice from a current generation read. */
export function sayGraphGenerationV1(key:string,fields:Readonly<Record<string,string|number>>){process.stderr.write(renderGenerationMessageV1(key as never,fields,resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language)+"\n");}

/** 🕰️ Binds the repository to the graph generation load: shared reader custody, the builder custody, the bounded facts lease, fact checks that understand environment rows, the membership frontier and the partial inference. */
export function generationHostV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,registry:BuildOwnerRegistryV1,compact=false,scope?:string){
  const registryDigest=createHash("sha256").update(JSON.stringify(registry)).digest("hex"),state={files:[] as string[],stable:new Set<string>(),carry:false},leaseDirectory=machinePathV1(root,".cache/b/l/m/data");
  const namedInputs=graphDeclarationV1("../🔣️policy.json").namedInputs;
  const assemblyAuthority={namedInputs,
    references:(projects:unknown)=>Array.from(collectPortableGraphInputsV1(projects,()=>checkScriptInvocation(invocation)).values(),
      ({directory,digest})=>({namespace:directory,digest})),
    registry:()=>{
      checkScriptInvocation(invocation);
      const rule=registryObservation.definitions.Policy.const;
      try{
        const source=captureBoundedSourceRevisionV1(join(root,rule.file),Math.min(rule.maximumBytes,REVISION_POLICY_V1.maximumTextBytes),true);
        if(source.text!==null&&createHash("sha256").update(JSON.stringify(readBuildOwnerRegistryTextV1(source.text))).digest("hex")===registryDigest)
          return{registry:registryDigest,registrySource:source.sha256};
      }catch{checkScriptInvocation(invocation);}
    }
  };
  const read=async(path:string)=>{try{return await readFile(join(root,path),"utf8");}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return undefined;throw error;}};
  const statFile=async(path:string)=>{try{const status=await lstat(join(root,path));return status.isFile()?{size:status.size,mtimeMs:status.mtimeMs}:undefined;}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return undefined;throw error;}};
  const scan={on:false,done:0,total:0,tick:undefined as undefined|((done:number)=>void)};
  const statEntry=async(path:string)=>{try{const status=await lstat(join(root,path));if(scan.on)scan.tick?.(++scan.done);return {directory:status.isDirectory(),file:status.isFile(),mtimeMs:status.mtimeMs,ino:status.ino,mode:status.mode};}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return undefined;throw error;}};
  const listEntry=async(directory:string)=>{try{return(await readdir(join(root,directory),{withFileTypes:true})).map(entry=>({name:entry.name,kind:(entry.isSymbolicLink()?"other":entry.isDirectory()?"directory":entry.isFile()?"file":"other") as "directory"|"file"|"other"}));}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return undefined;throw error;}};
  let analyses:Promise<void>|undefined;
  const analysesPrepared=():Promise<void>=>analyses??=import("../📥️inference/🟨️.mjs").then(async producer=>{await producer.libraryBootstrap;producer.prepareSourceAnalysesV1();});
  let deriver:Promise<(row:{kind:string;path:string;fact:unknown},signal?:AbortSignal,pass?:object)=>Promise<{fact:unknown;rows:readonly {kind:string;path:string;fact:unknown}[]}>>|undefined;
  const deriveAgain=async(row:{kind:string;path:string;fact:unknown},signal?:AbortSignal,pass?:object)=>{deriver??=import("../📥️inference/🟨️.mjs").then(async producer=>{await producer.libraryBootstrap;producer.prepareSourceAnalysesV1();return producer.openGenerationDeriverV1({workspaceRoot:root,registry});});return(await deriver)(row,signal,pass) as never;};
  const holdsByStat=async(rows:readonly {kind:string;path:string;fact:any}[],signal?:AbortSignal):Promise<boolean>=>{
    const plain:typeof rows[number][]=[],own:typeof rows[number][]=[];for(const row of rows){if(row.kind==="closure")continue;(row.kind==="digest"||row.kind==="field"&&row.fact?.extract!==undefined?own:plain).push(row);}
    for(let at=0;at<own.length;at+=64){signal?.throwIfAborted();if(!(await Promise.all(own.slice(at,at+64).map(row=>environmentRowHoldsV1(row as never,{read,stat:statFile})))).every(Boolean))return false;}
    if(plain.length===0)return true;
    const{free,parsed}=splitHoldRowsV1(plain);
    if(free.length>0&&!await observationV1.observationsHold(free,64,state.stable,true,signal))return false;
    if(parsed.length===0)return true;
    await analysesPrepared();
    return observationV1.observationsHold(parsed,64,state.stable,true,signal);
  };
  const lease=(control:ResourceLeaseControl)=>({async exclusive<T>(resource:string,body:()=>Promise<T>,options:{signal?:AbortSignal;timeoutMs?:number}={}):Promise<T>{
    const held=await acquireQueuedResourceLease({directory:leaseDirectory,resource,mode:"exclusive",owner:randomBytes(16).toString("base64url"),control,signal:options.signal??control.signal,...(options.timeoutMs!==undefined?{timeoutMs:options.timeoutMs}:{})});
    try{return await body();}finally{held.release();}
  }});
  const membershipOfClosure=async(previous:{manifest:{membership:string};frontier:any},roots:readonly string[],signal?:AbortSignal)=>{
    const descends=buildWalkDescendsV1(),answer=await sliceChangesOfFrontierV1({...nodeSlicePortsV1(root,{descends:(name,path,parent)=>descends(name,path,parent==="."?"":parent),member:graphMemberPredicateV1(),signal}),signal},previous.frontier,roots);
    state.files=previous.frontier.members.map((row:[string,number])=>row[0]);
    const changes=await Promise.all(answer.changes.map(async change=>({...change,...(!change.directory&&["📋️project.json","Cargo.toml"].includes(change.path.slice(change.path.lastIndexOf("/")+1))?{config:true}:{}),...(!change.directory&&await pendingCrateManifestV1(registry,change.path,read)?{pending:true}:{})})));
    return {digest:previous.manifest.membership,frontier:previous.frontier,changes,partial:true as const};
  };
  const membershipByStat=async(previous:{manifest:{membership:string};frontier:any}|undefined,signal?:AbortSignal,closure?:{readonly roots:readonly string[]})=>{
    if(previous?.frontier&&closure!==undefined)return membershipOfClosure(previous,closure.roots,signal);
    if(previous&&await frontierHoldsV1(previous.frontier,statEntry,{signal})){state.files=previous.frontier.members.map((row:[string,number])=>row[0]);return {digest:previous.manifest.membership,frontier:previous.frontier,changes:[]};}
    const config=(path:string)=>["📋️project.json","Cargo.toml"].includes(path.slice(path.lastIndexOf("/")+1));
    const classified=async(changes:ReturnType<typeof diffFrontiersV1>)=>Promise.all(changes.map(async change=>({...change,...(!change.directory&&config(change.path)?{config:true}:{}),...(!change.directory&&await pendingCrateManifestV1(registry,change.path,read)?{pending:true}:{})})));
    if(previous?.frontier){
      const capturedAt=Date.now(),descends=buildWalkDescendsV1(),advanced=await advanceFrontierV1({frontier:previous.frontier,stat:statEntry,list:listEntry,descend:(name,path,parent)=>descends(name,path,parent==="."?"":parent),member:graphMemberPredicateV1(),signal});
      if(advanced&&!("unchanged"in advanced)){
        const frontier=createFrontierV1({directories:advanced.directories,members:advanced.members,capturedAt}),digest=createHash("sha256").update(canonicalGenerationJsonV1(frontier.members)).digest("hex");
        state.files=frontier.members.map((row:[string,number])=>row[0]);
        return {digest,frontier,changes:await classified(diffFrontiersV1(previous.frontier,frontier))};
      }
    }
    const capturedAt=Date.now(),all=await workspaceBuildFilesV1(root,invocation),members=buildGraphMembersV1(all),directoryPaths=inventoryDirectoriesV1.get(all)??[];
    const stamp=async<T>(paths:readonly string[],row:(path:string,status:NonNullable<Awaited<ReturnType<typeof statEntry>>>)=>T):Promise<T[]>=>{
      const out:T[]=new Array(paths.length);let next=0;
      await Promise.all(Array.from({length:Math.min(64,paths.length)},async()=>{while(next<paths.length){const at=next++;checkScriptInvocation(invocation);const status=await statEntry(paths[at]!);if(!status)throw Object.assign(Error(`Build member removed during discovery: ${paths[at]}`),{code:"BUILD_MEMBERSHIP_CHANGED",paths:[paths[at]]});out[at]=row(paths[at]!,status);}}));
      return out;
    };
    const directories=await stamp(directoryPaths,(path,status)=>[path,status.mtimeMs,status.ino] as [string,number,number]),stamped=await stamp(members,(path,status)=>[path,status.mode] as [string,number]);
    const frontier=createFrontierV1({directories,members:stamped,capturedAt}),digest=createHash("sha256").update(canonicalGenerationJsonV1(frontier.members)).digest("hex");
    state.files=members;
    return {digest,frontier,changes:previous?await classified(diffFrontiersV1(previous.frontier,frontier)):[]};
  };
  let clockOf:undefined|{begin(phase:string,total:number):unknown;advance(phase:string,done:number):unknown;end(phase:string):unknown};
  const membershipScanned=async(previous:Parameters<typeof membershipByStat>[0],signal?:AbortSignal,closure?:{readonly roots:readonly string[]})=>{
    const clock=clockOf,total=previous?.frontier?previous.frontier.directories.length+previous.frontier.members.length:0;
    if(!clock||total===0||closure!==undefined)return membershipByStat(previous,signal,closure);
    scan.done=0;scan.total=total;scan.on=true;scan.tick=done=>{void Promise.resolve(clock.advance("membership",Math.min(done,total))).catch(()=>undefined);};
    try{await clock.begin("membership",total);}catch{scan.on=false;scan.tick=undefined;return membershipByStat(previous,signal);}
    try{return await membershipByStat(previous,signal);}finally{scan.on=false;scan.tick=undefined;await clock.end("membership");}
  };
  const walkDescends=buildWalkDescendsV1(),notifyJournal=(notice:Parameters<typeof renderJournalNoticeV1>[0])=>{process.stderr.write(renderJournalNoticeV1(notice,resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language)+"\n");};
  const cursorSay=(reason:string)=>{const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language as "en"|"de";process.stderr.write(graphCursorTextV1("manifestUnusable",language,{reason:graphCursorTextV1(reason as never,language,{count:0})})+"\n");};
  const journalPort=graphJournalPortV1(root,()=>directJournalPortV1(root),cursorSay),cursorStore=journalCursorStoreV1(root);
  const seams=journalGraphSeamsV1({root,journal:journalPort,store:cursorStore,ports:{list:listEntry,stat:statEntry,descend:(name:string,path:string,parent:string)=>walkDescends(name,path,parent==="."?"":parent),member:graphMemberPredicateV1()},digest:members=>createHash("sha256").update(canonicalGenerationJsonV1(members)).digest("hex"),membership:membershipScanned,holds:holdsByStat,classify:changes=>Promise.all(changes.map(async change=>({...change,...(!change.directory&&await pendingCrateManifestV1(registry,change.path,read)?{pending:true}:{})}))),adopt:(files:string[])=>{state.files=files;},install:async()=>installFingerprintV1(root),notify:notifyJournal}),holds=seams.holds;
  /** 🔎️ Which fact rows need the precise check: the journal's dirty set decides when it vouches, else the directory stamps and the file stamps do (a stat per distinct directory and file, never a call per row); after the check the stamps of the directories whose rows all held are kept for the next pass. */
  const factDoubt=(store:RepositoryCacheStoreV1)=>{
    const epoch=createEpochDoubtV1({stamps:createDirectoryStampsV1({file:join(store.root,GENERATION_POLICY_V1.directoryStampsFile)})});let epochUsed=false;
    type Context={signal?:AbortSignal;progress?:(event:unknown)=>Promise<void>};
    type StampRows={rows:readonly unknown[];index?:{rows:readonly unknown[];rowKindOf?(id:number):string|undefined};signal?:AbortSignal};
    const vouched=async(journal:Uint8Array|undefined,row:(at:number)=>unknown,count:number,context:Context)=>{
      if(!journal){epochUsed=true;return epoch.classify(Array.from({length:count},(_,at)=>row(at)) as never,context);}
      const unseen:number[]=[];for(let at=0;at<journal.length;at++)if(journal[at]===2)unseen.push(at);
      if(unseen.length===0)return journal;
      epochUsed=true;const verdict=await epoch.classify(unseen.map(at=>row(at)) as never,context);
      for(let at=0;at<unseen.length;at++)journal[unseen[at]!]=verdict[at]?1:0;
      return journal;
    };
    return {
      classify:(rows:readonly unknown[],context:Context)=>vouched(seams.doubtful(rows as never),at=>rows[at],rows.length,context),
      classifyIds:(index:{rows:readonly unknown[]},ids:readonly number[],context:Context)=>vouched(seams.doubtfulIds(index as never,ids),at=>index.rows[ids[at]!],ids.length,context),
      settled:async(input:StampRows&{ids:readonly number[];stale:ReadonlySet<number>})=>{if(epochUsed)await profilePhaseV1("graph.host.stamps",()=>epoch.settled(input as never));journalPort.manifest.flushVerdicts();},
      published:async(input:StampRows&{observedAt:number})=>epoch.published(input as never)
    };
  };
  const membership=async(previous:Parameters<typeof seams.membership>[0],signal?:AbortSignal,closure?:{readonly roots:readonly string[]})=>{
    const live=await profilePhaseV1("graph.host.membership",()=>seams.membership(previous,signal,closure));
    state.stable=previous?.frontier?new Set([...stableDirectoriesV1(previous.frontier,live.frontier)].map(path=>join(root,...path.split("/")))):new Set();
    observationV1.useStableDirectoriesV1(state.stable);
    return live;
  };
  const wholeGate=wholeReadGateOfHostV1({root,language:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language as "en"|"de",say:line=>{process.stderr.write(line+"\n");},origin:fleetOriginsV1(root).self});
  const ownerExchanges=new Map<string,FleetExchangeV1|undefined>(),ownerExchange=(options:{root:string;fs:Parameters<typeof remoteOwnerExchangeV1>[0]["fs"]})=>{
    if(!ownerExchanges.has(options.root))ownerExchanges.set(options.root,remoteOwnerExchangeV1({environment:process.env,workspace:root,root:options.root,fs:options.fs,say:(key,fields)=>{process.stderr.write(renderFleetMessageV1(key,fields,resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language as "en"|"de")+"\n");}}));
    return ownerExchanges.get(options.root);
  };
  const closurePort=workspaceClosurePortV1(root);
  const exchange=remoteGenerationExchangeV1({environment:process.env,workspace:root,closures:closurePort,identity:async()=>buildGraphGenerationIdentityV1(registry),...scope===undefined?{}:{scope},cursors:{
    snapshotFor:async generation=>{const entry=cursorStore.get("g"+generation);if(!entry||entry.carry)return undefined;const bytes=await journalPort.manifest.store.bytes(entry.instance);return bytes?{instance:entry.instance,bytes}:undefined;},
    install:async(generation,snapshot)=>{await journalPort.manifest.store.putBytes(snapshot.instance,snapshot.bytes);cursorStore.set("g"+generation,{instance:snapshot.instance,seq:0});},
    distance:async snapshot=>{await journalPort.manifest.store.putBytes(snapshot.instance,snapshot.bytes);const since=await journalPort.manifest.since({instance:snapshot.instance,seq:0});return since.complete?since.rows.length:undefined;}
  }});
  const obtainClosure=async(namespace:"build-input-closures"|"build-lock-closures",key:string,signal=invocation.control.signal)=>{
    if(!closurePort)return "missing" as const;
    const {obtainClosureLeafV1}=await import("../🩹️closure-repair/🟨️.mjs"),verify=closurePort.verify;
    return obtainClosureLeafV1({directory:closurePort.directory,namespace,key,fetch:exchange?(space,name,active)=>exchange.leaf({namespace:space,key:name,signal:active}):undefined,put:closurePort.put,verify:verify?async(space,name)=>await verify(space,name,signal)===true:undefined,signal});
  };
  const release=async(options?:{more?:boolean})=>{observationV1.releaseInferenceMemoryV1();(await import("../../📥️inputs/🟨️.mjs")).releaseInputMemoryV1();(await import("../📥️inference/🧭️script-inputs/♨️reuse/🟨️.mjs")).sharedSourceFilesV1.clear();(await import("../📥️inference/🧭️script-inputs/🟨️.mjs")).forgetRoundVerdictsV1();if(!state.carry&&options?.more!==true){(await import("../📥️inference/🧭️script-inputs/🟨️.mjs")).resetClosureEntriesV1();setupSharesV1.delete(invocation);}graphStringInternerV1.clear();createMemoryPortsV1().collect();if(options?.more===true)(await import("../../🧠️memory/🧽️settle/🟨️.mjs")).reportRetainedGraphMemoryV1();};
  const prepareRebuild=async<T>(published?:PublishedGenerationV1<T>):Promise<{release?:()=>void;restored?:T}>=>{
    for(;;){
      let available=false;
      const release=await upgradeBuildCapacityBeforeRebuildV1(process.env,phaseControl,published===undefined?undefined:async()=>available=await published.available());
      if(!available||published===undefined)return{release};
      const restored=await published.restore();if(restored!==undefined)return{restored};
    }
  };
  return {
    ...exchange?{exchange}:{},
    ownerExchange,
    neutralText:indexTextRewriterV1(root,"neutralize"),
    ...exchange&&wholeGate?{wholeGate}:{},
    workspaceRoot:root,separator:sep,language:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,namedInputs,registryDigest,assemblyAuthority:compact?undefined:assemblyAuthority,signal:invocation.control.signal,verbose:process.env.SEMIO_GRAPH_PHASES==="1"||process.env.SEMIO_BUILD_PROFILE_INPUTS==="1",
    async wholeReadProgress(){const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language as "en"|"de",{collectFleetFactsV1,readFleetLeasesV1}=await import("../../🚢️fleet-status/📥️readers/🟦️.ts"),{summarizeFleetV1}=await import("../../🚢️fleet-status/🟦️.ts"),idle=async()=>({}),facts=await collectFleetFactsV1({root,environment:process.env,language,now:Date.now},{leases:readFleetLeasesV1,capacity:idle,bazel:idle,storage:idle,sealed:idle,generation:idle,scheduler:idle,fleet:idle,workers:idle,cas:idle,offload:idle,memory:idle},5000);return renderWholeReadProgressV1(summarizeFleetV1(facts,language).queues.graph.builder,language);},
    async externalDependencies(){const{nxBuildEngineInputsV1}=await import("../../../🟨️.mjs");return["generic","native"].flatMap(family=>nxBuildEngineInputsV1(family as "generic"|"native").flatMap(row=>(row as {externalDependencies?:readonly string[]}).externalDependencies??[]));},
    importProbe:importProbeV1(),
    preflight:()=>preflightGraphGenerationV1(root),
    async identity(){assertGraphGenerationFormatV1();return buildGraphGenerationIdentityV1(registry);},
    implementationRows:()=>readGraphImplementationRowsV1(root),
    release,
    prepareWholeRebuild:prepareRebuild,
    releaseCutoff:async()=>{observationV1.releaseInferenceMemoryV1();graphStringInternerV1.clear();createMemoryPortsV1().collect();if(leanSliceV1({residentMegabytes:process.memoryUsage().rss/1048576}).lean)await settleGraphMemoryV1({force:true,report:()=>undefined});},
    carryClosures:(on:boolean)=>{state.carry=on;},
    builderIdle:(request:GenerationPrefetchRequestV1)=>builderIdleV1({root,invocation,phaseControl,request}),
    wholeBusy:()=>wholeBuildBusyV1({root,invocation,phaseControl}),
    withOverlay:async<T>(build:(store:RepositoryCacheStoreV1,control:ResourceLeaseControl)=>Promise<T>)=>{
      let releaseCapacity:(()=>void)|undefined;
      try{
        const prepared=await profilePhaseV1("graph.host.capacity",()=>prepareRebuild());releaseCapacity=prepared.release;
        await markBuildCapacityPhaseV1("rebuild");
        return await withOwnerRegistryCustodyV1<T>(phaseControl.signal,contain=>profilePhaseV1("graph.host.overlay",()=>withGenerationOverlayV1(root,invocation,phaseControl,(store,control)=>contain(()=>build(store,control)))));
      }catch(error){if(isClosedOwnerRegistryInvalidationV1(error))await release();throw error;}
      finally{try{releaseCapacity?.();}finally{await markBuildCapacityPhaseV1("plan");}}
    },
    attach:<T>(request:GenerationPrefetchRequestV1,recheck:()=>Promise<T|undefined>)=>attachToBuilderV1<T>({look:()=>builderLookV1({root,invocation,phaseControl,request}),recheck,say:(key,fields)=>{process.stderr.write(renderCustodyMessageV1(key,fields,resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language as "en"|"de")+"\n");},signal:invocation.control.signal}),
    settleRegistry:<T>(attempt:()=>Promise<T>)=>settleOwnerRegistryV1(root,()=>attempt(),{aborted:()=>phaseControl.signal.aborted,say:line=>{process.stderr.write(line);}}),
    withShared:<T>(body:(store:RepositoryCacheStoreV1,control:ResourceLeaseControl)=>Promise<T>)=>withOwnerRegistryCustodyV1<T>(phaseControl.signal,contain=>withRepositoryCacheStoreV1(root,"graph",invocation,phaseControl,async(store,control)=>{await store.recheck();checkResourceLeaseControl(control);return contain(()=>body(store,control));})),
    withBuilder:async<T>(build:(store:RepositoryCacheStoreV1,control:ResourceLeaseControl,claim:SliceClaimV1)=>Promise<T>,request?:{readonly dirty:readonly string[];readonly structural:boolean},peerWait?:(blocked:boolean)=>void,purpose:"build"|"restore"="build",published?:PublishedGenerationV1<T>,funded?:true)=>{
      const rebuilding=purpose==="build";
      const body=async(store:RepositoryCacheStoreV1,control:ResourceLeaseControl,claim:SliceClaimV1)=>{if(rebuilding)await markBuildCapacityPhaseV1("rebuild");return build(store,control,claim);};
      let image:string|undefined;
      let result:T,releaseCapacity:(()=>void)|undefined;
      try{
        if(rebuilding&&!funded){const prepared=await profilePhaseV1("graph.host.capacity",()=>prepareRebuild(published));releaseCapacity=prepared.release;if(prepared.restored!==undefined)return prepared.restored;}
        result=await withOwnerRegistryCustodyV1<T>(phaseControl.signal,contain=>profilePhaseV1("graph.host.custody",()=>withGenerationCustodyV1(root,invocation,phaseControl,request,(store,control,claim)=>{image=store.root;profileMarkV1("graph.host.custody-held");return contain(()=>body(store,control,claim));},peerWait)));
      }catch(error){if(isClosedOwnerRegistryInvalidationV1(error))await release();else if(typeof error==="object"&&error!==null&&"code" in error&&error.code==="SEMIO_STALE_IMPLEMENTATION")await release().catch(()=>undefined);throw error;}
      finally{try{releaseCapacity?.();}finally{if(rebuilding)await markBuildCapacityPhaseV1("plan");}}
      if(rebuilding&&image!==undefined)await sweepSupersededBlocksV1(root,image,invocation,phaseControl,(key,fields)=>process.stderr.write(renderGenerationMessageV1(key as never,fields,resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language)+"\n"));
      return result;
    },
    storeOptions:(store:RepositoryCacheStoreV1,control:ResourceLeaseControl)=>({root:join(store.root,"generations"),fs:generationFilesV1(store),lease:lease(control),holds,doubt:factDoubt(store),derive:deriveAgain,resources:{facts:"repository-graph-facts:"+resolve(root)}}),
    membership,
    planUnchanged:async(live:{frontier:any})=>await seams.unchanged(live)&&await frontierHoldsV1(live.frontier,statEntry,{}),
    prime:async(signal:AbortSignal|undefined)=>{
      signal?.throwIfAborted();
      const {preflightToolClosuresInChildV1}=await import("../📥️inference/🧭️script-inputs/🪆️heavy-questions/🟨️.mjs");
      await preflightToolClosuresInChildV1({workspaceRoot:root,signal});
      signal?.throwIfAborted();
    },
    discoverPart:async(spec:{cold:boolean;owners:string[];ahead?:readonly string[];discover:string[];removed:string[];changed?:string[];previousEnv:string|null;previousParts?:EnvironmentStoredPartsV1;edgeStale?:readonly string[];stubs:Record<string,BuildGraphPartStubV1>},signal:AbortSignal|undefined,control:ResourceLeaseControl,ownerDone?:()=>void,ownerRunning?:(running:readonly {name:string;seconds:number;kind?:string;rows?:number}[],decision?:unknown)=>unknown,ownerProgress?:(done:number,total:number)=>unknown)=>{
       const ownerSignal=signal===undefined?control.signal:AbortSignal.any([signal,control.signal]);
       ownerSignal.throwIfAborted();
       requireCurrentFormatStampsV1(graphFormatStampsV1,"graph generation");
       const offerStartedMs=performance.now();
       await offerFreshPriorityV1({stubs:spec.stubs,limit:Math.max(GENERATION_POLICY_V1.ownerWave,spec.owners.length),offer:roots=>prefetchBuildGraphProjectsV1(root,registry,invocation,control,state.files,roots,{signal:ownerSignal}),say:line=>process.stderr.write(line+"\n")});
       ownerSignal.throwIfAborted();
       const offerMs=Math.round(performance.now()-offerStartedMs);
       const part=await discoverBuildGraphPartV1(root,registry,invocation,control,state.files,{cold:spec.cold,ownerDone,ownerRunning,ownerProgress,ownerSignal,changed:spec.changed,roots:new Set([...spec.owners.map(name=>spec.stubs[name]!.root),...spec.discover.map(path=>dirname(path))]),...spec.ahead===undefined?{}:{ahead:new Set(spec.ahead.flatMap(name=>spec.stubs[name]===undefined?[]:[spec.stubs[name]!.root]))},stubs:survivingStubsV1(spec.stubs,spec.removed),previousEnv:spec.previousEnv,previousParts:spec.previousParts,previousOwners:previousEnvironmentOwnersV1(spec.stubs),...spec.edgeStale?.length?{edgeStale:new Set(spec.edgeStale)}:{}});
       try{ownerSignal.throwIfAborted();await noteOfferedV1(spec.owners);ownerSignal.throwIfAborted();}
       catch(error){await part.dispose?.();throw error;}
       return{...part,phases:{...part.phases,offer:offerMs}};
     },
    expand:async(projects:Record<string,unknown>,control:ResourceLeaseControl)=>compact?projects:(await portableInputs(root,projects,invocation,control)) as Record<string,unknown>,
    repairClosure:async(key:string)=>{const{purgeClosureReferencesV1}=await import("../🩹️closure-repair/🟨️.mjs"),{repositoryCacheBudgetV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts"),{join}=await import("node:path"),removed=await purgeClosureReferencesV1({root:join(repositoryCacheBudgetV1(root).partitions.graph.directory,"m"),key,cancelled:()=>invocation.control.signal.aborted});process.stderr.write(renderCustodyMessageV1("closureRepaired",{key:key.slice(0,12),removed},resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language as "en"|"de")+"\n");return removed;},
    async verifyClosure({namespace,key}:import("../🕰️generations/🩹️closure-repair/🟨️.mjs").ClosureRepairReferenceV1,signal=invocation.control.signal){
      return closurePort?.verify?.(namespace,key,signal);
    },
    async refetchClosure({namespace,key}:import("../🕰️generations/🩹️closure-repair/🟨️.mjs").ClosureRepairReferenceV1,signal=invocation.control.signal){
      return await obtainClosure(namespace,key,signal)!=="missing";
    },
    async settleClosure(input:{key:string;namespace:"build-input-closures"|"build-lock-closures";projects:readonly string[]}){
      const closure=await import("../🩹️closure-repair/🟨️.mjs");
      const heavy=async(names:readonly string[])=>{
        try{
          const cost=await import("../../🪪️graph-state/🙋️wanted/💰️cost/🟦️.ts"),wanted=await import("../../🪪️graph-state/🙋️wanted/🟦️.ts"),memory=await import("../../🧠️memory/🟨️.mjs"),reading={hostMegabytes:memory.fleetHostReadingV1().hostMegabytes},context=cost.ownerCostContextV1(),table=cost.mergeOwnerCostTablesV1([cost.readOwnerCostFileV1(cost.ownerCostPathV1(root),context.ceilingMegabytes)]);
          return cost.classifyOwnersV1(names,name=>cost.estimateOwnerCostV1(table,name,undefined,undefined,context),cost.ownerGrantV1(wanted.fleetGrantMegabytesV1(reading),wanted.wantedPolicyV1)).heavy.length>0;
        }catch{return false;}
      };
      return closure.settleClosureLeafV1({...input,obtain:obtainClosure,purge:key=>this.repairClosure(key),heavy});
    },
    expansionLimits:{maximumProjects:32,maximumBytes:Math.floor(graphDeclarationV1("../👁️observation/📥️reuse/🧬️schema/🔣️.json").definitions.Policy.const.maximumTextBytes/4)},
    readLean:(value:unknown)=>readBuildGraphLeanV1(value),
    readGraph:(value:unknown)=>readBuildGraphV1(value),
    waveDone:async(info:{generation:number;done:number;total:number}):Promise<void>=>{const generation=info.generation;await announceGraphWaveV1({generation,info});await settleWaveMemoryV1({generation,release:releaseWaveStateV1});await registerRetainedCollectionsV1();await reportRetainedGraphMemoryV1();if(process.env.SEMIO_GRAPH_BACKGROUND==="1")carriedStagesV1.yield=await(await import("../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts")).yieldBackgroundGraphV1({generation,signal:invocation.control.signal,language:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language as "en"|"de"});},
    published:async(generation:number,info?:{done:number;total:number})=>{seams.published(generation);await announceGraphWaveV1({generation,info});await settleWaveMemoryV1({generation,release:releaseWaveStateV1});await registerRetainedCollectionsV1();await reportRetainedGraphMemoryV1();if(process.env.SEMIO_GRAPH_BACKGROUND==="1")carriedStagesV1.yield=await(await import("../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts")).yieldBackgroundGraphV1({generation,signal:invocation.control.signal,language:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language as "en"|"de"});},
    sealed:(record:{generation:number;manifest:string;owners:readonly string[];covered:ReadonlySet<string>|undefined;atMs:number})=>{seams.commit(record);recordSealedGenerationPinV1(encodeGenerationPinV1({owner:generationPinOwnerV1(process.env),...record}));},
    clock:(control:ResourceLeaseControl)=>{const clock=createGraphPhaseClockV1({publish:resource=>control.publish({resource,mode:"shared",elapsedMs:0}),write:writeGraphPhaseRowV1});clockOf=clock;return Object.freeze({...clock,end:async(phase:string,details?:Record<string,unknown>)=>{const row=await clock.end(phase,details);if(phase==="facts")seams.factsVerified();return row;}});},
    scope:(full:boolean)=>{seams.scope(full);},
    say:sayGraphGenerationV1,
    async fleetRead(request:GenerationPrefetchRequestV1){return fleetReadStaleGenerationV1({root,request,invocation,language:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language as "en"|"de",infer:({names,skip,done})=>inferRunV1({request,names,skip,done,prefetch:(next,hooks)=>this.prefetch(next,{hooks}),release:closeProjectFarmsV1})});},
    async prefetch<T>(request:GenerationPrefetchRequestV1,continuous?:{hooks:OwnerHooksV1},published?:PublishedGenerationV1<T>){
      let releaseCapacity:(()=>void)|undefined;
      try{
        const prepared=await prepareRebuild(published);releaseCapacity=prepared.release;if(prepared.restored!==undefined)return prepared.restored;
        return await prefetchStaleGenerationV1({root,invocation,phaseControl,registry,files:()=>state.files,request,release:()=>this.release(),...continuous===undefined?{}:{hooks:continuous.hooks,chunk:Number.MAX_SAFE_INTEGER},language:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,book:()=>markBuildCapacityPhaseV1("rebuild")});
      }finally{try{releaseCapacity?.();}finally{await markBuildCapacityPhaseV1("plan");}}
    },
  };
}


/** 🧹️ After a build, removes the observation blocks no record names any more once a record directory holds many more blocks than its records can name (each re-inference supersedes blocks, and a graph store whose inventory is exhausted refuses every command), outside the builder custody, group by group under the writer lease of the group, and never lets a failing sweep fail the build. */
async function sweepSupersededBlocksV1(root:string,image:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,say:(key:string,fields:Record<string,string|number>)=>void):Promise<void>{
  try{
    const scan=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),directory=machinePathV1(root,".cache/b/l/m/data");
    const timedOut=(error:unknown)=>/timed out/iu.test(String((error as Error).message)),resourceOf=(kind:"selection"|"dataset"|"canonical",identity:string)=>buildGraphWriterResourceV1(root,kind,identity);
    const report=await scan.supersedeBuildGraphObservationBlocksV1(image,{lease:scan.createSweepLeasePortV1({
      acquire:async(kind,identity)=>{try{return await acquireResourceLease({directory,resource:resourceOf(kind,identity),mode:"exclusive",signal:invocation.control.signal,control:phaseControl,timeoutMs:0});}catch(error){if(timedOut(error))return undefined;throw error;}},
      acquireQueued:async(kind,identity,timeoutMs)=>{try{return await acquireQueuedResourceLease({directory,resource:resourceOf(kind,identity),mode:"exclusive",owner:randomBytes(16).toString("base64url"),signal:invocation.control.signal,control:phaseControl,timeoutMs});}catch(error){if(timedOut(error))return undefined;throw error;}},
      waitMilliseconds:GENERATION_POLICY_V1.sweepWaitMilliseconds})},{cancelled:()=>invocation.control.signal.aborted,progress:()=>{}},{minimumBlocks:GRAPH_LIMITS_V1.sweepMinimumBlocks,blocksPerHeader:GRAPH_LIMITS_V1.sweepBlocksPerHeader});
    if(report.removed)say("swept",{removed:report.removed,megabytes:Math.round(report.bytes/1048576),headers:report.headers});
  }catch(error){if(invocation.control.signal.aborted)throw error;process.stderr.write("graph: sweep of superseded observation blocks failed: "+String((error as Error).message)+"\n");}
}


/** 🔍️ Names the first difference between a generation graph and the graph a full inference produced; the diagnostic oracle of `SEMIO_BUILD_GRAPH_VERIFY=1`. */
export function requireEqualBuildGraphsV1(actual:BuildGraphV1,expected:BuildGraphV1):void{
  const same=(left:unknown,right:unknown)=>canonicalGenerationJsonV1(left)===canonicalGenerationJsonV1(right);
  for(const name of new Set([...Object.keys(actual.projects),...Object.keys(expected.projects)]))if(!same(actual.projects[name],expected.projects[name]))throw Error(`Graph generation differs from full inference at project ${name}`);
  const edges=(graph:BuildGraphV1)=>graph.dependencies.map(edge=>canonicalGenerationJsonV1(edge)).sort();
  if(!same(edges(actual),edges(expected)))throw Error("Graph generation differs from full inference at dependencies");
  for(const key of["externalNodes","unavailable","namedInputs"] as const)if(!same(actual[key]??null,expected[key]??null))throw Error(`Graph generation differs from full inference at ${key}`);
}
