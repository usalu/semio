import policyDocument from "./🔣️.json" with {type:"json"};

type TextV1=Readonly<{en:string;de:string}>;
/** 📍️ The placement policy of Cargo lanes: the smallest image a lane is born with, how long a birth waits for room, when an idle home lane is relocated, the ledger image names and the bilingual progress lines.
 * @see ./🧬️schema/🔣️.json */
export type LanePlacementPolicyV1=Readonly<{version:1;minimumBirthBytes:number;birthWaitMilliseconds:number;relocation:Readonly<{idleMilliseconds:number;minimumLaneBytes:number;hostMarginBasisPoints:number;maximumPerPass:number}>;projection:Readonly<{headroomBasisPoints:number}>;fit:Readonly<{containerOverheadBytes:number}>;images:Readonly<{home:string;host:string;separator:string}>;messages:Readonly<Record<"birthWaiting"|"relocated"|"completed"|"restored"|"oversize",TextV1>>}>;
export const LANE_PLACEMENT_POLICY_V1:LanePlacementPolicyV1=policyDocument as LanePlacementPolicyV1;

/** 💬️ Renders one progress line of the placement in one language (`both`: English, then German, as the lane lines of the pool print them). */
export function lanePlacementTextV1(key:keyof LanePlacementPolicyV1["messages"],language:"en"|"de"|"both",values:Readonly<Record<string,string|number>>,policy:LanePlacementPolicyV1=LANE_PLACEMENT_POLICY_V1):string{
 const fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
 return language==="both"?fill(policy.messages[key].en)+" / "+fill(policy.messages[key].de):fill(policy.messages[key][language]);
}

/** 📏️ The capacity a lane image is born with: the wanted capacity (sized from the lane's learned growth) cut down to what the host volume holds free beyond its keep and within the share of its free bytes a shard rule lets one image declare (`reservePercent`), aligned down; `short` when even the smallest birth does not fit or the cut would be below `requiredBytes` (the learned need of the build that asked: a lane is never born smaller than that), so the lane waits for room instead of falling back to the home image. A smaller image grows later in place (its lane is stretched at the next acquisition). Pure and language-agnostic. */
export function laneBirthCapacityV1(input:Readonly<{wantedBytes:number;hostFreeBytes:number;hostKeepBytes:number;reservePercent:number;alignBytes:number;requiredBytes?:number}>,policy:LanePlacementPolicyV1=LANE_PLACEMENT_POLICY_V1):Readonly<{kind:"fit";capacityBytes:number}|{kind:"short";availableBytes:number}>{
 const available=Math.max(0,Math.min(input.hostFreeBytes-input.hostKeepBytes,Math.floor(input.hostFreeBytes*input.reservePercent/100))),fitted=Math.min(input.wantedBytes,Math.floor(available/input.alignBytes)*input.alignBytes);
 return fitted>=Math.max(Math.min(policy.minimumBirthBytes,input.wantedBytes),Math.min(input.requiredBytes??0,input.wantedBytes))&&fitted>0?{kind:"fit",capacityBytes:fitted}:{kind:"short",availableBytes:available};
}

/** 🚦️ What a lane does after its image was asked for: `enter` (it has its image, or the platform has none), `wait` (a fresh lane whose image was refused waits for room without bound, never entering the home image and never failing after hours of work: the room returns when the builds that hold it end) or `fail` (an image that errored, not refused, kept failing past `birthWaitMilliseconds`). A lane that already has files always enters. Pure. */
export function laneBirthVerdictV1(input:Readonly<{outcome:"off"|"home"|"existing"|"grown"|"birth"|"refused"|"failed";fresh:boolean;waitedMilliseconds:number}>,policy:LanePlacementPolicyV1=LANE_PLACEMENT_POLICY_V1):"enter"|"wait"|"fail"{
 if(!input.fresh||(input.outcome!=="refused"&&input.outcome!=="failed"))return"enter";
 return input.outcome==="refused"||input.waitedMilliseconds<policy.birthWaitMilliseconds?"wait":"fail";
}

/** 🚦️ What a new lane of the pool does: `place` (it fits), `wait` (it fits alone but not beside the running lanes, which release their bytes when they end) or `refuse` (it can never fit); `reserveBytes` is what the volume must keep beside it. Pure; equal to `room_verdict` of the native lane pool.
 * @see ../../../../../../../../🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs */
