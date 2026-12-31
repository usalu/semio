import { refuseCachingV1 } from "../../../../../📖️texts/🟦️.ts";
import{existsSync,lstatSync,readdirSync,readFileSync,renameSync}from"node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{dirname,join,sep}from"node:path";
import{NATIVE_IMAGE_SHARD_V1,nativeImageHostFloorBytesV1,nativeImageShardCapBytesV1,createNativeImageShardDarwinLifecycleV1,ensureNativeImageShardV1,measureNativeImageShardFreeV1,measureNativeImageShardV1,nativeImageShardFoldV1,nativeImageShardKeyV1,nativeImageShardSizedBytesV1,nativeImageShardHomeLayoutV1,nativeImageShardLayoutV1,nativeImageShardMountedV1,nativeImageShardWantBytesV1,readNativeImageShardLedgerV1,reclaimLeakedNativeImageShardsV1,repairNativeImageShardsV1,retireNativeImageShardV1,type NativeImageShardLayoutV1,type NativeImageShardLifecycleV1,type NativeImageShardRuleV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{createNativeImageDetachPortV1,createNativeImageExecRunnerV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts";
import{growNativeImageShardPlannedV1,nativeImageGrowthPlanV1,nativeImageLaneSizingV1,shrinkNativeImageShardPlannedV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🟦️.ts";
import{measureNativeImageCommitmentV1,nativeImageCommitmentDeclarableBytesV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
import{NATIVE_IMAGE_RELIEF_V1,NativeImageWritesRefusedErrorV1,nativeImageClampV1,nativeImageReliefTextV1,nativeImageRightSizeV1,nativeImageShrinkV1,probeNativeImageWritesV1,type NativeImageWritesIoV1,type NativeImageWritesRefusedFactsV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts";
import{machineStateDirectoryV1}from"../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{moveRelayoutTreeV1,REPOSITORY_RELAYOUT_ASIDE_V1,RepositoryRelayoutSpaceErrorV1,relayoutTreeBytesV1}from"../../../../../💾️storage/🔒️enforcement/📦️budget/🧩️images/🚚️move/🟦️.ts";
import letGo from"./🎐️let-go/🔣️.json"with{type:"json"};
import{claimHeldV1,sleepV1,tryClaimV1}from"../../../🔒️lock/🟦️.ts";
import{retainRemovedLaneV1}from"../../📤️retention/🟦️.ts";
import{LANE_PLACEMENT_POLICY_V1,laneAsideActionV1,laneBirthCapacityV1,lanePlacementTextV1,laneRelocationPickV1}from"../📍️placement/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../🔏️key/🟦️.ts";
import{laneAffinityV1,laneHoldUntilMsV1,laneIdsV1,laneLiveV1,lanePathsV1,laneRestartHeldV1,laneRetainedV1,laneUsedMsV1,measureLaneBytesV1,readLaneSizeV1,readLaneV1,readLanePeaksV1}from"../../🟦️.ts";

const layout=UNIT_CACHE_POLICY_V1.layout;
/** 🧩️ What a lane image needs from its world: the partition directory of the image, the shard rule, the platform, the free bytes of the host volume, the free bytes it must keep (`hostFreeFloorBytes`, the machine budget's floor), the largest lane measured so far (`measuredNeedBytes`, what an existing image is stretched to), the sizes of the lanes measured so far (`laneSizes`: a new image is sized from their high percentile instead of the declared need, so a host with less room than the declared need still births one), what an image holds and its host has free (`measure`), the most the declared capacities of the lane images may add up to (`budgetBytes`, the compiler store's share of the machine budget under its host share), what all images of all roots declare in all against the host-wide ceiling (`hostCommitment`, the commitment budget every birth and growth is admitted against), the lifecycle of one shard and the lock that serialises births. */
export type LaneImagePortsV1=Readonly<{directory:string;rule:NativeImageShardRuleV1;platform:string;hostFreeBytes():number;hostFreeFloorBytes?():number;budgetBytes?():number|undefined;hostCommitment?():Readonly<{committedBytes:number;ceilingBytes:number}>|undefined;measuredNeedBytes?():number|undefined;laneSizes?():readonly number[];holders?(layout:NativeImageShardLayoutV1):Promise<number>;holderNames?(layout:NativeImageShardLayoutV1):Promise<string>;measure?(layout:NativeImageShardLayoutV1):Readonly<{usedBytes:number;hostFreeBytes:number}>|undefined;now():number;lifecycle:NativeImageShardLifecycleV1;lock:<T>(body:()=>Promise<T>)=>Promise<T>}>;
/** 🧭️ What became of the image of one lane: it stays in the home image (`home`, `off`), its image existed (`existing`), was stretched because the need outgrew it (`grown`), was born (`birth`), could not be born (`refused`) or the lifecycle failed (`failed`, the lane then stays home). */
export type LaneImageOutcomeV1=Readonly<{kind:"off"|"home"|"existing"|"grown"|"birth"|"refused"|"failed";id?:string;detail?:string}>;

/** 📍️ The partition directory whose home image holds a cache root (`<partition>/m/u`), `undefined` for a root that is no `m/u` of a partition with a home image. Pure apart from the existence check. */
export function laneImageDirectoryV1(root:string,exists:(path:string)=>boolean=existsSync):string|undefined{
 const mount=dirname(root);if(root.slice(mount.length+1)!=="u"||mount.slice(dirname(mount).length+1)!==NATIVE_IMAGE_SHARD_V1.mountDirectory)return undefined;
 const directory=dirname(mount);return exists(nativeImageShardHomeLayoutV1(directory).image)?directory:undefined;
}
/** 🔑️ The logical path of a lane below the home mount, the key the shard rule claims (`u/l/<id>`). */
export const laneImagePathV1=(id:string):string=>["u",layout.lanes,id].join("/");

/** 🏔️ The most one birth may declare under the host-wide commitment budget: a birth promises only its growth reserve (the unit standing images are counted in), so `undefined` (no bound) while the room holds that reserve, the room itself below it. */
export function laneImageHostRoomBytesV1(ports:Pick<LaneImagePortsV1,"hostCommitment">):number|undefined{const row=ports.hostCommitment?.();return row===undefined?undefined:nativeImageCommitmentDeclarableBytesV1(Math.max(0,row.ceilingBytes-row.committedBytes));}

/** 🌍️ What the lane images read of the file system, replaceable in a test: whether a path exists, what a directory holds and whether a path is a mount point. */
export type LaneImageWorldV1=Readonly<{exists(path:string):boolean;entries(path:string):readonly string[];mounted(path:string):boolean;available?(path:string):number|undefined}>;
const REAL_WORLD:LaneImageWorldV1=Object.freeze({exists:existsSync,entries:path=>{try{return readdirSync(path);}catch{return[];}},mounted:nativeImageShardMountedV1,available:path=>{try{const row=nativeStatfsSyncV1(path);return Number(row.bavail)*row.bsize;}catch{return undefined;}}});

/** 🏠️ The free bytes inside the mounted home image of the lane pool, `undefined` while it is not mounted or cannot be measured: what a lane the host cannot give its own image lives on instead. */
export function laneHomeFreeBytesV1(ports:Pick<LaneImagePortsV1,"directory">,world:LaneImageWorldV1=REAL_WORLD):number|undefined{const mount=nativeImageShardHomeLayoutV1(ports.directory).mountPoint;return world.mounted(mount)?world.available?.(mount):undefined;}

const relocations=new Map<string,Promise<readonly string[]>>();
/** 🚚️ Starts the relocation of the idle home lanes of a cache root in the background, one run per root at a time in this process (a second call while one runs answers the same promise); cancelled by `check`, never raises except through the promise it returns, which a caller may ignore.
 * @see ../📍️placement/🔣️.json */
export function relocateIdleHomeLanesInBackgroundV1(root:string,ports:LaneImagePortsV1|undefined,options:LaneRelocationOptionsV1={}):Promise<readonly string[]>{
 const running=relocations.get(root);if(running!==undefined)return running;
 const run=relocateIdleHomeLanesV1(root,ports,Date.now(),options).catch(()=>[] as readonly string[]).finally(()=>{relocations.delete(root);});
 relocations.set(root,run);
 return run;
}

/** 🌱️ Makes the image of one lane exist before its first byte is written: an existing shard is mounted again (after a reboot), a lane that has no files yet gets a shard of its own when the rule, the platform and the host allow it, a lane whose files already live in the home image stays there (mounting over them would hide them; a re-layout needs the quiet image). The lane never fails because of its image: every refusal and every error leaves it in the home image. */
async function ensureLaneImageCoreV1(root:string,id:string,ports:LaneImagePortsV1|undefined,world:LaneImageWorldV1,minimumFreeBytes?:number):Promise<LaneImageOutcomeV1>{
 if(minimumFreeBytes!==undefined&&(!Number.isSafeInteger(minimumFreeBytes)||minimumFreeBytes<=0||minimumFreeBytes>Number.MAX_SAFE_INTEGER-NATIVE_IMAGE_SHARD_V1.alignBytes))throw refuseCachingV1("invalid","cargo.a-bounded-compiler-lane-free-space-minimum");
 const{exists,entries,mounted}=world;
 if(ports===undefined||!ports.rule.enabled)return{kind:"off"};
 const path=laneImagePathV1(id),home=nativeImageShardHomeLayoutV1(ports.directory),base=lanePathsV1(root,id).base;
 if(!mounted(home.mountPoint))return{kind:"home",id,detail:"home image not mounted"};
 const sizing=ports.laneSizes===undefined?undefined:nativeImageLaneSizingV1(ports.rule,0,ports.laneSizes(),ports.platform),live=nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)),shardId=[...live.values()].find(record=>record.path===path)?.id;
 if(shardId===undefined&&exists(base)&&entries(base).length>0)return{kind:"home",id};
 const sizedRule=sizing?.rule??ports.rule;
 const minimumCapacity=minimumFreeBytes===undefined?0:minimumFreeBytes+NATIVE_IMAGE_SHARD_V1.alignBytes;
 const birthRule=minimumCapacity===0?sizedRule:{...sizedRule,headroomPercent:0,roots:sizedRule.roots.map((row,index)=>({
  ...row,needBytes:Math.max(nativeImageShardWantBytesV1(sizedRule,row.needBytes),index===0?minimumCapacity:0),
 }))};
 try{
  const born=sizing?.measuredNeedBytes===undefined?ports.measuredNeedBytes:()=>sizing.measuredNeedBytes;
  const measuredBirth=minimumCapacity===0?born:()=>{
   const need=born?.();
   return need===undefined?undefined:nativeImageShardWantBytesV1(sizedRule,need);
  };
  let birthNow=birthRule,measuredNow=measuredBirth,shortBytes=LANE_PLACEMENT_POLICY_V1.minimumBirthBytes;
  const cutBirth=():boolean=>{
   const percent=ports.rule.hostFreeReservePercent,learned=sizing?.needBytes;
   if(shardId!==undefined||(percent===undefined&&learned===undefined))return true;
   const at=nativeImageShardKeyV1(birthRule,path)?.root??0,measured=measuredBirth?.(),wanted=nativeImageShardSizedBytesV1(ports.platform,birthRule,{needBytes:birthRule.roots[at]?.needBytes??0,...measured===undefined?{}:{measuredBytes:measured}});
   const hostKeepBytes=Math.max(ports.hostFreeFloorBytes?.()??0,nativeImageHostFloorBytesV1(birthRule.volumeBytes));
   const requiredBytes=Math.max(minimumCapacity,learned??0);
   const fitted=laneBirthCapacityV1({wantedBytes:wanted,hostFreeBytes:ports.hostFreeBytes(),hostKeepBytes,reservePercent:percent??100,alignBytes:NATIVE_IMAGE_SHARD_V1.alignBytes,requiredBytes});
   if(fitted.kind==="short"){
    const align=NATIVE_IMAGE_SHARD_V1.alignBytes,need=Math.ceil(Math.max(Math.min(LANE_PLACEMENT_POLICY_V1.minimumBirthBytes,wanted),Math.min(requiredBytes,wanted))/align)*align;
    shortBytes=Math.max(hostKeepBytes+need,Math.ceil(need*100/(percent??100)))-nativeImageHostFloorBytesV1(birthRule.volumeBytes);
    return false;
   }
   if(fitted.capacityBytes<wanted){birthNow={...birthRule,headroomPercent:0,roots:birthRule.roots.map((row,index)=>index===at?{...row,needBytes:fitted.capacityBytes}:row)};measuredNow=undefined;}
   return true;
  };
  if(!cutBirth()){
   await reclaimIdleLaneImagesForHostFreeV1(root,ports,ports.now(),LANE_PLACEMENT_POLICY_V1.minimumBirthBytes);
   if(!cutBirth())await reclaimIdleLaneImagesForHostFreeV1(root,ports,ports.now(),shortBytes,UNIT_CACHE_POLICY_V1.pool.recentMilliseconds);
   if(!cutBirth())return{kind:"refused",id,detail:"host-free"};
  }
  const birth=()=>ensureNativeImageShardV1({directory:ports.directory,rule:birthNow,platform:ports.platform,path,hostFreeBytes:ports.hostFreeBytes,...ports.budgetBytes===undefined?{}:{budgetBytes:ports.budgetBytes},...ports.hostCommitment===undefined?{}:{hostRoomBytes:()=>laneImageHostRoomBytesV1(ports)},...measuredNow===undefined?{}:{measuredNeedBytes:measuredNow},now:ports.now,lifecycle:ports.lifecycle,lock:ports.lock});
  let made=await birth();
  if(made.kind==="refused"&&made.reason==="commitment"&&(await reclaimIdleLaneImageCommitmentV1(root,ports,ports.now())).length>0)made=await birth();
  if(made.kind==="refused"&&made.reason==="host-free"&&(await reclaimIdleLaneImagesForHostFreeV1(root,ports,ports.now(),nativeImageShardWantBytesV1(birthRule,birthRule.roots[0]?.needBytes??0),UNIT_CACHE_POLICY_V1.pool.recentMilliseconds)).length>0)made=await birth();
  if(made.kind==="refused")return{kind:"refused",id,detail:made.reason==="commitment"?laneImageCommitmentDetailV1(ports):made.reason};
  if(made.kind==="home")return{kind:"home",id};
  const measure=ports.measure;
  if(made.kind==="existing"&&measure!==undefined){
   try{
    let needed=0;
    let observedFull=false;
    const observed=(layout:NativeImageShardLayoutV1)=>{
     const facts=measure(layout);
     if(facts!==undefined){const record=nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).get(made.layout.id);observedFull=record!==undefined&&facts.usedBytes*100>=record.capacityBytes*NATIVE_IMAGE_GROWTH_PERCENT_V1;}
     if(facts!==undefined&&minimumFreeBytes!==undefined&&(world.available?.(base)??0)<minimumFreeBytes)needed=facts.usedBytes+minimumCapacity;
     return facts;
    };
    const measuredNeedBytes=()=>Math.max(ports.measuredNeedBytes?.()??0,needed)||undefined;
    const grown=await growNativeImageShardPlannedV1({directory:ports.directory,rule:laneGrowthRuleV1(ports.platform,ports.rule),platform:ports.platform,id:made.layout.id,measure:observed,...ports.budgetBytes===undefined?{}:{budgetBytes:ports.budgetBytes},...ports.hostCommitment===undefined?{}:{hostRoomBytes:()=>laneImageHostRoomBytesV1(ports)},measuredNeedBytes,...ports.hostFreeFloorBytes===undefined?{}:{hostKeepBytes:ports.hostFreeFloorBytes},...ports.holders===undefined?{}:{holders:ports.holders},now:ports.now,lifecycle:ports.lifecycle,lock:ports.lock});
    if(grown.kind==="grown")return{kind:"grown",id:made.layout.id,detail:String(grown.capacityBytes)};
    if(grown.kind==="wait"||grown.kind==="refused")return{kind:"existing",id:made.layout.id,detail:"grow: "+grown.reason+(grown.reason==="busy"||grown.reason==="held"?" ("+await growHoldersV1(ports,made.layout)+")":"")};
    if(grown.reason==="at-cap"&&observedFull)return{kind:"existing",id:made.layout.id,detail:"grow: at-cap"};
   }catch(error){return{kind:"existing",id:made.layout.id,detail:"grow: "+String((error as Error)?.message??error).slice(0,300)};}
  }
  return{kind:made.kind,id:made.layout.id};
 }catch(error){return{kind:"failed",id,detail:String((error as Error)?.message??error).slice(0,300)};}
}

/** 🏷️ The aside directory of a lane whose files are on their way into its image (`<root>/<lanes>/.relayout-<id>`, the directory the relayout-leftovers collector reads). */
export const laneAsidePathV1=(root:string,id:string):string=>join(root,layout.lanes,REPOSITORY_RELAYOUT_ASIDE_V1+id);

/** 🚚️ What a move of a lane into its image reports and may replace: the cancellation check, the bilingual progress lines, the bytes moved so far, the move itself and whether it is a fresh relocation (its end is told as `relocated`, not as an interrupted move `completed`). */
export type LaneRelayoutOptionsV1=Readonly<{check?:()=>void;report?:(line:string)=>void;progress?:(movedBytes:number,totalBytes:number)=>void;language?:"en"|"de"|"both";move?:(from:string,to:string)=>number;fresh?:boolean}>;
/** 🚚️ How a move ended: no aside (`none`), the files are in the image (`completed`), no image was possible and the files are back in the lane directory (`restored`) or no room to finish, the aside whole and resumable (`pending`). */
export type LaneRelayoutOutcomeV1=Readonly<{kind:"none"|"completed"|"restored"|"pending";detail?:string;bytes?:number}>;
const gigabytes=(bytes:number):string=>(bytes/1073741824).toFixed(1);

/** 🧵️ Finishes the interrupted move of a lane into its image before the lane is taken: the image is made or found and the aside moved in, resumable and cancellable, file by file with progress; when no image can be made the aside is moved back into the lane directory; without room the aside stays whole (`pending`). A lane is never rebuilt from scratch over an aside. The caller holds the lane claim.
 * @see ../📍️placement/🔣️.json */
export async function resumeLaneRelayoutV1(root:string,id:string,ports:LaneImagePortsV1|undefined,world:LaneImageWorldV1=REAL_WORLD,options:LaneRelayoutOptionsV1={}):Promise<LaneRelayoutOutcomeV1>{
 const aside=laneAsidePathV1(root,id),base=lanePathsV1(root,id).base,language=options.language??"en";
 if(laneAsideActionV1({asideExists:world.exists(aside),imageReady:true})==="none")return{kind:"none"};
 const say=(key:Parameters<typeof lanePlacementTextV1>[0],values:Readonly<Record<string,string|number>>)=>options.report?.(lanePlacementTextV1(key,language,{lane:id,...values})),total=relayoutTreeBytesV1(aside),check=options.check??(()=>{});
 let ready=false,done=0;
 if(ports!==undefined&&ports.rule.enabled){
  const needed=Math.ceil(total*(10000+LANE_PLACEMENT_POLICY_V1.projection.headroomBasisPoints)/10000),made=await ensureLaneImageCoreV1(root,id,ports,world,needed>0?needed:undefined);
  ready=made.kind==="birth"||made.kind==="existing"||made.kind==="grown";
 }
 const free=()=>{if(ports!==undefined)return ports.hostFreeBytes();const row=nativeStatfsSyncV1(root);return Number(row.bavail)*row.bsize;};
 const progress=(bytes:number)=>{done+=bytes;options.progress?.(done,total);};
 try{
  if(laneAsideActionV1({asideExists:true,imageReady:ready})==="complete"){
   const bytes=(options.move??((from,to)=>moveRelayoutTreeV1(from,to,{check,free,reserveBytes:ports?.hostFreeFloorBytes?.()??0,progress})))(aside,base);
   say(options.fresh===true?"relocated":"completed",{gib:gigabytes(total)});
   return{kind:"completed",bytes};
  }
  const bytes=world.exists(base)?moveRelayoutTreeV1(aside,base,{check,free:()=>Infinity,reserveBytes:0,progress}):(renameSync(aside,base),total);
  say("restored",{});
  return{kind:"restored",bytes};
 }catch(error){
  if(error instanceof RepositoryRelayoutSpaceErrorV1)return{kind:"pending",detail:"relayout-space"};
  throw error;
 }
}

/** 🚚️ What one pass of relocation may use: the lane `own` of the command about to take it, the `pressure` of a short home image (queued lanes then move too), the workspace keys queued in the disk ledger and the world. */
export type LaneRelocationOptionsV1=LaneRelayoutOptionsV1&Readonly<{own?:string;pressure?:boolean;queuedWorkspaces?:()=>ReadonlySet<string>;world?:LaneImageWorldV1}>;
/** 🚚️ Moves the idle lanes of the home image into images of their own (see `laneRelocationPickV1` for which and how many): each lane is claimed, renamed in one step to its aside and then moved in by `resumeLaneRelayoutV1`, so a stop at any point is an interrupted move that the next acquisition finishes. Cancellable through `check`. Returns the ids moved.
 * @see ../📍️placement/🔣️.json */
export async function relocateIdleHomeLanesV1(root:string,ports:LaneImagePortsV1|undefined,nowMs:number,options:LaneRelocationOptionsV1={}):Promise<readonly string[]>{
 if(ports===undefined||!ports.rule.enabled)return[];
 const world=options.world??REAL_WORLD;
 if(!world.mounted(nativeImageShardHomeLayoutV1(ports.directory).mountPoint))return[];
 const locks=join(root,layout.locks),shards=new Set([...nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).values()].map(record=>record.path)),queued=options.queuedWorkspaces?.()??new Set<string>();
 const lanes=laneIdsV1(root).map(id=>({id,bytes:readLaneSizeV1(root,id)?.bytes??0,lastUsedMs:laneUsedMsV1(root,id),live:laneLiveV1(lanePathsV1(root,id),nowMs),claimed:claimHeldV1(locks,"lane-"+id),queued:queued.has(readLaneV1(root,id)?.workspace??""),inShard:shards.has(laneImagePathV1(id)),aside:world.exists(laneAsidePathV1(root,id))}));
 const picks=laneRelocationPickV1({lanes,nowMs,hostFreeBytes:ports.hostFreeBytes(),hostKeepBytes:ports.hostFreeFloorBytes?.()??0,...options.own===undefined?{}:{own:options.own},...options.pressure===undefined?{}:{pressure:options.pressure}}),moved:string[]=[];
 for(const id of picks){
  options.check?.();
  const claim=tryClaimV1(locks,"lane-"+id);if(!claim)continue;
  try{
   const paths=lanePathsV1(root,id),aside=laneAsidePathV1(root,id);
   if(laneLiveV1(paths,nowMs)||!world.exists(paths.base)||world.exists(aside))continue;
   renameSync(paths.base,aside);
   if((await resumeLaneRelayoutV1(root,id,ports,world,{...options,fresh:true})).kind==="completed")moved.push(id);
  }finally{claim.release();}
 }
 return Object.freeze(moved);
}

/** 🌱️ Makes the image of one lane exist before its first byte is written: an interrupted move of the lane into its image is finished first (a move without room refuses the lane with `relayout-space`), then the image is mounted, stretched or born (see `ensureLaneImageCoreV1`). */
export async function ensureLaneImageV1(root:string,id:string,ports:LaneImagePortsV1|undefined,world:LaneImageWorldV1=REAL_WORLD,minimumFreeBytes?:number,options:LaneRelayoutOptionsV1={}):Promise<LaneImageOutcomeV1>{
 if(ports===undefined||!ports.rule.enabled)return ensureLaneImageCoreV1(root,id,ports,world,minimumFreeBytes);
 const resumed=await resumeLaneRelayoutV1(root,id,ports,world,options);
 return resumed.kind==="pending"?{kind:"refused",id,detail:resumed.detail??"relayout-space"}:ensureLaneImageCoreV1(root,id,ports,world,minimumFreeBytes);
}

/** 📈️ The percent of its capacity from which a lane image counts as full for the report of a growth that did not happen (the growth threshold of the shard protocol). */
const NATIVE_IMAGE_GROWTH_PERCENT_V1=NATIVE_IMAGE_SHARD_V1.growAtPercent;
/** 🔎️ Names the processes that keep a lane image from being resized (`zsh pid 2600, sleep pid 4701`), so a lane that stays at its capacity says who holds it instead of waiting silently; `unknown` when the census fails. Never throws. */
async function growHoldersV1(ports:Pick<LaneImagePortsV1,"directory">&Readonly<{holderNames?:(layout:NativeImageShardLayoutV1)=>Promise<string>}>,layout:NativeImageShardLayoutV1):Promise<string>{
 try{return await ports.holderNames?.(layout)??"unknown";}catch{return "unknown";}
}

/** 🏷️ Names the lane images that hold the host-wide commitment, largest declaration first, as the detail of a refusal (`commitment: held by <id> <GiB>, ...`), so a refused lane says who holds the room instead of leaving the lane to fail later on a full mount. */
export function laneImageCommitmentDetailV1(ports:Pick<LaneImagePortsV1,"directory">,limit=8):string{
 const rows=[...nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).values()].sort((a,b)=>b.capacityBytes-a.capacityBytes||(a.id<b.id?-1:1));
 return rows.length===0?"commitment":"commitment: held by "+rows.slice(0,limit).map(row=>row.id+" "+gib(row.capacityBytes)).join(", ")+(rows.length>limit?", +"+(rows.length-limit)+" more":"");
}

