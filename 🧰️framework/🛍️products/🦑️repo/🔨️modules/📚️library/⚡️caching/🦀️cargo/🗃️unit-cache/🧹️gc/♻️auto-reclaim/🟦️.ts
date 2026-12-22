import {dirname,join,basename} from "node:path";
import {cacheLedgerV1,cacheReclaimShareBytesV1} from "../../../../💾️storage/🧾️ledger/🟦️.ts";
import {gcNeedBytesV1,hostReliefNeedBytesV1,measureVolumeV1,type VolumeFactsV1} from "../🟦️.ts";
import {collectIncrementalV1,type IncrementalLockPortV1} from "../🌱️incremental/🟦️.ts";
import {collectNativeCargoOrZeroV1,requestNativeReclaimV1,type NativeCargoRunV1,type NativeReclaimResultV1,type NativeReclaimRunV1} from "../🦀️native/🟦️.ts";
import {collectIdleLanesV1} from "../🧵️lanes/🟦️.ts";
import {compilerActiveAboveV1,compilerActiveInLaneV1,type CompilerGuardPortsV1} from "../🛡️compilers/🟦️.ts";
import type {ProfileLeasePortV1,ProfileLivePortV1} from "../🧱️units/🟦️.ts";
import type {CargoGcControlV1} from "../📏️tree/🟦️.ts";
import {reclaimSealedModulesV1} from "../../🏛️seal/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseCachingV1 } from "../../../../📖️texts/🟦️.ts";

const policy=schema.definitions.Policy.const,messages=schema.definitions.Messages.const;
/** 📐️ What this side still declares of the automatic reclaim of the Rust compiler image: the claim name of the foreground collection. The rest of its policy (due rule, join, cooldown, phase, stamp, kick) is owned by the native area.
 * @see ./🧬️schema/🔣️.json
 * @see ../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json */
export const RUST_IMAGE_RECLAIM_POLICY_V1=policy;

/** 🚰️ The free space below which the image is reclaimed and the free space the reclaim works up to. */
export type RustImageReclaimRuleV1=Readonly<{softAvailableBytes:number;targetAvailableBytes:number}>;
/** 🌱️ The held-unit ports of the collectors; tests replace them, production uses the compiler locks and build leases. */
export type RustImageHeldPortsV1=Readonly<{lock?:IncrementalLockPortV1;leases?:ProfileLeasePortV1;live?:ProfileLivePortV1}>;

/** 📜️ The soft and target available bytes the ledger declares for the Rust image (`cargo-store`) on an image of this volume: a share of the volume, because the images of the fleet differ in size. */
export function rustImageReclaimRuleV1(volumeBytes:number):RustImageReclaimRuleV1{
 const area=cacheLedgerV1().areas.find(row=>row.id==="cargo-store");
 if(area?.reclaimShare)return cacheReclaimShareBytesV1(area.reclaimShare,volumeBytes);
 if(area?.reclaim)return area.reclaim;
 throw refuseCachingV1("invalid","cargo.rust-image-reclaim-rule-required-in-the");
}

/** 📏️ Resolves native admission thresholds from the measured destination and its admitted envelope. */
export function rustImageAdmissionReclaimRuleV1(capacityBytes:number,volume:VolumeFactsV1):RustImageReclaimRuleV1|undefined{
 if(volume.unmeasured)return undefined;
 if(!Number.isSafeInteger(capacityBytes)||capacityBytes<0||!Number.isSafeInteger(volume.volumeBytes)||volume.volumeBytes<1)throw refuseCachingV1("invalid","cargo.rust-image-reclaim-rule-required-in-the");
 return rustImageReclaimRuleV1(capacityBytes===0?volume.volumeBytes:Math.min(capacityBytes,volume.volumeBytes));
}