export function lanePoolVerdictV1(input:Readonly<{wantedBytes:number;keptBytes:number;reclaimableBytes:number;capacityBytes:number;freeBytes:number|null;reserveBytes?:number}>):"place"|"wait"|"refuse"{
 if(input.wantedBytes===0)return"place";
 const demand=input.wantedBytes+(input.reserveBytes??0);
 if(input.wantedBytes>input.capacityBytes||(input.freeBytes!==null&&demand>input.freeBytes+input.keptBytes+input.reclaimableBytes))return"refuse";
 if(input.keptBytes+input.wantedBytes>input.capacityBytes||(input.freeBytes!==null&&demand>input.freeBytes+input.reclaimableBytes))return"wait";
 return"place";
}

/** ⏳️ What a running lane is still expected to write: the final size it is expected to reach less what it already holds, the larger of its last recorded size and a live measure; never below 0. Pure; equal to `owed_bytes` of the native lane pool.
 * @see ../../../../../../../../🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs */
export function laneOwedBytesV1(input:Readonly<{expectedBytes:number;recordedBytes?:number;writtenBytes?:number}>):number{
 return Math.max(0,input.expectedBytes-Math.max(input.recordedBytes??0,input.writtenBytes??0));
}

/** 💽️ The room of the pool on the host disk by a publication of the disk warden: its free bytes and the hard watermark the disk recovery keeps free; `undefined` when the publication is older (or newer) than `staleMilliseconds` or lacks a number. Pure; equal to `host_disk_of` of the native lane pool.
 * @see ../../../../../../../../🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🚦️host-room/🐍️.py */
export function laneHostDiskV1(publication:Readonly<{atMs?:unknown;volume?:{freeBytes?:unknown};thresholds?:{hardBytes?:unknown}}>,nowMs:number,staleMilliseconds:number):Readonly<{freeBytes:number;floorBytes:number}>|undefined{
 const at=publication.atMs,free=publication.volume?.freeBytes,floor=publication.thresholds?.hardBytes;
 if(![at,free,floor].every(value=>Number.isSafeInteger(value))||Math.abs(nowMs-(at as number))>staleMilliseconds)return undefined;
 return{freeBytes:free as number,floorBytes:floor as number};
}

/** 🧵️ What a lane does with the aside directory of an interrupted move: `none` without one, `complete` it into the image when the image exists or can be made, `restore` it into the lane directory otherwise; never rebuilt from scratch. Pure. */
export function laneAsideActionV1(input:Readonly<{asideExists:boolean;imageReady:boolean}>):"none"|"complete"|"restore"{
 return!input.asideExists?"none":input.imageReady?"complete":"restore";
}

/** 🚚️ One lane as the relocation sees it. */
export type LanePlacementLaneV1=Readonly<{id:string;bytes:number;lastUsedMs:number;live:boolean;claimed:boolean;queued:boolean;inShard:boolean;aside:boolean}>;
/** 🚚️ The lanes of the home image to relocate into their own image now, in this order: the lane `own` of the command that is about to take it (it holds the claim, so being queued never excludes it; it needs only to be unused), then the other idle lanes: quiet (no marker, claim or pending aside; a queued reservation of their workspace too unless `pressure`, when the home image is short and only moving lanes out of it frees room) for the idle time, at least the minimum size, largest first, at most `maximumPerPass` of them. Every pick must fit the host room (its bytes plus the margin, since the home image gives no block back). Pure.
 * @see ../🧬️schema/🔣️.json */
export function laneRelocationPickV1(input:Readonly<{lanes:readonly LanePlacementLaneV1[];nowMs:number;hostFreeBytes:number;hostKeepBytes:number;own?:string;pressure?:boolean}>,policy:LanePlacementPolicyV1=LANE_PLACEMENT_POLICY_V1):readonly string[]{
 const rule=policy.relocation,unused=(lane:LanePlacementLaneV1)=>!lane.inShard&&!lane.aside&&!lane.live&&!lane.claimed;
 const own=input.lanes.filter(lane=>lane.id===input.own&&unused(lane)),others=input.lanes.filter(lane=>lane.id!==input.own&&unused(lane)&&(input.pressure===true||!lane.queued)&&lane.bytes>=rule.minimumLaneBytes&&input.nowMs-lane.lastUsedMs>=rule.idleMilliseconds).sort((a,b)=>b.bytes-a.bytes||(a.id<b.id?-1:1));
 let room=Math.max(0,input.hostFreeBytes-input.hostKeepBytes),taken=0;const picked:string[]=[];
 for(const lane of[...own,...others]){
  if(lane.id!==input.own&&taken>=rule.maximumPerPass)break;
  const need=Math.ceil(Math.max(lane.bytes,lane.id===input.own?rule.minimumLaneBytes:0)*(10000+rule.hostMarginBasisPoints)/10000);
  if(need>room)continue;
  picked.push(lane.id);room-=need;if(lane.id!==input.own)taken++;
 }
 return Object.freeze(picked);
}