/** 🧹️ Frees declared capacity before a birth is refused for the host-wide commitment: while the room under the commitment ceiling is smaller than a birth promises, the idle lane images that nothing holds are retired whole, lanes without a retention claim first, the least recently used first (a claimed or live lane, a lane a process holds and a reserved lane are never touched; a busy mount stays). The room is measured again after every retirement, so only as many images go as the birth needs. Returns the ids retired.
 * @see ../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts */
export async function reclaimIdleLaneImageCommitmentV1(root:string,ports:LaneImagePortsV1|undefined,nowMs:number):Promise<readonly string[]>{
 if(ports===undefined||!ports.rule.enabled||ports.hostCommitment===undefined)return[];
 const retired:string[]=[],locks=join(root,layout.locks);
 const retained=(id:string)=>laneRetainedV1(id,laneUsedMsV1(root,id),nowMs,laneHoldUntilMsV1(root,id,nowMs));
 const records=[...nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).values()].filter(record=>record.root===0&&!UNIT_CACHE_POLICY_V1.pool.reserved.includes(record.key)).sort((a,b)=>Number(retained(a.key))-Number(retained(b.key))||laneUsedMsV1(root,a.key)-laneUsedMsV1(root,b.key));
 for(const record of records){
  if(laneImageHostRoomBytesV1(ports)===undefined)break;
  const claim=tryClaimV1(locks,"lane-"+record.key);if(!claim)continue;
  try{
   if(laneLiveV1(lanePathsV1(root,record.key),nowMs)||ports.holders!==undefined&&await ports.holders(nativeImageShardLayoutV1(ports.directory,record))>0)continue;
   if(await retireNativeImageShardV1({directory:ports.directory,id:record.id,now:ports.now,lifecycle:ports.lifecycle,lock:ports.lock}))retired.push(record.id);
  }catch{}
  finally{claim.release();}
 }
 return Object.freeze(retired);
}

