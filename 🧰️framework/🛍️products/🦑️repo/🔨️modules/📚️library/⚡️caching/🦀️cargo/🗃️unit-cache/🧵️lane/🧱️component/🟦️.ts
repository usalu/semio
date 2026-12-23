import {retainRemovedLaneV1,withLaneRetentionV1} from "../📤️retention/🟦️.ts";
import {acquirePooledLaneV1,holdPlannedLaneV1,poolBoundsV1,poolOwnerKeyV1} from "../🏊️pool/🟦️.ts";
import {crateKeyV1,holdLaneV1,laneFlavourV1,measureLaneBytesV1,removeLaneV1,workspaceKeyV1} from "../🟦️.ts";
import {rustImageAdmissionReclaimRuleV1} from "../../🧹️gc/♻️auto-reclaim/🟦️.ts";
import {headroomSampleBytesV1} from "../../🧹️gc/🏦️headroom/🟦️.ts";
import {admitNativeLeaseV1} from "../../🧹️gc/🏦️headroom/🎟️lease/🟦️.ts";
import {compilerLaneQuotaBytesV1} from "../../../../💾️storage/🔒️enforcement/🏗️compiler/🛤️lane/🟦️.ts";
import {agentSessionAddressV1,currentAgentSessionV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts";
import {measureVolumeV1} from "../../🧹️gc/🟦️.ts";
import {laneMessageV1,unitCacheCapacityBytesV1,unitCacheRootV1} from "../../🚪️launch/🟦️.ts";
import {bindHostCapacityWaitMarkerV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {mkdirSync} from "node:fs";
import {growLaneImageV1} from "../🏊️pool/📍️placement/🔌️real/🟦️.ts";
import {componentOriginIdentityV1} from "./🧭️origin/🟦️.ts";
import {nativeStatfsSyncV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireNativeStorageReservationV1,readNativeStorageReservationPolicyV1,type NativeStorageReservationV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {CATALOG_LANGUAGES_V1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";

/** 🛤️ One private lane of the pool inside the issued compiler store: a target and build directory held by one process at a time, so no two Cargo processes ever share a build directory and Cargo's unit locks can never form a cycle between processes. The lane of the same crate set is preferred (its incremental state is still warm), else the idle lane its owner built another component of the same source origin and flavour in, so the units the components share are compiled once; a new lane starts empty and fills from the shared content-addressed unit cache, and the idle lanes are trimmed to the pool bounds. */
export type RepositoryCargoAgentLaneV1=Readonly<{target:string;build:string;lane:Readonly<{id:string;root:string}>;cold?:boolean;recoverStorage(minimumFreeBytes:number):Promise<boolean>;growStorage(request:Readonly<{needBytes:number}>):Promise<Readonly<{grownBytes:number;detail:string}>>}>;
type AgentLaneOptionsV1=Readonly<{storage:NativeStorageReservationV1;sharedBuild:string;cacheRoot:string;workspace:string;capacityBytes:number;crates:readonly string[];classes?:readonly string[];fresh?:boolean;minimumFreeBytes?:number;origin?:string;environment:Readonly<Record<string,string|undefined>>;control:ResourceLeaseControl}>;

/** 💽️ Observes occupied bytes on the volume that holds the cache root. */
function imageUsedBytesV1(root:string):number|null{
 try{const space=nativeStatfsSyncV1(root);return Math.max(0,(Number(space.blocks)-Number(space.bfree))*space.bsize);}catch{return null;}
}


/** 🧮️ Combines lane growth with occupied image growth when the command has exclusive headroom admission throughout both observations and ran no longer than the trusted window of the headroom policy.
 * @see headroomSampleBytesV1 */
export function commandWriteBytesV1(laneGrownBytes:number,usedBeforeBytes:number|null,usedAfterBytes:number|null,exclusive:boolean=true,wallMs:number=0):number{return headroomSampleBytesV1({laneGrownBytes,usedBeforeBytes,usedAfterBytes,exclusive,wallMs});}

/** 🛌️ Publishes this process's waits to the memory grant it runs under, once: the holder of the grant then sees that its tree only waits at an inner gate (image headroom, lease queue) and lends the reservation instead of idling on it while other runs queue at the door. */
let waitMarkerBound=false;
function bindWaitMarkerOnceV1():void{if(waitMarkerBound)return;waitMarkerBound=true;bindHostCapacityWaitMarkerV1();}

async function withAgentLaneV1<T>(options:AgentLaneOptionsV1,body:(lane:RepositoryCargoAgentLaneV1)=>Promise<T>):Promise<T>{
 requireNativeStorageReservationV1(options.storage,options.control);await options.storage.recheck();bindWaitMarkerOnceV1();
 const root=options.storage.backing.root;requireNativeStoragePathV1(root,options.cacheRoot);mkdirSync(options.cacheRoot,{recursive:true});
 const session=currentAgentSessionV1({environment:options.environment}),language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],options.environment).language,quotaBytes=await compilerLaneQuotaBytesV1(options.workspace,options.environment,options.capacityBytes),classes=options.classes??["lane"],flavour=laneFlavourV1(options.sharedBuild);
 const owner={session:agentSessionAddressV1(session),agent:session.agent.id};
 const planned=options.fresh===true?undefined:holdPlannedLaneV1(options.cacheRoot,{workspace:workspaceKeyV1(options.workspace),crateKey:crateKeyV1(options.crates),owner:poolOwnerKeyV1(owner),...flavour===undefined?{}:{flavour},...options.origin===undefined?{}:{origin:options.origin},share:"owner"},poolBoundsV1(quotaBytes),Date.now()).kind,warm=planned==="warm"||planned==="kin";
 const softRule=rustImageAdmissionReclaimRuleV1(options.capacityBytes,measureVolumeV1(options.cacheRoot,options.capacityBytes));
 const headroom=await admitNativeLeaseV1({root:options.cacheRoot,capacityBytes:options.capacityBytes,classes,temperature:warm?"warm":"cold",label:classes[classes.length-1]!,language,report:line=>{process.stderr.write(line+"\n");},signal:options.control.signal,...(options.minimumFreeBytes===undefined?{}:{minimumBytes:options.minimumFreeBytes}),...(softRule===undefined?{}:{softRule})});
 let freshId:string|undefined;
 try{
  const lane=await acquirePooledLaneV1(options.cacheRoot,{workspace:options.workspace,crates:options.crates,quotaBytes,owner,...flavour===undefined?{}:{flavour},...options.origin===undefined?{}:{origin:options.origin},...options.fresh===true?{fresh:true}:{},...options.minimumFreeBytes===undefined?{}:{minimumFreeBytes:options.minimumFreeBytes},share:"owner"},{signal:options.control.signal,volume:()=>measureVolumeV1(options.cacheRoot,options.capacityBytes),report:(kind,parameters)=>{process.stderr.write(laneMessageV1(kind,parameters,language)+"\n");}});
  if(options.fresh===true)freshId=lane.paths.id;
  return await withLaneRetentionV1({lane,shared:options.sharedBuild,language,report:line=>{process.stderr.write(line+"\n");}},async()=>{let grown:(()=>Promise<number>)|undefined,completed=false;
  try{
   for(const path of[lane.paths.target,lane.paths.build])requireNativeStoragePathV1(root,path);
   const startedMs=Date.now(),before=measureLaneBytesV1(options.cacheRoot,lane.paths.id),usedBefore=await headroom.imageWriteUncontended()?imageUsedBytesV1(options.cacheRoot):null;
    grown=async()=>{
     const uncontended=await headroom.imageWriteUncontended(),laneGrowth=measureLaneBytesV1(options.cacheRoot,lane.paths.id)-before,usedAfter=usedBefore!==null&&uncontended?imageUsedBytesV1(options.cacheRoot):null;
     return commandWriteBytesV1(laneGrowth,usedBefore,usedAfter,uncontended,Date.now()-startedMs);
    };
   const result=await body(Object.freeze({target:lane.paths.target,build:lane.paths.build,lane:Object.freeze({id:lane.paths.id,root:lane.paths.base}),cold:lane.choice!=="warm"&&lane.choice!=="kin",recoverStorage:(minimumFreeBytes:number)=>lane.recoverStorage(minimumFreeBytes),growStorage:async request=>{const free=()=>{try{const row=nativeStatfsSyncV1(lane.paths.base);return Number(row.bavail)*row.bsize;}catch{return 0;}},before=free(),made=await growLaneImageV1(options.cacheRoot,lane.paths.id,before+request.needBytes,options.control.signal);return Object.freeze({grownBytes:made.grown?Math.max(0,free()-before):0,detail:made.detail});}}));completed=true;return result;
  }finally{if(!completed)holdLaneV1(options.cacheRoot,lane.paths.id,Date.now());const failedGrowth=!completed&&grown?await grown():0;await headroom.release(completed?grown:failedGrowth>headroom.reservedBytes?()=>failedGrowth:undefined,lane.choice==="warm"||lane.choice==="kin"?"warm":"cold");}
  });
 }finally{await headroom.release();if(freshId!==undefined)removeLaneV1(options.cacheRoot,freshId,"lane",Date.now(),paths=>{retainRemovedLaneV1(paths);});}
}

/** 🧱️ Runs one component build driver in a private lane of the pool inside the issued compiler store, the same lane discipline as `repo cargo`: two drivers never wait for each other's build directory, and a fresh lane fills from the unit cache.
 * @see ../🏊️pool/🟦️.ts */
export function withRepositoryComponentLaneV1<T>(options:Readonly<{storage:NativeStorageReservationV1;root:string;sharedBuild:string;workspace:string;sourceRoot:string;crates?:readonly string[];classes?:readonly string[];fresh?:boolean;minimumFreeBytes?:number;environment:Readonly<Record<string,string|undefined>>;control:ResourceLeaseControl;policyControl?:ResourceLeaseControl}>,body:(lane:RepositoryCargoAgentLaneV1)=>Promise<T>):Promise<T>{
 return withAgentLaneV1({storage:options.storage,sharedBuild:options.sharedBuild,cacheRoot:unitCacheRootV1(options.root),workspace:options.workspace,capacityBytes:unitCacheCapacityBytesV1(readNativeStorageReservationPolicyV1(options.storage,options.policyControl??options.control)),origin:componentOriginIdentityV1(options.sourceRoot).digest,crates:options.crates??[],classes:options.classes??componentHeadroomClassesV1(options.crates??[]),environment:options.environment,control:options.control,...(options.fresh===true?{fresh:true}:{}),...(options.minimumFreeBytes===undefined?{}:{minimumFreeBytes:options.minimumFreeBytes})},body);
}

/** 🖼️ The classes the image bytes of a component build are learned under: all component builds, then its crate set (the `component` prefix selects the component prior of the headroom policy). */
export function componentHeadroomClassesV1(crates:readonly string[]):readonly string[]{return Object.freeze(["component",`component/${crateKeyV1(crates)}`]);}
