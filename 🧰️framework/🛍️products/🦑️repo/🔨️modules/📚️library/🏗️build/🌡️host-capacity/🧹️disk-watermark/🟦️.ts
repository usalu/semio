import {readFileSync} from "node:fs";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {bindCatalogV1,handleTextV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import policyDocument from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 📏️ One watermark rule: the free bytes below which it fires and the percent of the volume that bounds it on a small volume. */
export type DiskWatermarkRuleV1=Readonly<{bytes:number;percent:number}>;
/** 🖥️ The three rules of one platform: the soft watermark, the hard watermark and the hysteresis a level needs to be left again. */
export type DiskWatermarkPlatformV1=Readonly<{soft:DiskWatermarkRuleV1;hard:DiskWatermarkRuleV1;hysteresis:DiskWatermarkRuleV1}>;
/** 🪜️ How one level reclaims: the ledger areas its `repo cache gc` is limited to (none: the whole machine) and the areas the whole-machine run leaves out (`--except`), the least it asks to free, and the pauses after a run that freed little (`cooldown`) or enough (`settle`). */
/** 🎭️ What this machine is to the fleet: only a machine whose origin record holds the admin key is the coordinator; every other machine, and one whose record cannot be read, is a worker. */
export type DiskWatermarkRoleV1="coordinator"|"worker";

export type DiskWatermarkLevelPolicyV1=Readonly<{areas:readonly string[];excludedAreas:readonly string[];priority:"batch"|"interactive";minimumReclaimBytes:number;cooldownMilliseconds:number;settleMilliseconds:number;runMaximumMilliseconds:number}>;
/** 📐️ The authored policy of the disk watermarks. @see ./🧬️schema/🔣️.json */
export type DiskWatermarkPolicyV1=Readonly<{version:1;reclaimMode:"observe"|"enforce";priorityEnvironment:string;escalateStallMilliseconds:number;failureMaximumMilliseconds:number;unmanaged:Readonly<{roots:readonly string[];refreshMilliseconds:number;maximum:number;minimumBytes:number}>;alignBytes:number;platforms:Readonly<Record<"darwin"|"linux"|"win32",DiskWatermarkPlatformV1>>;levels:Readonly<Record<"soft"|"hard",DiskWatermarkLevelPolicyV1>>;usefulBytes:number;lineMaximumCharacters:number;images:DiskImagePolicyV1;state:Readonly<{file:string;leaseFile:string;staleMilliseconds:number;overrideReadMilliseconds:number}>;admission:Readonly<{heavyOperations:readonly string[];heavyTargetPattern:string;pollMilliseconds:number;progressMilliseconds:number;startGraceMilliseconds:number;maximumWaitMilliseconds:number;hostEmergencyBytes:number}>;inodes:DiskInodePolicyV1;floor:DiskFloorPolicyV1;workerBuildCaches:boolean;workerAreas:readonly string[]}>;
/** 📇️ The inode (file slot) watermarks: the hard mark is the larger of `hard.files` and `hard.percent` of the volume, capped at `maximumPercent`; the soft mark is `softMultiplier` times it; a level is left again `hysteresisPercentOfHard` percent of the hard mark above its mark; a heavy command needs `heavyNeedFiles` more; an inode-driven reclaim runs `repo cache gc --resource=inodes --reclaim=<files>` on `areas` for at least `minimumReclaimFiles` file slots, and counts as useful when it freed `usefulFiles`. */
/** 🛟️ The floor policy: below `engageBelow` (a share of the volume, clamped) of free host space the share `lookaheadSharePercent` of the host blocks the cache images may still claim (capped at `lookaheadMaximum`, also a clamped share of the volume) is counted as already spent, and a compaction runs before any eviction when `compactBeforeEvict`. */
export type DiskVolumeScaledBytesV1=Readonly<{basisPoints:number;minimumBytes:number;maximumBytes:number}>;
export type DiskFloorPolicyV1=Readonly<{engageBelow:DiskVolumeScaledBytesV1;lookaheadSharePercent:number;lookaheadMaximum:DiskVolumeScaledBytesV1;compactBeforeEvict:boolean;sparseImages:readonly Readonly<{id:string;backing:string;mount:string}>[]}>;

export type DiskInodePolicyV1=Readonly<{hard:Readonly<{files:number;percent:number}>;maximumPercent:number;softMultiplier:number;hysteresisPercentOfHard:number;heavyNeedFiles:number;areas:readonly string[];minimumReclaimFiles:number;usefulFiles:number}>;
/** 🖼️ The watermarks of the cache images (fixed-size containers the build writes into), as shares of an image's capacity, which images are watched, which ledger areas reclaim inside one, when a compaction gives host bytes back, and the compaction command. */
export type DiskImagePolicyV1=Readonly<{partitions:readonly string[];soft:DiskWatermarkRuleV1;hard:DiskWatermarkRuleV1;hysteresis:DiskWatermarkRuleV1;areas:Readonly<Record<string,readonly string[]>>;compactMinimumBytes:number;compactMinimumPercent:number;compactArguments:readonly string[];compactRunMaximumMilliseconds:number;growTargets:Readonly<Record<string,string>>;growEnvironment:string}>;
/** 🖼️ What one cache image says: its capacity, the bytes free inside it and the bytes the host holds for it (a sparse image keeps blocks the files inside no longer use). */
export type DiskImageFactsV1=Readonly<{id:string;partition?:string;capacityBytes:number;freeBytes:number;allocatedBytes?:number}>;
/** 🎯️ What a reclaim works on: the host volume, the inside of one image, a compaction that gives an image's unused host blocks back, or a growth of the image in place. */
export type DiskWatermarkScopeV1="host"|"image"|"compact"|"grow";
/** 🌡️ How low the free space of the volume is: fine, below the soft watermark, below the hard watermark. */
export type DiskWatermarkLevelV1="ok"|"soft"|"hard";
/** 🎚️ What a machine replaces of a rule (the machine budget file, key `diskWatermarks`); `enabled: false` switches the reclaim off. */
export type DiskWatermarkOverrideV1=Readonly<{enabled?:boolean;soft?:Partial<DiskWatermarkRuleV1>;hard?:Partial<DiskWatermarkRuleV1>;hysteresis?:Partial<DiskWatermarkRuleV1>;images?:Readonly<{soft?:Partial<DiskWatermarkRuleV1>;hard?:Partial<DiskWatermarkRuleV1>;hysteresis?:Partial<DiskWatermarkRuleV1>}>}>;
/** 🧮️ The watermarks of one volume in free bytes; the target is where a reclaim works up to. */
export type DiskWatermarkMarksV1=Readonly<{softBytes:number;hardBytes:number;hysteresisBytes:number;targetBytes:number}>;
/** 🌡️ What the volume says: its mount, size and free bytes. */
export type DiskWatermarkFactsV1=Readonly<{partition:string;totalBytes:number;freeBytes:number;totalFiles?:number;freeFiles?:number;hostBound?:boolean}>;
/** 📇️ The inode watermarks of one volume in free file slots. */
export type DiskInodeMarksV1=Readonly<{softFiles:number;hardFiles:number;hysteresisFiles:number}>;
/** 🧲️ What drives a level: the free bytes or the free file slots (inodes). */
export type DiskWatermarkDriverV1="bytes"|"inodes";
/** 🏁️ How a reclaim ended: it freed enough, it freed too little, it failed, it was cancelled, or a harder one replaced it. */
export type DiskWatermarkOutcomeV1="reclaimed"|"futile"|"failed"|"cancelled"|"escalated";
/** 🧠️ What the decision remembers between two ticks: the level, the reclaim that runs and the one that ended last. */
export type DiskWatermarkMemoryV1=Readonly<{level:DiskWatermarkLevelV1;running?:Readonly<{level:"soft"|"hard";scope:DiskWatermarkScopeV1;startedMs:number;startFreeBytes:number;reclaimBytes:number}>;last?:Readonly<{level:"soft"|"hard";endedMs:number;freedBytes:number;outcome:DiskWatermarkOutcomeV1}>}>;
/** ⚖️ The verdict of one tick: nothing to do, start a reclaim, only report it (observe mode), wait for the cool-down, or replace the running soft reclaim by a hard one. */
export type DiskWatermarkDecisionV1=Readonly<{level:DiskWatermarkLevelV1;driver:DiskWatermarkDriverV1;action:"none"|"start"|"observe"|"cool"|"escalate";start?:"soft"|"hard";untilMs?:number}>;
/** 📦️ A sealed demand for the lease-owning disk warden. */
export type DiskReliefRequestV1=Readonly<{version:1;scope:string;targetFreeBytes:number}>;
/** 🔖 A live warden's birth time and the exact physical scope it offers to serve. */
export type DiskReliefAuthorityV1=Readonly<{version:1;scope:string;pid:number;birthMs:number;atMs:number;targetBytes:number}>;

/** 🧱️ A machine whose disk is below a watermark while the last host pass found nothing the product may remove and nothing changed since: the level, when the streak began, the futile passes, when the next pass runs, and the one thing that could help (the build images with their allocated bytes: they are no cache a worker collects, so freeing them needs a decision by a person). */
export type DiskWatermarkStuckV1=Readonly<{level:"soft"|"hard";sinceMs:number;passes:number;nextMs:number;help?:Readonly<{kind:"build-images";bytes:number}>}>;
/** 📋️ The state the warden publishes for `repo capacity status` and the heavy admissions (schema `State`). */
export type DiskWatermarkStateV1=Readonly<{version:1;atMs:number;pid:number;mode:"observe"|"enforce";enabled:boolean;platform:string;source:"default"|"machine-file";level:DiskWatermarkLevelV1;driver?:DiskWatermarkDriverV1;volume?:DiskWatermarkFactsV1;thresholds?:Readonly<{softBytes:number;hardBytes:number;targetBytes:number;softFiles?:number;hardFiles?:number}>;gc:Readonly<{state:"idle"|"running"|"cooling";level?:"soft"|"hard";scope?:DiskWatermarkScopeV1;image?:string;startedMs?:number;startFreeBytes?:number;reclaimBytes?:number;arguments?:readonly string[];progress?:string;nextMs?:number}>;last?:Readonly<{level:"soft"|"hard";scope?:DiskWatermarkScopeV1;image?:string;startedMs:number;endedMs:number;outcome:DiskWatermarkOutcomeV1;exitCode?:number|null;freedBytes:number;freedFiles?:number}>;images?:readonly Readonly<{id:string;partition?:string;capacityBytes:number;freeBytes:number;allocatedBytes?:number;reclaimableBytes?:number;level:DiskWatermarkLevelV1;softBytes?:number;hardBytes?:number}>[];unmanaged?:readonly Readonly<{path:string;bytes:number}>[];floor?:Readonly<{lookaheadBytes:number}>;backoff?:readonly Readonly<{key:string;passes:number;untilMs:number}>[];stuck?:DiskWatermarkStuckV1;counters:Readonly<{started:number;escalated:number;cancelled:number;failed:number;futile:number}>}>;
/** 🌐️ The language of a line: one of the two, or both for a log that whoever opens it reads. */
export type DiskWatermarkLanguageV1="en"|"de"|"both";

const document=schema as unknown as Readonly<Record<string,unknown>>;
const MESSAGES=bindCatalogV1("disk-watermark",schema.$defs.Messages.const);
const valid=(shape:unknown,value:unknown):boolean=>validateJsonSchemaSubset(shape as never,value,document as never).length===0;
const refuse=(key:string,values:Readonly<Record<string,string|number>>={}):never=>{throw Error(diskWatermarkTextV1(key,"both",values));};

/** 📋️ Checks a bounded demand against the authored closed schema. */
export const isDiskReliefRequestV1=(value:unknown):value is DiskReliefRequestV1=>valid(schema.$defs.ReliefRequest,value);

/** 🛂 Checks the live owner's private offer against the closed authority schema. */
export const isDiskReliefAuthorityV1=(value:unknown):value is DiskReliefAuthorityV1=>valid(schema.$defs.ReliefAuthority,value);

/** 🚪️ What the warden recorded about the installed dispatcher: the verified path or the finding that none is known. */
export type DiskWatermarkDispatcherV1=Readonly<{version:1;atMs:number;dispatcher:string}|{version:1;atMs:number;finding:"dispatcher-missing"}>;

/** 📋️ Checks the dispatcher record against the closed authored schema. */
export const isDiskWatermarkDispatcherV1=(value:unknown):value is DiskWatermarkDispatcherV1=>valid(schema.$defs.Dispatcher,value);

/** 📍️ The file of the dispatcher record beside the state of the watermark. */
export const DISK_WATERMARK_DISPATCHER_FILE_V1="disk-watermark.dispatcher.json";

/** 🗣️ One line of the catalog in the language asked for. */
export function diskWatermarkTextV1(key:string,language:DiskWatermarkLanguageV1,values:Readonly<Record<string,string|number>>={}):string{
 return language==="both"?handleTextV1(MESSAGES,key,"en",values)+" / "+handleTextV1(MESSAGES,key,"de",values):handleTextV1(MESSAGES,key,language,values);
}

/** 🧱️ One line about a stuck disk in the language asked for (both: English, then German): the values of the line and the help of the state, the build images with their bytes or the plain fact that no cache of this machine could free space. */
export function diskWatermarkStuckTextV1(key:string,language:DiskWatermarkLanguageV1,stuck:DiskWatermarkStuckV1,values:Readonly<Record<string,string|number>>={}):string{
 const one=(code:"en"|"de")=>handleTextV1(MESSAGES,key,code,{...values,help:handleTextV1(MESSAGES,stuck.help===undefined?"stuck.help.none":"stuck.help."+stuck.help.kind,code,{bytes:formatDiskBytesV1(stuck.help?.bytes??0)})});
 return language==="both"?one("en")+" / "+one("de"):one(language);
}

/** ✅️ Validates the policy: closed schema and, on every platform, a hard watermark strictly below the soft one in bytes and in percent. */
export function readDiskWatermarkPolicyV1(value:unknown):DiskWatermarkPolicyV1{
 if(!valid(document,value))throw refuseBuildV1("invalid","host-capacity.disk-watermark-policy-invalid",{detail:JSON.stringify(validateJsonSchemaSubset(document as never,value,document as never)[0])});
 const policy=value as DiskWatermarkPolicyV1;
 for(const [name,platform] of Object.entries(policy.platforms))if(platform.hard.bytes>=platform.soft.bytes||platform.hard.percent>=platform.soft.percent)throw refuseBuildV1("invalid","host-capacity.disk-watermark-order-invalid",{name:String(name)});
 return Object.freeze(policy);
}
/** 📐️ The authored policy, validated. */
export const DISK_WATERMARK_POLICY_V1:DiskWatermarkPolicyV1=readDiskWatermarkPolicyV1(policyDocument);

/** 🧮️ A rule in free bytes on a volume of this size: its bytes, but on a small volume no more than its percent of the volume (aligned down, never below one alignment step); without a known size its bytes. */
export function diskWatermarkRuleBytesV1(rule:DiskWatermarkRuleV1,totalBytes:number|undefined,alignBytes:number=DISK_WATERMARK_POLICY_V1.alignBytes):number{
 if(totalBytes===undefined||!(totalBytes>0))return rule.bytes;
 return Math.min(rule.bytes,Math.max(alignBytes,Math.floor(totalBytes*rule.percent/(100*alignBytes))*alignBytes));
}

/** 🎚️ Reads the `diskWatermarks` of the machine budget file text (`undefined` when the file or the key is absent); a value the schema refuses is answered as an error text, never thrown. */
export function readDiskWatermarkOverrideV1(fileText:string|undefined):Readonly<{value?:DiskWatermarkOverrideV1;error?:string}>{
 if(fileText===undefined)return{};
 let parsed:unknown;
 try{parsed=JSON.parse(fileText);}catch{return{};}
 const found=typeof parsed==="object"&&parsed!==null?(parsed as Record<string,unknown>).diskWatermarks:undefined;
 if(found===undefined)return{};
 const errors=validateJsonSchemaSubset(schema.$defs.Override as never,found,document as never);
 return errors.length>0?{error:String(errors[0])}:{value:found as DiskWatermarkOverrideV1};
}

/** 🧭️ The watermarks of a volume on a platform with the machine's replacements: each rule is merged key by key, the hard watermark must stay below the soft one (refused in both languages otherwise); the target is the soft watermark plus the hysteresis. */
export function resolveDiskWatermarksV1(input:Readonly<{platform:string;totalBytes?:number;override?:DiskWatermarkOverrideV1;policy?:DiskWatermarkPolicyV1}>):DiskWatermarkMarksV1{
 const policy=input.policy??DISK_WATERMARK_POLICY_V1,base=policy.platforms[input.platform as "darwin"]??policy.platforms.linux,merged=(name:"soft"|"hard"|"hysteresis"):DiskWatermarkRuleV1=>({...base[name],...input.override?.[name]});
 const bytes=(name:"soft"|"hard"|"hysteresis")=>diskWatermarkRuleBytesV1(merged(name),input.totalBytes,policy.alignBytes),hardBytes=bytes("hard"),hysteresisBytes=bytes("hysteresis");let softBytes=bytes("soft");
 if(hardBytes>=softBytes&&input.override===undefined)softBytes=hardBytes+policy.alignBytes;
 if(hardBytes>=softBytes)refuse("overrideOrder",{hard:formatDiskBytesV1(hardBytes),soft:formatDiskBytesV1(softBytes)});
 return Object.freeze({softBytes,hardBytes,hysteresisBytes,targetBytes:softBytes+hysteresisBytes});
}

/** 📇️ The inode watermarks of a volume with `totalFiles` file slots: hard is the larger of its files and its percent of the volume, capped at `maximumPercent`; soft is `softMultiplier` times hard (never above the volume); the hysteresis is a share of hard. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/📇️inodes.py */
export function diskInodeMarksV1(totalFiles:number,policy:DiskWatermarkPolicyV1=DISK_WATERMARK_POLICY_V1):DiskInodeMarksV1{
 const rules=policy.inodes,hardFiles=Math.min(Math.max(rules.hard.files,Math.ceil(totalFiles*rules.hard.percent/100)),Math.max(1,Math.floor(totalFiles*rules.maximumPercent/100)));
 return Object.freeze({hardFiles,softFiles:Math.min(totalFiles,hardFiles*rules.softMultiplier),hysteresisFiles:Math.floor(hardFiles*rules.hysteresisPercentOfHard/100)});
}

/** 📇️ The level of the volume by its free file slots, with the same hysteresis as the bytes; a volume without an inode table is never short of them. */
export function diskInodeLevelV1(freeFiles:number|undefined,marks:DiskInodeMarksV1|undefined,previous:DiskWatermarkLevelV1):DiskWatermarkLevelV1{
 if(freeFiles===undefined||marks===undefined)return"ok";
 if(freeFiles<marks.hardFiles||previous==="hard"&&freeFiles<marks.hardFiles+marks.hysteresisFiles)return"hard";
 if(freeFiles<marks.softFiles||previous!=="ok"&&freeFiles<marks.softFiles+marks.hysteresisFiles)return"soft";
 return"ok";
}

/** 📇️ The inode watermarks of measured facts: undefined where the volume reports no inode table (NTFS, APFS, btrfs: treated as unlimited). */
export const diskFactsInodeMarksV1=(facts:DiskWatermarkFactsV1,policy:DiskWatermarkPolicyV1=DISK_WATERMARK_POLICY_V1):DiskInodeMarksV1|undefined=>facts.totalFiles===undefined||facts.freeFiles===undefined||!(facts.totalFiles>0)?undefined:diskInodeMarksV1(facts.totalFiles,policy);

/** 🌊️ The level of the volume: below the hard watermark it is hard, below the soft one soft; a level is left only above its watermark plus the hysteresis, so a reclaim that just reaches a mark does not flap. */
export function diskWatermarkLevelV1(freeBytes:number,marks:DiskWatermarkMarksV1,previous:DiskWatermarkLevelV1):DiskWatermarkLevelV1{
 if(freeBytes<marks.hardBytes||previous==="hard"&&freeBytes<marks.hardBytes+marks.hysteresisBytes)return"hard";
 if(freeBytes<marks.softBytes||previous!=="ok"&&freeBytes<marks.targetBytes)return"soft";
 return"ok";
}

/** ⏳️ Until when a level waits after its last host reclaim, `undefined` when it may start now: after a run it waits `settleMilliseconds` when it freed at least `usefulBytes`, else `cooldownMilliseconds` of its level; a hard reclaim after a soft one or after an escalation never waits. */
export function diskWatermarkCoolUntilV1(level:"soft"|"hard",last:DiskWatermarkMemoryV1["last"],nowMs:number,policy:DiskWatermarkPolicyV1=DISK_WATERMARK_POLICY_V1,additionalCooldownMilliseconds=0):number|undefined{
 if(last===undefined||last.outcome==="escalated"||level==="hard"&&last.level==="soft")return undefined;
 const rule=policy.levels[level],until=last.endedMs+(last.freedBytes>=policy.usefulBytes?rule.settleMilliseconds:rule.cooldownMilliseconds+(last.outcome==="futile"?additionalCooldownMilliseconds:0));
 return nowMs<until?until:undefined;
}

/** ⚖️ Decides one tick, pure: the level, then at most one reclaim at a time. A running reclaim is never cancelled merely to start an equivalent one: a running soft or compaction reclaim is replaced by a hard one only when it cannot reach its goal (its goal free space stays below the hard watermark plus the hysteresis, or it ran `escalateStallMilliseconds` and the volume is still hard) and the hard reclaim could start now (it is not cooling down); a reclaim inside an image frees no host space, so it is replaced the same way, and a hard host reclaim is never replaced. After a run the next waits `settleMilliseconds` when it freed at least `usefulBytes`, else `cooldownMilliseconds` of its level; a hard reclaim that follows a soft one starts at once. Observe mode names the reclaim but starts nothing. */
export function decideDiskWatermarkV1(input:Readonly<{freeBytes:number;marks:DiskWatermarkMarksV1;memory:DiskWatermarkMemoryV1;nowMs:number;mode:"observe"|"enforce";inodes?:Readonly<{freeFiles:number;marks:DiskInodeMarksV1}>;policy?:DiskWatermarkPolicyV1;hostAdditionalCooldownMilliseconds?:number}>):DiskWatermarkDecisionV1{
 const policy=input.policy??DISK_WATERMARK_POLICY_V1,byteLevel=diskWatermarkLevelV1(input.freeBytes,input.marks,input.memory.level),inodeLevel=diskInodeLevelV1(input.inodes?.freeFiles,input.inodes?.marks,input.memory.level),rank={ok:0,soft:1,hard:2},level=rank[inodeLevel]>rank[byteLevel]?inodeLevel:byteLevel,driver:DiskWatermarkDriverV1=rank[inodeLevel]>rank[byteLevel]?"inodes":"bytes";
 if(level==="ok")return{level,driver,action:"none"};
 const running=input.memory.running,until=diskWatermarkCoolUntilV1(level,input.memory.last,input.nowMs,policy,input.hostAdditionalCooldownMilliseconds);
 if(running!==undefined){
  if(level!=="hard"||input.mode!=="enforce"||running.scope==="host"&&running.level==="hard"||until!==undefined)return{level,driver,action:"none"};
  const frees=running.scope==="host"||running.scope==="compact",reaches=frees&&running.startFreeBytes+running.reclaimBytes>=input.marks.hardBytes+input.marks.hysteresisBytes&&input.nowMs-running.startedMs<policy.escalateStallMilliseconds;
  return reaches&&driver==="bytes"?{level,driver,action:"none"}:{level,driver,action:"escalate",start:"hard"};
 }
 if(input.mode==="observe")return{level,driver,action:"observe",start:level};
 if(until!==undefined)return{level,driver,action:"cool",untilMs:until};
 return{level,driver,action:"start",start:level};
}

/** 🎯️ What a reclaim of one level asks of `repo cache gc`: the bytes up to the target (at least the level's minimum) and the exact argument vector, the areas of the level or the whole machine; driven by the inodes it asks for `--resource=inodes` and a count of file slots up to the soft inode mark plus its hysteresis (at least `minimumReclaimFiles`), on `inodes.areas`, where `repo cache gc` takes the units with the most files first. */
export function diskWatermarkReclaimV1(level:"soft"|"hard",freeBytes:number,marks:DiskWatermarkMarksV1,policy:DiskWatermarkPolicyV1=DISK_WATERMARK_POLICY_V1,driver:DiskWatermarkDriverV1="bytes",inodes?:Readonly<{freeFiles:number;marks:DiskInodeMarksV1}>,role:DiskWatermarkRoleV1="worker"):Readonly<{reclaimBytes:number;reclaimFiles?:number;arguments:readonly string[]}>{
 const rule=policy.levels[level];
 if(driver==="inodes"&&inodes!==undefined){const rules=policy.inodes,reclaimFiles=Math.max(rules.minimumReclaimFiles,inodes.marks.softFiles+inodes.marks.hysteresisFiles-inodes.freeFiles);return Object.freeze({reclaimBytes:0,reclaimFiles,arguments:Object.freeze(["cache","gc","--resource=inodes",`--reclaim=${reclaimFiles}`,`--area=${rules.areas.join(",")}`])});}
 const reclaimBytes=Math.max(rule.minimumReclaimBytes,marks.targetBytes-freeBytes);
 return Object.freeze({reclaimBytes,arguments:Object.freeze(["cache","gc",`--reclaim=${reclaimBytes}`,...rule.areas.length>0?[`--area=${rule.areas.join(",")}`]:role==="worker"&&!policy.workerBuildCaches?[`--area=${policy.workerAreas.join(",")}`]:rule.excludedAreas.length>0?[`--except=${rule.excludedAreas.join(",")}`,`--within=${Math.floor(rule.runMaximumMilliseconds/1000)}`]:[]])});
}

/** 🧮️ The watermarks of one image in free bytes inside it: the rules of `images` on its capacity, key by key replaced by the machine's `images`; the hard watermark must stay below the soft one. */
export function resolveDiskImageMarksV1(input:Readonly<{capacityBytes:number;override?:DiskWatermarkOverrideV1;policy?:DiskWatermarkPolicyV1}>):DiskWatermarkMarksV1{
 const policy=input.policy??DISK_WATERMARK_POLICY_V1,rules=policy.images,bytes=(name:"soft"|"hard"|"hysteresis")=>diskWatermarkRuleBytesV1({...rules[name],...input.override?.images?.[name]},input.capacityBytes,policy.alignBytes);
 const hardBytes=bytes("hard"),hysteresisBytes=bytes("hysteresis");let softBytes=bytes("soft");
 if(hardBytes>=softBytes&&input.override?.images===undefined)softBytes=hardBytes+policy.alignBytes;
 if(hardBytes>=softBytes)refuse("overrideOrder",{hard:formatDiskBytesV1(hardBytes),soft:formatDiskBytesV1(softBytes)});
 return Object.freeze({softBytes,hardBytes,hysteresisBytes,targetBytes:softBytes+hysteresisBytes});
}

/** 🕳️ The bytes the host holds for an image that the files inside it no longer use: the host blocks of the sparse image minus what is in use inside; only a compaction gives them back (freeing files inside an image frees none of them). */
export const diskImageReclaimableBytesV1=(image:DiskImageFactsV1):number=>image.allocatedBytes===undefined?0:Math.max(0,image.allocatedBytes-(image.capacityBytes-image.freeBytes));

/** 🎯️ What a reclaim inside one image asks of `repo cache gc`: the bytes up to the image target (at least `usefulBytes`) in the ledger areas of the image. */
export function diskImageReclaimV1(image:DiskImageFactsV1,marks:DiskWatermarkMarksV1,policy:DiskWatermarkPolicyV1=DISK_WATERMARK_POLICY_V1):Readonly<{reclaimBytes:number;arguments:readonly string[]}>{
 const reclaimBytes=Math.max(policy.usefulBytes,marks.targetBytes-image.freeBytes);
 return Object.freeze({reclaimBytes,arguments:Object.freeze(["cache","gc",`--reclaim=${reclaimBytes}`,`--area=${(policy.images.areas[image.partition??image.id]??[image.partition??image.id]).join(",")}`])});
}

/** 🖼️ The verdict on the images, pure: each image has its own level with hysteresis. The lowest hard image, then the lowest soft one, gets a reclaim (never while another reclaim runs, in observe mode, or while its partition cools down after a run that freed little); a hard image of a partition that can grow in place (`growTargets`) is grown first when the host would still keep its soft watermark after the growth (a full image is a capacity problem, not a garbage problem, and growing deletes nothing); when the host volume is itself below a watermark and an image holds at least `compactMinimumBytes` (and the percent) of host blocks it no longer uses, a compaction is asked instead. Reclaims and compactions are asked once per partition, however many shard images it has. @see ./🧬️schema/🔣️.json */
export function decideDiskImagesV1(input:Readonly<{images:readonly DiskImageFactsV1[];marks:(image:DiskImageFactsV1)=>DiskWatermarkMarksV1;levels:Readonly<Record<string,DiskWatermarkLevelV1>>;last:Readonly<Record<string,Readonly<{endedMs:number;freedBytes:number;outcome:DiskWatermarkOutcomeV1}>>>;compactAdditionalCooldownMilliseconds?:Readonly<Record<string,number>>;hostLevel:DiskWatermarkLevelV1;host:Readonly<{freeBytes:number;softBytes:number}>;running:boolean;nowMs:number;mode:"observe"|"enforce";policy?:DiskWatermarkPolicyV1}>):Readonly<{levels:Readonly<Record<string,DiskWatermarkLevelV1>>;want?:Readonly<{scope:"image"|"compact"|"grow";image:string;level:"soft"|"hard"}>}>{
 const policy=input.policy??DISK_WATERMARK_POLICY_V1,levels:Record<string,DiskWatermarkLevelV1>={},pressed:{image:DiskImageFactsV1;level:"soft"|"hard"}[]=[],partitionOf=(image:DiskImageFactsV1)=>image.partition??image.id;
 const cooling=(key:string,level:"soft"|"hard"):boolean=>{const last=input.last[key];return last!==undefined&&last.outcome!=="escalated"&&input.nowMs<last.endedMs+(last.freedBytes>=policy.usefulBytes?policy.levels[level].settleMilliseconds:policy.levels[level].cooldownMilliseconds)+(input.compactAdditionalCooldownMilliseconds?.[key]??0);};
 for(const image of input.images){
  const level=diskWatermarkLevelV1(image.freeBytes,input.marks(image),input.levels[image.id]??"ok");
  levels[image.id]=level;
  if(level!=="ok")pressed.push({image,level});
 }
 if(input.running||input.mode!=="enforce")return{levels};
 pressed.sort((first,second)=>(first.level===second.level?0:first.level==="hard"?-1:1)||first.image.freeBytes-second.image.freeBytes||(first.image.id<second.image.id?-1:1));
 for(const row of pressed){
  const image=row.image,marks=input.marks(image);
  if(row.level==="hard"&&policy.images.growTargets[image.id]!==undefined&&image.partition===undefined&&input.host.freeBytes-Math.max(0,marks.targetBytes-image.freeBytes)>=input.host.softBytes&&!cooling("grow:"+image.id,"hard"))return{levels,want:{scope:"grow",image:image.id,level:"hard"}};
  if(!cooling("image:"+partitionOf(image),row.level))return{levels,want:{scope:"image",image:image.id,level:row.level}};
 }
 if(input.hostLevel!=="ok"){
  const level=input.hostLevel;
  const due=input.images.filter(image=>{const reclaimable=diskImageReclaimableBytesV1(image);return reclaimable>=policy.images.compactMinimumBytes&&reclaimable*100>=(image.allocatedBytes??0)*policy.images.compactMinimumPercent&&!cooling("compact:"+partitionOf(image),level);}).sort((first,second)=>diskImageReclaimableBytesV1(second)-diskImageReclaimableBytesV1(first)||(first.id<second.id?-1:1));
  if(due.length>0)return{levels,want:{scope:"compact",image:due[0]!.id,level}};
 }
 return{levels};
}

/** 🛟️ The host bytes a worker counts as already spent although no image has written them yet: the share of the blocks the images may still claim (declared capacity minus host allocation, or minus what is in use when the allocation is unknown), capped, and zero while the host keeps at least `engageBelowBytes` free. A sparse image fills the host without any other tenant, so the floor must see it coming. @see ./🧬️schema/🔣️.json */
export function diskFloorLookaheadBytesV1(hostFreeBytes:number,images:readonly DiskImageFactsV1[],policy:DiskWatermarkPolicyV1=DISK_WATERMARK_POLICY_V1,totalBytes?:number):number{
 const rule=policy.floor,engage=diskVolumeScaledBytesV1(rule.engageBelow,totalBytes);
 if(hostFreeBytes>=engage)return 0;
 const outstanding=images.reduce((sum,image)=>sum+Math.max(0,image.capacityBytes-(image.allocatedBytes??image.capacityBytes-image.freeBytes)),0);
 return Math.min(diskVolumeScaledBytesV1(rule.lookaheadMaximum,totalBytes),Math.floor(outstanding*rule.lookaheadSharePercent/100));
}

/** 🪢️ Whether the free space of a volume is bounded by the host below it: the volume is the mount of a floor sparse image and the host has less free space than that image may still claim (its logical size minus the blocks it already holds). macOS then reports about 0 B available inside a 104 GiB image while the host holds 45 GiB (measured: host 78 GiB gives 16 to 19 GiB inside, 59 gives 6, 45 gives 0), so no collection inside the volume can raise it; only the host can. Pure and language-agnostic. @see ./🧬️schema/🔣️.json */
export function diskHostBoundV1(input:Readonly<{partition:string;mounts:readonly string[];hostFreeBytes:number;capacityBytes:number;allocatedBytes:number}>):boolean{
 return input.mounts.includes(input.partition)&&input.hostFreeBytes<Math.max(0,input.capacityBytes-input.allocatedBytes);
}

/** 📐️ A size that scales with the volume: `basisPoints` of its total bytes, clamped to the rule's minimum and maximum; the maximum when the total is unknown. Pure and language-agnostic. @see ./🧬️schema/🔣️.json */
export function diskVolumeScaledBytesV1(rule:DiskVolumeScaledBytesV1,totalBytes?:number):number{
 if(totalBytes===undefined||!(totalBytes>0))return rule.maximumBytes;
 return Math.min(rule.maximumBytes,Math.max(rule.minimumBytes,Math.floor(totalBytes*rule.basisPoints/10000)));
}

/** 🗂️ The file of the published state below the warden directory. */
export const diskWatermarkStatePathV1=(wardenDirectory:string,policy:DiskWatermarkPolicyV1=DISK_WATERMARK_POLICY_V1):string=>join(wardenDirectory,policy.state.file);

/** ✅️ Whether a value is a state of the schema. */
export const isDiskWatermarkStateV1=(value:unknown):value is DiskWatermarkStateV1=>valid(schema.$defs.State,value);

/** 📖️ Reads the state the warden published (validated); null when absent, invalid or older than `staleMilliseconds`, which is how a reader tells no controller from an idle one. */
export function readDiskWatermarkStateV1(wardenDirectory:string,nowMs:number=Date.now(),policy:DiskWatermarkPolicyV1=DISK_WATERMARK_POLICY_V1):DiskWatermarkStateV1|null{
 try{
  const value=JSON.parse(readFileSync(diskWatermarkStatePathV1(wardenDirectory,policy),"utf8")) as unknown;
  return isDiskWatermarkStateV1(value)&&nowMs-value.atMs<=policy.state.staleMilliseconds?value:null;
 }catch{return null;}
}

/** 💬️ The lines `repo capacity status` prints for the disk: the volume with its watermarks and level, the running or cooling reclaim, the last reclaim and the counters, in one language. */
export function formatDiskWatermarkStatusV1(language:"en"|"de",state:DiskWatermarkStateV1|null,nowMs:number=Date.now()):readonly string[]{
 const text=(key:string,values:Readonly<Record<string,string|number>>={})=>handleTextV1(MESSAGES,key,language,values),seconds=(from:number)=>Math.max(0,Math.round((nowMs-from)/1000)),bytes=formatDiskBytesV1;
 if(state===null)return[text("statusAbsent")];
 if(!state.enabled)return[text("statusDisabled")];
 const lines:string[]=[];
 if(state.volume!==undefined&&state.thresholds!==undefined)lines.push(text("status",{free:bytes(state.volume.freeBytes),total:bytes(state.volume.totalBytes),partition:state.volume.partition,soft:bytes(state.thresholds.softBytes),hard:bytes(state.thresholds.hardBytes),target:bytes(state.thresholds.targetBytes),level:text("level."+state.level),state:text("gc."+state.gc.state),mode:state.mode}));
 if(state.volume?.freeFiles!==undefined&&state.volume.totalFiles!==undefined&&state.thresholds?.softFiles!==undefined)lines.push(text("statusInodes",{free:state.volume.freeFiles,total:state.volume.totalFiles,partition:state.volume.partition,soft:state.thresholds.softFiles,hard:state.thresholds.hardFiles??0,level:text("level."+state.level)}));
 if(state.gc.state==="running"&&state.gc.level!==undefined)lines.push(text("statusRunning",{level:text("level."+state.gc.level),seconds:seconds(state.gc.startedMs??nowMs),startFree:bytes(state.gc.startFreeBytes??0),reclaim:bytes(state.gc.reclaimBytes??0),progress:state.gc.progress??text("progress.starting")}));
 if(state.gc.state==="cooling"&&state.gc.level!==undefined)lines.push(text("statusCooling",{level:text("level."+state.gc.level),seconds:Math.max(0,Math.round(((state.gc.nextMs??nowMs)-nowMs)/1000))}));
 if(state.stuck!==undefined)lines.push(diskWatermarkStuckTextV1("statusStuck",language,state.stuck,{level:text("level."+state.stuck.level),passes:state.stuck.passes,seconds:Math.max(0,Math.round((state.stuck.nextMs-nowMs)/1000))}));
 if(state.last!==undefined)lines.push(state.last.freedFiles===undefined?text("statusLast",{level:text("level."+state.last.level),seconds:seconds(state.last.endedMs),outcome:text("outcome."+state.last.outcome),freed:bytes(Math.max(0,state.last.freedBytes))}):text("statusLastInodes",{level:text("level."+state.last.level),seconds:seconds(state.last.endedMs),outcome:text("outcome."+state.last.outcome),freed:state.last.freedFiles}));
 for(const image of state.images??[])lines.push(text("statusImage",{id:image.id,free:bytes(image.freeBytes),capacity:bytes(image.capacityBytes),soft:bytes(image.softBytes??0),hard:bytes(image.hardBytes??0),allocated:image.allocatedBytes===undefined?"?":bytes(image.allocatedBytes),reclaimable:bytes(image.reclaimableBytes??0),level:text("level."+image.level)}));
 if((state.unmanaged??[]).length>0)lines.push(text("statusUnmanaged",{total:bytes(state.unmanaged!.reduce((sum,row)=>sum+row.bytes,0)),list:state.unmanaged!.map(row=>`${row.path} ${bytes(row.bytes)}`).join(", ")}));
 const counters=state.counters;
 if(counters.started+counters.escalated+counters.cancelled+counters.failed+counters.futile>0)lines.push(text("statusCounters",counters));
 return lines;
}

/** 🏋️ Whether an admission is heavy and so waits for the reclaim below the hard watermark: its operation is one of `heavyOperations` (cargo) or one of the targets it names matches `heavyTargetPattern` (wasm builds). */
export function heavyDiskAdmissionV1(operation:string,targets:readonly string[]=[],policy:DiskWatermarkPolicyV1=DISK_WATERMARK_POLICY_V1):boolean{
 const pattern=new RegExp(policy.admission.heavyTargetPattern,"u");
 return policy.admission.heavyOperations.includes(operation)||targets.some(target=>pattern.test(target));
}

/** 💾️ The bytes a heavy command draws from the HOST volume: its need less the blocks the target image already holds beyond its use (`diskImageReclaimableBytesV1`; all of its free space for a fixed, preallocated image), because a write into those blocks takes no host byte; a command with no image takes all of its need from the host. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function diskHostGrowthBytesV1(needBytes:number,image?:DiskImageFactsV1):number{return image===undefined?needBytes:Math.max(0,needBytes-diskImageReclaimableBytesV1(image));}

/** 🚧️ The host free bytes a heavy command waits for: the hard watermark plus its host growth when it grows the host, else only the emergency floor (never above the hard watermark), because its writes go into an image that is guarded by its own marks; without facts about the image the whole need counts. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function diskHostRequiredBytesV1(hardBytes:number,hostGrowthBytes:number,emergencyBytes:number,imageKnown:boolean=true):number{return hostGrowthBytes>0||!imageKnown?hardBytes+hostGrowthBytes:Math.min(hardBytes,emergencyBytes);}

/** 🛑️ The refusal text of a heavy command that the wait turned away at once: the free bytes against the bytes it needs, the futile passes and the one thing that helps, in the language asked for (both: English, then German). */
export function diskWatermarkRefusalTextV1(refused:Readonly<{stuck:DiskWatermarkStuckV1;free:number;required:number;partition:string}>,language:DiskWatermarkLanguageV1="both"):string{
 return diskWatermarkStuckTextV1("refuseStuck",language,refused.stuck,{free:formatDiskBytesV1(refused.free),required:formatDiskBytesV1(refused.required),partition:refused.partition,passes:refused.stuck.passes});
}

/** 🏁️ How the wait of a heavy admission ended: the volume had room at once (`clear`) or after the wait (`waited`), no controller publishes a state (`no-controller`), or the admission stopped waiting (`gave-up`, with the reason: `cooling`, `observe`, `idle` or `timeout`) and judges the volume itself. */
export type DiskWatermarkWaitV1=Readonly<{outcome:"clear"|"waited"|"no-controller"|"gave-up";reason?:"cooling"|"observe"|"idle"|"timeout"}>|Readonly<{outcome:"refused";reason:"stuck";stuck:DiskWatermarkStuckV1;free:number;required:number;partition:string}>;

/** ⏳️ Lets a heavy admission wait for the disk reclaim instead of failing with no space left: while the volume has less than the hard watermark plus what the command needs, it polls the state of the warden and waits as long as a reclaim runs (or is about to start within `startGraceMilliseconds`), reports progress with the watermark and the reclaim's last line, stops on the signal, and keeps waiting while the volume is below the hard watermark whatever the reclaim does (running, about to start, cooling down after freeing too little, or only observed): a build started below it would fail with no space left, so it waits for space to appear (a reclaim, a build that ends, a person) and gives the volume back to the admission only when no controller answers or `maximumWaitMilliseconds` pass. The room it waits for is the hard watermark plus the need on the host volume and, when the image facts are given, inside the build image (`image`, the Rust image by default), where cargo failed with no space left while the host still had room. Never starts a reclaim itself: there is one at a time and the warden owns it. @see ./🧬️schema/🔣️.json */
export async function awaitDiskWatermarkV1(input:Readonly<{facts():DiskWatermarkFactsV1|undefined;marks(facts:DiskWatermarkFactsV1):DiskWatermarkMarksV1;state():DiskWatermarkStateV1|null;needBytes:number;needFiles?:number;images?():readonly DiskImageFactsV1[];imageMarks?(image:DiskImageFactsV1):DiskWatermarkMarksV1;image?:string;now():number;sleep(milliseconds:number,signal?:AbortSignal):Promise<void>;signal?:AbortSignal;report?(line:string):void;language?:DiskWatermarkLanguageV1;policy?:DiskWatermarkPolicyV1}>):Promise<DiskWatermarkWaitV1>{
 const policy=input.policy??DISK_WATERMARK_POLICY_V1,rules=policy.admission,language=input.language??"both",say=input.report??(()=>undefined),began=input.now();
 let lastSaid=Number.NEGATIVE_INFINITY,waited=false;
 const gaveUp=(reason:"cooling"|"observe"|"idle"|"timeout",facts:DiskWatermarkFactsV1):DiskWatermarkWaitV1=>{say(diskWatermarkTextV1("waitGaveUp",language,{reason:diskWatermarkTextV1("reason."+reason,language),free:formatDiskBytesV1(facts.freeBytes)}));return{outcome:"gave-up",reason};};
 for(;;){
  input.signal?.throwIfAborted();
  const facts=input.facts();
  if(facts===undefined)return{outcome:waited?"waited":"clear"};
  const marks=input.marks(facts),inodeMarks=diskFactsInodeMarksV1(facts,policy),inodeRequired=inodeMarks===undefined?0:inodeMarks.hardFiles+(input.needFiles??policy.inodes.heavyNeedFiles),inodeShort=inodeMarks!==undefined&&facts.freeFiles!==undefined&&facts.freeFiles<inodeRequired;
  const image=input.images?.().find(row=>row.id===(input.image??"rust")),imageMarks=image===undefined?undefined:input.imageMarks?.(image),imageShort=image!==undefined&&imageMarks!==undefined&&image.freeBytes<imageMarks.hardBytes+input.needBytes;
  if(facts.freeBytes>=diskHostRequiredBytesV1(marks.hardBytes,diskHostGrowthBytesV1(input.needBytes,image),rules.hostEmergencyBytes,image!==undefined)&&!imageShort&&!inodeShort){
   if(waited)say(diskWatermarkTextV1("waitDone",language,{free:formatDiskBytesV1(facts.freeBytes),partition:facts.partition}));
   return{outcome:waited?"waited":"clear"};
  }
  const state=input.state();
  if(state===null)return{outcome:"no-controller"};
  const elapsed=input.now()-began,hostRequired=diskHostRequiredBytesV1(marks.hardBytes,diskHostGrowthBytesV1(input.needBytes,image),rules.hostEmergencyBytes,image!==undefined);
  if(state.stuck!==undefined&&state.enabled&&state.mode==="enforce"&&state.gc.state!=="running"&&facts.freeBytes<hostRequired){return{outcome:"refused",reason:"stuck",stuck:state.stuck,free:facts.freeBytes,required:hostRequired,partition:facts.partition};}
  if(elapsed>=rules.maximumWaitMilliseconds)return gaveUp("timeout",facts);
  waited=true;
  if(input.now()-lastSaid>=rules.progressMilliseconds){
   lastSaid=input.now();
   const progress=state.gc.state==="running"?state.gc.progress??diskWatermarkTextV1("progress.starting",language):diskWatermarkTextV1(state.gc.state==="cooling"?"progress.cooling":state.mode==="observe"||!state.enabled?"progress.observing":"progress.pending",language),seconds=Math.round(elapsed/1000),maximum=Math.round(rules.maximumWaitMilliseconds/1000);
   if(inodeShort&&!imageShort&&facts.freeBytes>=diskHostRequiredBytesV1(marks.hardBytes,diskHostGrowthBytesV1(input.needBytes,image),rules.hostEmergencyBytes,image!==undefined))say(diskWatermarkTextV1("waitingInodes",language,{free:facts.freeFiles!,partition:facts.partition,mark:inodeRequired,progress,seconds,maximum}));
   else say(diskWatermarkTextV1("waiting",language,{free:formatDiskBytesV1(imageShort?image.freeBytes:facts.freeBytes),partition:imageShort?"image "+image.id:facts.partition,mark:formatDiskBytesV1(imageShort?imageMarks.hardBytes+input.needBytes:diskHostRequiredBytesV1(marks.hardBytes,diskHostGrowthBytesV1(input.needBytes,image),rules.hostEmergencyBytes,image!==undefined)),progress:state.gc.state==="running"?state.gc.progress??diskWatermarkTextV1("progress.starting",language):diskWatermarkTextV1(state.gc.state==="cooling"?"progress.cooling":state.mode==="observe"||!state.enabled?"progress.observing":"progress.pending",language),seconds:Math.round(elapsed/1000),maximum:Math.round(rules.maximumWaitMilliseconds/1000)}));
  }
  await input.sleep(rules.pollMilliseconds,input.signal);
 }
}