/** 🧹️ Frees host bytes before a birth is refused because the host keeps less than its volume-scaled floor beside the image: the idle lane images that nothing holds are retired whole, the largest first (lanes without a retention claim before claimed ones; a live lane, a lane a process holds and a reserved lane are never touched), and the host free bytes are read again after each one, so only as many go as the birth needs (`wantBytes` above the floor). With `spareUsedWithinMilliseconds` a lane used within that time, one with a retention claim and one whose last use is unknown are not touched at all: more than the smallest birth is never made room for at the cost of a warm lane. The birth is then tried again by the caller. Returns the ids retired.
 * @see ../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts */
export async function reclaimIdleLaneImagesForHostFreeV1(root:string,ports:LaneImagePortsV1|undefined,nowMs:number,wantBytes:number,spareUsedWithinMilliseconds=0):Promise<readonly string[]>{
 if(ports===undefined||!ports.rule.enabled)return[];
 const retired:string[]=[],locks=join(root,layout.locks),floor=nativeImageHostFloorBytesV1(ports.rule.volumeBytes);
 const retained=(id:string)=>laneRetainedV1(id,laneUsedMsV1(root,id),nowMs,laneHoldUntilMsV1(root,id,nowMs));
 const records=[...nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).values()].filter(record=>record.root===0&&!UNIT_CACHE_POLICY_V1.pool.reserved.includes(record.key)).sort((a,b)=>Number(retained(a.key))-Number(retained(b.key))||b.capacityBytes-a.capacityBytes||(a.key<b.key?-1:1));
 for(const record of records){
  if(ports.hostFreeBytes()-floor>=wantBytes)break;
  if(spareUsedWithinMilliseconds>0){const usedMs=laneUsedMsV1(root,record.key);if(retained(record.key)||usedMs===0||nowMs-usedMs<spareUsedWithinMilliseconds)continue;}
  const claim=tryClaimV1(locks,"lane-"+record.key);if(!claim)continue;
  try{
   if(laneLiveV1(lanePathsV1(root,record.key),nowMs)||ports.holders!==undefined&&await ports.holders(nativeImageShardLayoutV1(ports.directory,record))>0)continue;
   if(await retireNativeImageShardV1({directory:ports.directory,id:record.id,now:ports.now,lifecycle:ports.lifecycle,lock:ports.lock}))retired.push(record.id);
  }catch{}
  finally{claim.release();}
 }
 return Object.freeze(retired);
}