/** 🌱️ Collects (or, in a dry run, only reports) what the Rust image can give back, least recently used first: the compiler temporaries of the lanes (garbage nothing reads; the files untouched for the stale age always go, the younger ones only under need, a dry run always reports them all), then the Cargo incremental sessions, then the component runs a newer run supersedes, then the stale build units, then the target directories tickets left that no build has written to for a day, then the idle compiler lanes (see `collectIdleLanesV1`, which hold most of the bytes), each stage only as far as the need is not met. The lane stage also answers what the host volume lacks to its relief mark (`hostReliefNeedBytesV1`): the images are sparse files on it, so no share of an image shows that need and only a lane retired whole gives its blocks back. Lock-aware: a unit a running build holds is never removed. It frees the most of the pressure rule of the image, the machine quota and the demand, measured by `measure`. Returns the collectors’ total reported allocated bytes removed, or planned when dry-running. Shared by `repo cache gc` and the automatic reclaim. */
export async function collectRustImageV1(store:string,options:Readonly<{dryRun:boolean;language:"en"|"de";demandBytes:number;quotaBytes:number;measure:()=>VolumeFactsV1;control:(collector:string)=>CargoGcControlV1;write:(line:string)=>void;compilers?:CompilerGuardPortsV1;host?:()=>Readonly<{freeBytes:number;totalBytes:number}>|undefined;native?:NativeCargoRunV1}&RustImageHeldPortsV1>):Promise<number>{
 const{dryRun,measure,quotaBytes,demandBytes}=options,guard=options.compilers??{},laneActive=(lane:string)=>compilerActiveInLaneV1(store,lane,guard),pathActive=(path:string)=>compilerActiveAboveV1(store,path,guard),volume=measure(),need=Math.max(gcNeedBytesV1(volume.volumeBytes,volume.freeBytes),quotaBytes,demandBytes),report={language:options.language,write:options.write},held={lock:options.lock,leases:options.leases,live:options.live};
 const hostNeed=()=>{const host=options.host?.();return host===undefined?0:hostReliefNeedBytesV1(host.freeBytes,host.totalBytes);};
 const remaining=(planned:number):number=>{if(dryRun)return Math.max(0,need-planned);const now=measure(),gained=now.freeBytes-volume.freeBytes;return Math.max(gcNeedBytesV1(now.volumeBytes,now.freeBytes),quotaBytes-gained,demandBytes-gained,0);};
 const native=await collectNativeCargoOrZeroV1(store,{dryRun,needBytes:need,signal:options.control("native").signal,write:options.write,run:options.native});
 const afterNative=dryRun?volume:measure(),needSessions=remaining(native);
 const sessions=await collectIncrementalV1(store,{dryRun,volumeBytes:volume.volumeBytes,needBytes:()=>needSessions,satisfied:()=>needSessions>0&&measure().freeBytes-afterNative.freeBytes>=needSessions,report,lock:held.lock,compilerActive:pathActive,...options.control("incremental")});
 const needLanes=Math.max(hostNeed(),remaining(native+sessions.freedBytes));
 const lanes=await collectIdleLanesV1(join(store,"u"),{dryRun,needBytes:()=>needLanes,compilerActive:laneActive,report,...options.control("lanes")});
 const reclaimed=native+sessions.freedBytes+(lanes?.freedBytes??0),needSeals=demandBytes>0?remaining(reclaimed):0;
 if(needSeals===0)return reclaimed;
 const seals=await reclaimSealedModulesV1(join(store,"u"),{dryRun,needBytes:needSeals,...report,...options.control("sealed-wrappers")});
 return reclaimed+seals.freedBytes;
}

/** 💬️ One operator message with its placeholders filled. */
export function autoReclaimTextV1(kind:keyof typeof messages,parameters:Readonly<Record<string,string|number>>,language:"en"|"de"):string{return messages[kind][language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(parameters[name]??""));}

/** 🏁️ How one request ended (see [`NativeReclaimResultV1`]). */
export type RustImageReclaimResultV1=NativeReclaimResultV1;
/** 🔌️ What a request needs from outside the module: the root, the measure of the image and the rule of the ledger for its size; everything else is native. */
export type RustImageReclaimRequestV1=Readonly<{root:string;capacityBytes:number;rule:RustImageReclaimRuleV1|((volumeBytes:number)=>RustImageReclaimRuleV1);language:"en"|"de";report:(line:string)=>void;signal?:AbortSignal;measure?:(root:string,capacityBytes:number)=>VolumeFactsV1;reclaim?:NativeReclaimRunV1}>;

/** 🚰️ Reclaims the Rust image once when its available space fell below the soft threshold of the ledger. The native area owns the cross-process claim, the bounded join, the cooldown, the collection and the in-place kick; this side measures the image (honestly) and resolves the rule of the ledger. A request whose root is not a unit cache root `u` is not due. */
export function requestRustImageReclaimV1(options:RustImageReclaimRequestV1):Promise<RustImageReclaimResultV1>{
 if(basename(options.root)!=="u")return Promise.resolve({outcome:"not-due",availableBytes:0,freedBytes:0});
 const measure=options.measure??measureVolumeV1,rule=typeof options.rule==="function"?options.rule:()=>options.rule as RustImageReclaimRuleV1;
 return requestNativeReclaimV1(dirname(options.root),{language:options.language,measure:()=>measure(options.root,options.capacityBytes),rule,report:options.report,signal:options.signal,run:options.reclaim});
}