/** 🚨️ Whether a command waits on the home image for room that its own lane occupies: the free bytes of the home image less what the commands ahead still take are below the hard mark plus the command's need. `missingBytes` is the shortfall. Pure. */
export function laneHomeShortV1(input:Readonly<{freeBytes:number;aheadBytes:number;hardBytes:number;needBytes:number}>):Readonly<{short:boolean;missingBytes:number}>{
 const missing=Math.max(0,input.hardBytes+input.needBytes-(input.freeBytes-input.aheadBytes));
 return{short:missing>0,missingBytes:missing};
}

/** 🧭️ The idle lane of a workspace a command will take: the most recently used lane that nobody holds. Pure. */
export function laneOfWorkspaceV1<Lane extends Readonly<{id:string;workspace?:string;lastUsedMs:number;claimed:boolean}>>(lanes:readonly Lane[],workspace:string):Lane|undefined{
 return lanes.filter(lane=>lane.workspace===workspace&&!lane.claimed).sort((a,b)=>b.lastUsedMs-a.lastUsedMs||(a.id<b.id?-1:1))[0];
}

/** 🖼️ The disk image a command grows, as the ledger keys it: the image of the lane it will take (the most recently used idle lane of its workspace: `rust/<id>` for a lane with its own image, `rust` for one in the home image), the host volume (`host`) when it will need a new lane because none of its workspace is idle, so one lane filling its image never holds back the others. Pure. */
export function laneDiskImageV1(input:Readonly<{lanes:readonly Readonly<{id:string;workspace?:string;lastUsedMs:number;claimed:boolean;inShard:boolean}>[];workspace:string}>,policy:LanePlacementPolicyV1=LANE_PLACEMENT_POLICY_V1):string{
 const idle=laneOfWorkspaceV1(input.lanes,input.workspace);
 return idle===undefined?policy.images.host:idle.inShard?policy.images.home+policy.images.separator+idle.id:policy.images.home;
}

/** 📈️ The free bytes a lane image must hold for the command that takes it: the larger of the minimum the caller requires and the projection of its ledger row (history per key) raised by the headroom. A new image is born for it and an existing one is stretched to it while nothing holds the image (macOS refuses to resize an attached image, so this is the point where a shard can grow); the image is then never the binding limit while the host has room. Never enforced as a minimum of free space. Pure.
 * @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🟦️.ts */
export function laneProjectedMinimumBytesV1(input:Readonly<{minimumFreeBytes?:number;projectedBytes?:number}>,policy:LanePlacementPolicyV1=LANE_PLACEMENT_POLICY_V1):number|undefined{
 const projected=input.projectedBytes===undefined?0:Math.ceil(input.projectedBytes*(10000+policy.projection.headroomBasisPoints)/10000),most=Math.max(input.minimumFreeBytes??0,projected);
 return most>0?most:undefined;
}

/** 🧮️ Whether a build whose learned need is `needBytes` may start in a lane with `freeBytes` left after its idle units were pruned, when the largest image a lane can live in is `maximumBytes`: `fit` (start), `move` (the lane lacks room but an emptier or larger image holds it: take or birth that one, or wait) or `oversize` (no image can hold it, it would stop mid-way: refuse now). Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function laneFitVerdictV1(input:Readonly<{needBytes:number;freeBytes:number;maximumBytes:number}>,policy:LanePlacementPolicyV1=LANE_PLACEMENT_POLICY_V1):"fit"|"move"|"oversize"{
 if(input.needBytes<=input.freeBytes)return "fit";
 return input.needBytes>input.maximumBytes-policy.fit.containerOverheadBytes?"oversize":"move";
}
/** 🖥️ What the commands queued before one command still take from the HOST through other images: the projections of their rows on every other image, less what they already grew (`observedBytes`), since a shard image is sparse and all of them draw on the same host volume. Pure. */
export function laneHostAheadV1(input:Readonly<{rows:readonly Readonly<{id:string;image:string;atMs:number;projectedBytes:number;observedBytes?:number}>[];self:Readonly<{id:string;image:string;atMs:number}>}>):number{
 let sum=0;
 for(const row of input.rows)if(row.id!==input.self.id&&row.image!==input.self.image&&(row.atMs<input.self.atMs||row.atMs===input.self.atMs&&row.id<input.self.id))sum+=Math.max(0,row.projectedBytes-(row.observedBytes??0));
 return sum;
}