/** 🗑️ Retires the images of lanes that are gone: a live lane shard whose lane directory is no longer there, or is mounted with no lane record left, and whose lane is neither claimed nor in use, is detached and its files removed, so every block of the lane returns to the host at once (a mounted image of at most 2^35 bytes gives freed blocks back only by trim). An image a process holds stays, and nothing is judged while the home image is not mounted, because every lane directory then looks gone; returns the ids retired, or with `dryRun` the ids that would be. */
export async function retireIdleLaneImagesV1(root:string,ports:LaneImageReclaimPortsV1|undefined,nowMs:number,world:LaneImageWorldV1=REAL_WORLD,dryRun:boolean=false):Promise<readonly string[]>{
 if(ports===undefined||!ports.rule.enabled)return[];
 const{exists,mounted}=world;if(!mounted(nativeImageShardHomeLayoutV1(ports.directory).mountPoint))return[];
 const retired:string[]=[],locks=join(root,layout.locks);
 for(const record of nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).values()){
  if(record.root!==0||UNIT_CACHE_POLICY_V1.pool.reserved.includes(record.key))continue;
  const paths=lanePathsV1(root,record.key),shard=nativeImageShardLayoutV1(ports.directory,record),attached=mounted(shard.mountPoint);
  if(exists(paths.base)&&(!attached||exists(paths.metadata)))continue;
  const claim=tryClaimV1(locks,"lane-"+record.key);if(!claim)continue;
  try{if(laneLiveV1(paths,nowMs)||ports.holders!==undefined&&await ports.holders(shard)>0)continue;if(dryRun||await retireNativeImageShardV1({directory:ports.directory,id:record.id,now:ports.now,lifecycle:ports.lifecycle,lock:ports.lock}))retired.push(record.id);}
  catch{}
  finally{claim.release();}
 }
 return Object.freeze(retired);
}

/** 🧹️ What retiring a leaked lane needs: no home image, no capacity rule of a birth. */
export type LaneImageReclaimPortsV1=Pick<LaneImagePortsV1,"directory"|"rule"|"now"|"lifecycle"|"lock"|"holders">;

/** 🎐️ From how many attached disk images of the machine on idle lanes go: well below the number at which the host refuses every new work.
 * @see ./🎐️let-go/🔣️.json */
export const LANE_IMAGES_GO_FROM_ATTACHED_V1:number=letGo.fromAttached;

/** 🎐️ One lane as the choice of idle lane images sees it; `lastUseMs` is `null` when no use of it is known. */
export type LaneImageIdleV1=Readonly<{id:string;lastUseMs:number|null;claimed:boolean;live:boolean;restartHold:boolean;reserved:boolean;held:boolean;attached:boolean}>;

/** 🎐️ Chooses the idle lanes whose images go when `attached` images of the machine reach `from`: the longest unused first, equal use by id, as many as leave room for `needed` more below `from`; `missing` counts what no candidate could give. A claimed, live, held, reserved or restart-held lane, one without an attached image and one of unknown last use never goes. Pure and language-agnostic.
 * @see ./🧪️tests/🎐️let-go/🐍️.py */
export function laneImagesToLetGoV1(input:Readonly<{attached:number;needed:number;from:number;lanes:readonly LaneImageIdleV1[]}>):Readonly<{go:readonly string[];missing:number}>{
 if(input.attached<input.from)return Object.freeze({go:Object.freeze([]),missing:0});
 const surplus=input.attached+input.needed+1-input.from,go=input.lanes.filter(lane=>lane.attached&&lane.lastUseMs!==null&&!(lane.claimed||lane.live||lane.restartHold||lane.reserved||lane.held)).sort((a,b)=>a.lastUseMs!-b.lastUseMs!||(a.id<b.id?-1:a.id>b.id?1:0)).slice(0,surplus).map(lane=>lane.id);
 return Object.freeze({go:Object.freeze(go),missing:surplus-go.length});
}

/** 🧾️ One lane image as a list for a person shows it: whether it is attached, lies there unattached or is only a record in the ledger, and the bytes its files take on the host. */
export type LaneImageRowV1=Readonly<{id:string;state:"attached"|"not attached"|"record only";bytes:number}>;

/** 📏️ The bytes the files below a directory take on the host and when the newest of them was written, measured now; what cannot be read counts as nothing. */
function measuredTreeV1(directory:string):Readonly<{bytes:number;newestMs:number}>{
 let bytes=0,newestMs=0;
 try{for(const entry of readdirSync(directory,{withFileTypes:true})){const path=join(directory,entry.name);if(entry.isDirectory()){const below=measuredTreeV1(path);bytes+=below.bytes;newestMs=Math.max(newestMs,below.newestMs);}else if(entry.isFile()){const row=lstatSync(path);bytes+=(row.blocks??Math.ceil(row.size/512))*512;newestMs=Math.max(newestMs,Math.floor(row.mtimeMs));}}}catch{}
 return{bytes,newestMs};
}

/** 🧾️ Lists every lane image the ledger of a partition records, with the state and the allocated bytes measured now. Reads only. */
export function laneImageRowsV1(ports:LaneImageReclaimPortsV1|undefined,world:LaneImageWorldV1=REAL_WORLD):readonly LaneImageRowV1[]{
 if(ports===undefined)return[];
 return Object.freeze([...nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).values()].filter(record=>record.root===0).map(record=>{
  const shard=nativeImageShardLayoutV1(ports.directory,record);
  return Object.freeze({id:record.key,state:world.mounted(shard.mountPoint)?"attached" as const:existsSync(shard.image)?"not attached" as const:"record only" as const,bytes:measuredTreeV1(shard.directory).bytes});
 }));
}

const numberedLane=new RegExp(letGo.numbered,"u");
/** 🏷️ The lanes beside the numbered ones of a pool that carry a name somebody gave them, whatever its form: no automatic clean-up takes them. Each comes with its bytes, the later of its recorded use and its newest file, and who made it as far as its own record says. */
export function namedLanesV1(root:string):readonly Readonly<{id:string;bytes:number;lastUseMs:number;agent?:string;workspace?:string}>[]{
 const pool=UNIT_CACHE_POLICY_V1.pool;
 return Object.freeze((existsSync(join(root,layout.lanes))?readdirSync(join(root,layout.lanes),{withFileTypes:true}):[]).filter(entry=>entry.isDirectory()&&!numberedLane.test(entry.name)&&!pool.reserved.includes(entry.name)&&!entry.name.startsWith(pool.product.prefix)).map(entry=>{
  const directory=join(root,layout.lanes,entry.name),{bytes,newestMs}=measuredTreeV1(directory);let record:Partial<Record<"usedMs"|"agent"|"workspace",unknown>>={};
  try{record=JSON.parse(readFileSync(join(directory,"lane.json"),"utf8"))??{};}catch{}
  return Object.freeze({id:entry.name,bytes,lastUseMs:Math.max(newestMs,Number.isSafeInteger(record.usedMs)?record.usedMs as number:0),...typeof record.agent==="string"?{agent:record.agent.slice(0,80)}:{},...typeof record.workspace==="string"?{workspace:record.workspace.slice(0,40)}:{}});
 }));
}

/** 🎐️ A lane that went, or would go: the bytes it holds and when it was last used. */
export type LaneImageGoneV1=Readonly<{id:string;bytes:number;lastUseMs:number}>;

/** 🎐️ Lets idle lanes go whole when many disk images are attached. Only lanes the pool numbered itself go; one with a name of its own belongs to somebody and counts as reserved. Each lane is judged again under its own claim, the claim every build takes: one that is live, held, on a restart hold or was used since the choice stays. Its receipts are published first (`retainRemovedLaneV1`), then its image is detached and removed; a lane whose receipts stay unsettled stays, and the next longest unused one is tried. With `dryRun` the choice is only named.
 * @see ../../📤️retention/🟦️.ts */
export async function letIdleLaneImagesGoV1(root:string,ports:LaneImageReclaimPortsV1|undefined,nowMs:number,room:Readonly<{attached:number;needed:number;from:number}>,world:LaneImageWorldV1=REAL_WORLD,dryRun:boolean=false):Promise<Readonly<{gone:readonly LaneImageGoneV1[];missing:number}>>{
 if(ports===undefined||!ports.rule.enabled||room.attached<room.from||!world.mounted(nativeImageShardHomeLayoutV1(ports.directory).mountPoint))return Object.freeze({gone:Object.freeze([]),missing:0});
 const locks=join(root,layout.locks),records=new Map([...nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).values()].filter(record=>record.root===0).map(record=>[record.key,record])),lanes:LaneImageIdleV1[]=[];
 for(const[id,record]of records){
  const shard=nativeImageShardLayoutV1(ports.directory,record),attached=world.mounted(shard.mountPoint);
  lanes.push({id,lastUseMs:laneUsedMsV1(root,id)||null,claimed:claimHeldV1(locks,"lane-"+id),live:laneLiveV1(lanePathsV1(root,id),nowMs),restartHold:laneRestartHeldV1(root,id,nowMs),reserved:!numberedLane.test(id)||UNIT_CACHE_POLICY_V1.pool.reserved.includes(id),held:attached&&ports.holders!==undefined&&await ports.holders(shard)>0,attached});
 }
 const surplus=room.attached+room.needed+1-room.from,order=laneImagesToLetGoV1({...room,needed:room.needed+lanes.length,lanes}).go,used=new Map(lanes.map(lane=>[lane.id,lane.lastUseMs!])),gone:LaneImageGoneV1[]=[];
 for(const id of order){
  if(gone.length>=surplus)break;
  const row=Object.freeze({id,bytes:readLaneSizeV1(root,id)?.bytes??measureLaneBytesV1(root,id),lastUseMs:used.get(id)!});
  if(dryRun){gone.push(row);continue;}
  const claim=tryClaimV1(locks,"lane-"+id);if(!claim)continue;
  try{
   const paths=lanePathsV1(root,id),record=records.get(id)!;
   if(laneUsedMsV1(root,id)!==row.lastUseMs||laneLiveV1(paths,nowMs)||laneRestartHeldV1(root,id,nowMs)||ports.holders!==undefined&&await ports.holders(nativeImageShardLayoutV1(ports.directory,record))>0||retainRemovedLaneV1(paths).length>0)continue;
   if(await retireNativeImageShardV1({directory:ports.directory,id:record.id,now:ports.now,lifecycle:ports.lifecycle,lock:ports.lock}))gone.push(row);
  }catch{}
  finally{claim.release();}
 }
 return Object.freeze({gone:Object.freeze(gone),missing:surplus-gone.length});
}

/** 🔎️ The ports of the leaked lanes of a workspace's Rust partition, with or without its home image. `undefined` outside macOS, without a shard ledger or while shards are disabled. */
export async function laneImageReclaimPortsV1(workspace:string,signal?:AbortSignal):Promise<LaneImageReclaimPortsV1|undefined>{
 const directory=join(workspace,".cache","b","r");if(process.platform!=="darwin"||!existsSync(join(directory,NATIVE_IMAGE_SHARD_V1.ledgerFile)))return undefined;
 const{repositoryCacheBudgetV1}=await import("../../../../../💾️storage/🔒️enforcement/📦️budget/🟦️.ts"),rule=repositoryCacheBudgetV1(workspace).partitions.rust.imageShards;if(rule===undefined||!rule.enabled)return undefined;
 const run=createNativeImageExecRunnerV1({maxBuffer:8*1048576,timeout:NATIVE_IMAGE_SHARD_V1.commandMilliseconds,...signal===undefined?{}:{signal}});
 return Object.freeze({directory,rule:rule as NativeImageShardRuleV1,now:Date.now,lifecycle:createNativeImageShardDarwinLifecycleV1({run}),lock:laneImageLockV1(join(directory,"m","u"),signal),holders:async(layout:NativeImageShardLayoutV1)=>(await createNativeImageDetachPortV1({cwd:directory,run,sleep:async()=>{}}).holders(layout.mountPoint)).length});
}

/** 🧺️ Lets go of the lane images of a workspace that no lane uses any more, or only lists them with `dryRun`. With a home image: the images of removed lanes, which stay attached because a mount point cannot be removed with the files of its lane, and which count against the attached images a worker may hold (`retireIdleLaneImagesV1`). Without one: every leaked lane, because no shard can ever be mounted again. */
export async function sweepLeakedLaneImagesV1(workspace:string,options:Readonly<{dryRun:boolean;signal?:AbortSignal}>):Promise<Readonly<{retired:readonly string[];removed:readonly string[]}>>{
 const directory=join(workspace,".cache","b","r"),ports=await laneImageReclaimPortsV1(workspace,options.signal);
 if(existsSync(nativeImageShardHomeLayoutV1(directory).image))return Object.freeze({retired:await retireIdleLaneImagesV1(join(directory,"m","u"),ports,Date.now(),REAL_WORLD,options.dryRun),removed:Object.freeze([])});
 return reclaimLeakedLaneImagesV1(join(directory,"m","u"),ports,Date.now(),REAL_WORLD,options.dryRun);
}

/** 🧯️ Reclaims the lane images a cancelled or crashed birth leaked: a logged lane shard that is not mounted, whose lane nobody claims or holds, and a shard directory without any live ledger line are detached and removed (the logged ones are retired in the ledger). A mounted, claimed, held or reserved lane is never touched. Run it after `repairLaneImagesV1`, which mounts the shards of a reboot first. Returns the ids retired and removed. */
export async function reclaimLeakedLaneImagesV1(root:string,ports:LaneImageReclaimPortsV1|undefined,nowMs:number,world:LaneImageWorldV1=REAL_WORLD,dryRun:boolean=false):Promise<Readonly<{retired:readonly string[];removed:readonly string[]}>>{
 if(ports===undefined||!ports.rule.enabled)return Object.freeze({retired:Object.freeze([]),removed:Object.freeze([])});
 const locks=join(root,layout.locks);
 return reclaimLeakedNativeImageShardsV1({directory:ports.directory,now:ports.now,lifecycle:ports.lifecycle,lock:ports.lock,pathOf:laneImagePathV1,mounted:world.mounted,dryRun,guard:async shard=>{
  if(shard.key===null||UNIT_CACHE_POLICY_V1.pool.reserved.includes(shard.key))return undefined;
  const claim=tryClaimV1(locks,"lane-"+shard.key);if(!claim)return undefined;
  if(laneLiveV1(lanePathsV1(root,shard.key),nowMs)||ports.holders!==undefined&&await ports.holders(shard)>0){claim.release();return undefined;}
  return()=>claim.release();
 }});
}

/** 📐️ Re-creates a lane image the host clamps: a mounted image whose free bytes `statfs` reports (host free less the part of its declaration the host does not back) fall far below what it holds free inside, and whose declared capacity exceeds the capacity it is sized for from its need and what it holds, is retired whole when no build holds its lane (never a claimed or live lane, a busy mount stays), so the next acquisition births it at the right size and it is usable again whatever the host's free bytes. Retained lanes wait unless host free space falls below the collector emergency threshold; ordinary lanes go first, and free space is rechecked under each claim. Returns the ids retired.
 * @see ../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts */
export async function retireClampedLaneImagesV1(root:string,ports:LaneImagePortsV1|undefined,nowMs:number,world:LaneImageWorldV1=REAL_WORLD):Promise<readonly string[]>{
 if(ports===undefined||!ports.rule.enabled||ports.measure===undefined||world.available===undefined)return[];
 const retired:string[]=[],locks=join(root,layout.locks);
 const retained=(id:string)=>laneRetainedV1(id,laneUsedMsV1(root,id),nowMs,laneHoldUntilMsV1(root,id,nowMs));
 const records=[...nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).values()].sort((a,b)=>Number(retained(a.key))-Number(retained(b.key))||laneUsedMsV1(root,a.key)-laneUsedMsV1(root,b.key));
 for(const record of records){
  if(record.root!==0||UNIT_CACHE_POLICY_V1.pool.reserved.includes(record.key))continue;
  const shard=nativeImageShardLayoutV1(ports.directory,record);if(!world.mounted(shard.mountPoint))continue;
  const used=ports.measure(shard)?.usedBytes,available=world.available(shard.mountPoint);if(used===undefined||available===undefined)continue;
  const sized=nativeImageShardSizedBytesV1(ports.platform,ports.rule,{needBytes:ports.rule.roots[record.root]!.needBytes,measuredBytes:Math.max(used,readLaneSizeV1(root,record.key)?.bytes??0)});
  if(!nativeImageRightSizeV1({capacityBytes:record.capacityBytes,sizedBytes:sized,clamped:nativeImageClampV1({capacityBytes:record.capacityBytes,usedBytes:used,availableBytes:available}).clamped}).retire)continue;
  const claim=tryClaimV1(locks,"lane-"+record.key);if(!claim)continue;
  try{if(laneLiveV1(lanePathsV1(root,record.key),nowMs)||retained(record.key)&&ports.hostFreeBytes()>=UNIT_CACHE_POLICY_V1.gc.emergencyFreeBytes)continue;if(await retireNativeImageShardV1({directory:ports.directory,id:record.id,now:ports.now,lifecycle:ports.lifecycle,lock:ports.lock}))retired.push(record.id);}
  catch{}
  finally{claim.release();}
 }
 return Object.freeze(retired);
}

/** 🧾️ What the write check found of one mounted shard: it takes writes (`writable`), was `shrunk` in place and takes them again, or `refuses` them although it holds room inside (the host clamp) and could not be repaired because a build holds it. */
export type ShardWritesRowV1=Readonly<{id:string;key:string;state:"writable"|"shrunk"|"refuses";shrunk?:Readonly<{fromBytes:number;toBytes:number;usedBytes:number}>;facts?:NativeImageWritesRefusedFactsV1}>;
/** 🛡️ Finds the mounted shards of every root (lanes, `w`, `sealed`, `cargo`) that refuse writes before a build starts: each one takes one small synced write, and only a shard that refuses it or reports less than the usable floor is measured. A shard that holds room inside but reports (almost) none is clamped by the host (it declares more than the host backs): it is shrunk in place with its content when no build holds it, then written again. A really full shard is left to the full-image relief; a clamped shard that stays refused answers `refuses` with the facts. Only touches idle images and never raises.
 * @see ../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts */
export async function repairRefusingShardsV1(root:string,ports:LaneImagePortsV1|undefined,world:LaneImageWorldV1&Readonly<{io?:NativeImageWritesIoV1}>=REAL_WORLD):Promise<readonly ShardWritesRowV1[]>{
 if(ports===undefined||!ports.rule.enabled||ports.measure===undefined)return[];
 const rows:ShardWritesRowV1[]=[],relief=NATIVE_IMAGE_RELIEF_V1;
 for(const record of nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).values()){
  const shard=nativeImageShardLayoutV1(ports.directory,record);if(!world.mounted(shard.mountPoint))continue;
  let probe=probeNativeImageWritesV1(shard.mountPoint,world.io);
  if(probe.writable&&probe.availableBytes>=relief.floorFreeBytes){rows.push({id:record.id,key:record.key,state:"writable"});continue;}
  const used=ports.measure(shard)?.usedBytes;if(used===undefined){rows.push({id:record.id,key:record.key,state:"writable"});continue;}
  const clamp=nativeImageClampV1({capacityBytes:record.capacityBytes,usedBytes:used,availableBytes:probe.availableBytes});
  if(!clamp.clamped){rows.push({id:record.id,key:record.key,state:"writable"});continue;}
  let shrunk:ShardWritesRowV1["shrunk"];
  try{
   const out=await shrinkNativeImageShardPlannedV1({directory:ports.directory,rule:ports.rule,platform:ports.platform,id:record.id,measure:ports.measure,available:()=>probe.availableBytes,...record.root!==0||ports.measuredNeedBytes===undefined?{}:{measuredNeedBytes:ports.measuredNeedBytes},...ports.holders===undefined?{}:{holders:ports.holders},now:ports.now,lifecycle:ports.lifecycle,lock:ports.lock});
   if(out.kind==="shrunk"){shrunk={fromBytes:out.fromBytes,toBytes:out.capacityBytes,usedBytes:out.usedBytes};probe=probeNativeImageWritesV1(shard.mountPoint,world.io);}
  }catch{}
  if(probe.writable){rows.push({id:record.id,key:record.key,state:shrunk===undefined?"writable":"shrunk",...shrunk===undefined?{}:{shrunk}});continue;}
  const sized=nativeImageShardSizedBytesV1(ports.platform,ports.rule,{needBytes:ports.rule.roots[record.root]!.needBytes,measuredBytes:used});
  rows.push({id:record.id,key:record.key,state:"refuses",facts:{image:record.path,reason:probe.reason??"ENOSPC",capacityBytes:record.capacityBytes,availableBytes:probe.availableBytes,innerFreeBytes:clamp.innerFreeBytes,hostFreeBytes:ports.hostFreeBytes(),targetBytes:nativeImageShrinkV1({capacityBytes:record.capacityBytes,usedBytes:used,sizedBytes:sized,clamped:true}).targetBytes}});
 }
 return Object.freeze(rows);
}
/** 🚧️ Lets a build start only while every mounted shard of the cache root takes writes: repairs the clamped ones (`repairRefusingShardsV1`), reports each shrink in place (`report`) and refuses with the typed bilingual `NativeImageWritesRefusedErrorV1` for the first shard that still refuses, before the first compiler starts instead of half an hour into it. A cache root without images passes. */
export async function requireShardsWritableV1(root:string,options:Readonly<{signal?:AbortSignal;language:"en"|"de";report?:(line:string)=>void;ports?:LaneImagePortsV1;world?:LaneImageWorldV1&Readonly<{io?:NativeImageWritesIoV1}>}>):Promise<readonly ShardWritesRowV1[]>{
 const ports=options.ports??await laneImagePortsV1(root,options.signal),rows=await repairRefusingShardsV1(root,ports,options.world);
 for(const row of rows)if(row.shrunk!==undefined)options.report?.(nativeImageReliefTextV1("shrunk",options.language,{image:row.key,capacity:gib(row.shrunk.fromBytes),target:gib(row.shrunk.toBytes),used:gib(row.shrunk.usedBytes)}));
 const refused=rows.find(row=>row.state==="refuses");if(refused?.facts!==undefined)throw new NativeImageWritesRefusedErrorV1(refused.facts);
 return rows;
}
const gib=(bytes:number):string=>(bytes/1073741824).toFixed(1)+" GiB";

/** 🩹️ After a reboot: mounts every live lane shard again and retires those whose files are gone. */
export async function repairLaneImagesV1(ports:LaneImagePortsV1|undefined,world:LaneImageWorldV1=REAL_WORLD):Promise<Readonly<Record<string,"mounted"|"retired">>>{
 if(ports===undefined||!ports.rule.enabled||!world.mounted(nativeImageShardHomeLayoutV1(ports.directory).mountPoint))return{};
 return repairNativeImageShardsV1({directory:ports.directory,now:ports.now,lifecycle:ports.lifecycle,lock:ports.lock});
}

const CLAIM="native-image-shards";
/** 🔒️ The lock that serialises the births and retirements of the shards of one partition, a claim file below the cache root polled until it is free, so two processes never birth the same lane. */
export function laneImageLockV1(root:string,signal?:AbortSignal):LaneImagePortsV1["lock"]{
 return async body=>{
  const locks=join(root,layout.locks);let claim=tryClaimV1(locks,CLAIM);
  while(claim===undefined){await sleepV1(250,signal);claim=tryClaimV1(locks,CLAIM);}
  try{return await body();}finally{claim.release();}
 };
}
/** 📊️ The sizes a new lane image is sized from: the peak recorded for the lane affinity (workspace and crate set) (it outlives the lanes that reached it) and the sizes the collector recorded for the lanes of that crate set; without evidence for a crate set the single largest size of all lanes of the cache root (a crate set nobody has built yet may be the heaviest one, and a lane image is sparse so room it never uses costs nothing; the 2026-12-08 hub build filled a 12 GiB image sized from the 95th percentile of small lanes), without a crate set the sizes of all lanes; a lane without a record counts nothing. */
export function laneSizesV1(root:string,affinity?:string):readonly number[]{
 const peak=affinity===undefined?undefined:readLanePeaksV1(root)[affinity],own=laneIdsV1(root).filter(id=>{const record=readLaneV1(root,id);return affinity===undefined||laneAffinityV1(record?.workspace,record?.crateKey)===affinity;}).map(id=>readLaneSizeV1(root,id)?.bytes??0),evidence=[...peak===undefined?[]:[peak],...own].filter(bytes=>bytes>0);
 if(evidence.length>0||affinity===undefined)return evidence;
 const others=laneIdsV1(root).map(id=>readLaneSizeV1(root,id)?.bytes??0).filter(bytes=>bytes>0);
 return others.length===0?[]:[Math.max(...others)];
}
/** 📏️ The most bytes one lane of a crate set has held (all lanes without a crate set or evidence for it), from the recorded peak and the sizes the collector recorded (`undefined` while none was measured): the measured need a lane image is sized for and stretched to. */
export function laneMeasuredNeedBytesV1(root:string,affinity?:string):number|undefined{
 const most=Math.max(0,...laneSizesV1(root,affinity));
 return most>0?most:undefined;
}
/** 🧮️ The declared bytes of idle lane images that nothing uses: of a lane shard that no process holds only what it really holds counts against the commitment budget of its root (it can only be written again once a build holds it, and its growth is admitted against the budget then), so a fleet of dead sessions' sparse images does not refuse the lane of a live one. The declared capacity less the larger of the bytes the image holds and the size recorded for its lane; a claimed or live lane counts in full. */
export function laneIdleSlackBytesV1(root:string,directory:string,nowMs:number,measure:(layout:NativeImageShardLayoutV1)=>Readonly<{usedBytes:number}>|undefined=measureNativeImageShardFreeV1):number{
 const locks=join(root,layout.locks);let slack=0;
 for(const record of nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).values()){
  if(record.root!==0||UNIT_CACHE_POLICY_V1.pool.reserved.includes(record.key))continue;
  const paths=lanePathsV1(root,record.key);if(claimHeldV1(locks,"lane-"+record.key)||laneLiveV1(paths,nowMs))continue;
  const used=measure(nativeImageShardLayoutV1(directory,record))?.usedBytes;if(used===undefined)continue;
  slack+=Math.max(0,record.capacityBytes-Math.max(used,readLaneSizeV1(root,record.key)?.bytes??0));
 }
 return slack;
}
/** 🈵️ What a lane whose image is full does next: its image `grows` to `targetBytes` when no build holds it, or stays `capped` for the reason the growth plan names (the cap of the platform, the host keep, the commitment budget). Pure, from the plan of `nativeImageGrowthPlanV1` over the lane's peak. */
export type LaneFullVerdictV1=Readonly<{kind:"grows";targetBytes:number}|{kind:"capped";reason:string}>;
/** 🈵️ Decides the outlook of a full lane image (see `LaneFullVerdictV1`). The peak is the larger of what the image holds and the recorded need, so a lane that reached its capacity always aims above it. */
/** 🧢️ The rule a lane image grows under: its own bound is never above the platform cap, because a lane image above the unmap limit could never return blocks and never be retired; the host ceiling above the cap belongs to a rotatable home image only (`nativeImageGrowCeilingBytesV1`). Pure. */
export function laneGrowthRuleV1<T extends Parameters<typeof nativeImageGrowthPlanV1>[1]>(platform:string,rule:T):T{
 return{...rule,maximumImageBytes:Math.min(rule.maximumImageBytes??Infinity,nativeImageShardCapBytesV1(platform,rule))};
}
export function laneFullVerdictV1(platform:string,rule:Parameters<typeof nativeImageGrowthPlanV1>[1],facts:Readonly<{capacityBytes:number;usedBytes:number;peakBytes:number;hostFreeBytes:number;hostKeepBytes?:number;budgetRoomBytes?:number}>):LaneFullVerdictV1{
 const plan=nativeImageGrowthPlanV1(platform,laneGrowthRuleV1(platform,rule),{capacityBytes:facts.capacityBytes,usedBytes:facts.usedBytes,measuredBytes:Math.max(facts.peakBytes,facts.usedBytes),hostFreeBytes:facts.hostFreeBytes,held:false,...facts.hostKeepBytes===undefined?{}:{hostKeepBytes:facts.hostKeepBytes},...facts.budgetRoomBytes===undefined?{}:{budgetRoomBytes:facts.budgetRoomBytes}});
 return plan.action==="grow"||plan.action==="wait"?{kind:"grows",targetBytes:plan.targetBytes}:{kind:"capped",reason:plan.reason};
}
/** 🔌️ The real ports of a cache root, `undefined` when it has no image to shard (another platform, no home image, no budget, a rule that is off). The rule comes from the repository cache budget, read when needed so the lane module never depends on it statically. */
export async function laneImagePortsV1(root:string,signal?:AbortSignal,commitmentBytes?:number,affinity?:string):Promise<LaneImagePortsV1|undefined>{
 if(process.platform!=="darwin")return undefined;
 const directory=laneImageDirectoryV1(root);if(directory===undefined)return undefined;
 const marker=[".cache","b","r"].join(sep),at=directory.lastIndexOf(sep+marker),state=machineStateDirectoryV1(),declared=state!==undefined&&directory===join(state,"b","r"),workspace=declared?dirname(state):at>=0&&directory.slice(at+1)===marker?directory.slice(0,at):undefined;if(workspace===undefined)return undefined;
 try{
  const{repositoryCacheBudgetV1}=await import("../../../../../💾️storage/🔒️enforcement/📦️budget/🟦️.ts"),{machineHostFloorV1,machinePolicyV1}=await import("../../../../../💾️storage/🧾️ledger/🎚️machine/🟦️.ts"),floor=(total:number)=>machineHostFloorV1(machinePolicyV1(),total),rule=repositoryCacheBudgetV1(workspace).partitions.rust.imageShards;
  if(rule===undefined||!rule.enabled)return undefined;
  const run=createNativeImageExecRunnerV1({maxBuffer:8*1048576,timeout:NATIVE_IMAGE_SHARD_V1.commandMilliseconds,...signal===undefined?{}:{signal}});
  return Object.freeze({directory,rule:rule as NativeImageShardRuleV1,platform:process.platform,hostFreeBytes:()=>{const row=nativeStatfsSyncV1(dirname(directory));return Number(row.bavail)*row.bsize;},hostFreeFloorBytes:()=>{const row=nativeStatfsSyncV1(dirname(directory));return floor(Number(row.blocks)*row.bsize);},...commitmentBytes===undefined?{}:{budgetBytes:()=>commitmentBytes+laneIdleSlackBytesV1(root,directory,Date.now())},hostCommitment:()=>{const row=measureNativeImageCommitmentV1(dirname(directory));return{committedBytes:row.committedBytes,ceilingBytes:row.ceilingBytes};},measuredNeedBytes:()=>laneMeasuredNeedBytesV1(root,affinity),laneSizes:()=>laneSizesV1(root,affinity),holders:async layout=>(await createNativeImageDetachPortV1({cwd:directory,run,sleep:async()=>{}}).holders(layout.mountPoint)).length,holderNames:async layout=>(await createNativeImageDetachPortV1({cwd:directory,run,sleep:async()=>{}}).holders(layout.mountPoint)).slice(0,6).map(row=>row.command+" pid "+row.pid).join(", ")||"none",measure:layout=>{const row=measureNativeImageShardV1(layout);return row&&{usedBytes:row.usedBytes,hostFreeBytes:row.hostFreeBytes};},now:Date.now,lifecycle:createNativeImageShardDarwinLifecycleV1({run}),lock:laneImageLockV1(root,signal)});
 }catch{return undefined;}
}
