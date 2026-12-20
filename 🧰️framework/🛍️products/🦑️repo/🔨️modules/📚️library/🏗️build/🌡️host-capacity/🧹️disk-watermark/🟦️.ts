import {readFileSync} from "node:fs";
import {join} from "node:path";
import {evolveToSchemaV1} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/🌱️evolution/🟦️.ts";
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
export type DiskWatermarkPolicyV1=Readonly<{version:1;reclaimMode:"observe"|"enforce";priorityEnvironment:string;escalateStallMilliseconds:number;failureMaximumMilliseconds:number;unmanaged:Readonly<{roots:readonly string[];refreshMilliseconds:number;maximum:number;minimumBytes:number}>;alignBytes:number;platforms:Readonly<Record<"darwin"|"linux"|"win32",DiskWatermarkPlatformV1>>;levels:Readonly<Record<"soft"|"hard",DiskWatermarkLevelPolicyV1>>;usefulBytes:number;lineMaximumCharacters:number;state:Readonly<{file:string;leaseFile:string;staleMilliseconds:number;overrideReadMilliseconds:number}>;admission:Readonly<{heavyOperations:readonly string[];heavyTargetPattern:string;pollMilliseconds:number;progressMilliseconds:number;startGraceMilliseconds:number;maximumWaitMilliseconds:number;hostEmergencyBytes:number}>;floor:Readonly<{engageBelow:Readonly<{basisPoints:number;minimumBytes:number;maximumBytes:number}>;lookaheadSharePercent:number;lookaheadMaximum:Readonly<{basisPoints:number;minimumBytes:number;maximumBytes:number}>;compactBeforeEvict:boolean;sparseImages:readonly Readonly<{id:string}>[]}>;images:Readonly<{partitions:readonly string[];soft:DiskWatermarkRuleV1;hard:DiskWatermarkRuleV1;hysteresis:DiskWatermarkRuleV1;areas:Readonly<Record<string,readonly string[]>>;compactMinimumBytes:number;compactMinimumPercent:number;compactArguments:readonly string[];compactRunMaximumMilliseconds:number;growTargets:Readonly<Record<string,string>>;growEnvironment:string}>;inodes:DiskInodePolicyV1;workerBuildCaches:boolean;workerAreas:readonly string[]}>;
/** 📇️ The inode (file slot) watermarks: the hard mark is the larger of `hard.files` and `hard.percent` of the volume, capped at `maximumPercent`; the soft mark is `softMultiplier` times it; a level is left again `hysteresisPercentOfHard` percent of the hard mark above its mark; a heavy command needs `heavyNeedFiles` more; an inode-driven reclaim runs `repo cache gc --resource=inodes --reclaim=<files>` on `areas` for at least `minimumReclaimFiles` file slots, and counts as useful when it freed `usefulFiles`. */
export type DiskInodePolicyV1=Readonly<{hard:Readonly<{files:number;percent:number}>;maximumPercent:number;softMultiplier:number;hysteresisPercentOfHard:number;heavyNeedFiles:number;areas:readonly string[];minimumReclaimFiles:number;usefulFiles:number}>;
/** 🌡️ How low the free space of the volume is: fine, below the soft watermark, below the hard watermark. */
export type DiskWatermarkScopeV1="host";
export type DiskWatermarkLevelV1="ok"|"soft"|"hard";
/** 🎚️ What a machine replaces of a rule (the machine budget file, key `diskWatermarks`); `enabled: false` switches the reclaim off. */
export type DiskWatermarkOverrideV1=Readonly<{enabled?:boolean;soft?:Partial<DiskWatermarkRuleV1>;hard?:Partial<DiskWatermarkRuleV1>;hysteresis?:Partial<DiskWatermarkRuleV1>}>;
/** 🧮️ The watermarks of one volume in free bytes; the target is where a reclaim works up to. */
export type DiskWatermarkMarksV1=Readonly<{softBytes:number;hardBytes:number;hysteresisBytes:number;targetBytes:number}>;
/** 🌡️ What the volume says: its mount, size and free bytes. */
export type DiskWatermarkFactsV1=Readonly<{partition:string;totalBytes:number;freeBytes:number;totalFiles?:number;freeFiles?:number}>;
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
export type DiskWatermarkStuckV1=Readonly<{level:"soft"|"hard";sinceMs:number;passes:number;nextMs:number}>;
/** 📋️ The state the warden publishes for `repo capacity status` and the heavy admissions (schema `State`). */
export type DiskWatermarkStateV1=Readonly<{version:1;atMs:number;pid:number;mode:"observe"|"enforce";enabled:boolean;platform:string;source:"default"|"machine-file";level:DiskWatermarkLevelV1;driver?:DiskWatermarkDriverV1;volume?:DiskWatermarkFactsV1;thresholds?:Readonly<{softBytes:number;hardBytes:number;targetBytes:number;softFiles?:number;hardFiles?:number}>;gc:Readonly<{state:"idle"|"running"|"cooling";level?:"soft"|"hard";startedMs?:number;startFreeBytes?:number;reclaimBytes?:number;arguments?:readonly string[];progress?:string;nextMs?:number}>;last?:Readonly<{level:"soft"|"hard";startedMs:number;endedMs:number;outcome:DiskWatermarkOutcomeV1;exitCode?:number|null;freedBytes:number;freedFiles?:number}>;images?:readonly Readonly<{id:string;partition?:string;capacityBytes:number;freeBytes:number;allocatedBytes?:number;reclaimableBytes?:number;level:DiskWatermarkLevelV1;softBytes?:number;hardBytes?:number}>[];unmanaged?:readonly Readonly<{path:string;bytes:number}>[];backoff?:readonly Readonly<{key:string;passes:number;untilMs:number}>[];stuck?:DiskWatermarkStuckV1;counters:Readonly<{started:number;escalated:number;cancelled:number;failed:number;futile:number}>}>;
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
export function diskWatermarkStuckTextV1(key:string,language:DiskWatermarkLanguageV1,_stuck:DiskWatermarkStuckV1,values:Readonly<Record<string,string|number>>={}):string{
 const one=(code:"en"|"de")=>handleTextV1(MESSAGES,key,code,{...values,help:handleTextV1(MESSAGES,"stuck.help.none",code)});
 return language==="both"?one("en")+" / "+one("de"):one(language);
}

/** ✅️ Validates the policy: closed schema read tolerantly (`evolveToSchemaV1`: the code and the replicated policy file are never of one version on every machine, so a missing property takes its schema default, an unknown one is dropped and a missing required property of the root is waived instead of bricking every importer) and, on every platform, a hard watermark strictly below the soft one in bytes and in percent. */
export function readDiskWatermarkPolicyV1(value:unknown):DiskWatermarkPolicyV1{
 const evolved=evolveToSchemaV1(document,value),errors=validateJsonSchemaSubset(evolved.schema as never,evolved.value,evolved.schema as never);
 if(errors.length>0)throw refuseBuildV1("invalid","host-capacity.disk-watermark-policy-invalid",{detail:JSON.stringify(errors[0])});
 const policy=evolved.value as DiskWatermarkPolicyV1;
 if(policy.platforms===undefined)throw refuseBuildV1("invalid","host-capacity.disk-watermark-policy-invalid",{detail:JSON.stringify({path:"/platforms",message:"is required"})});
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

/** ⚖️ Decides one host reclaim at a time; a hard reclaim replaces a soft one when it cannot reach the hard mark or has stalled. */
export function decideDiskWatermarkV1(input:Readonly<{freeBytes:number;marks:DiskWatermarkMarksV1;memory:DiskWatermarkMemoryV1;nowMs:number;mode:"observe"|"enforce";inodes?:Readonly<{freeFiles:number;marks:DiskInodeMarksV1}>;policy?:DiskWatermarkPolicyV1;hostAdditionalCooldownMilliseconds?:number}>):DiskWatermarkDecisionV1{
 const policy=input.policy??DISK_WATERMARK_POLICY_V1,byteLevel=diskWatermarkLevelV1(input.freeBytes,input.marks,input.memory.level),inodeLevel=diskInodeLevelV1(input.inodes?.freeFiles,input.inodes?.marks,input.memory.level),rank={ok:0,soft:1,hard:2},level=rank[inodeLevel]>rank[byteLevel]?inodeLevel:byteLevel,driver:DiskWatermarkDriverV1=rank[inodeLevel]>rank[byteLevel]?"inodes":"bytes";
 if(level==="ok")return{level,driver,action:"none"};
 const running=input.memory.running,until=diskWatermarkCoolUntilV1(level,input.memory.last,input.nowMs,policy,input.hostAdditionalCooldownMilliseconds);
 if(running!==undefined){
  if(level!=="hard"||input.mode!=="enforce"||running.scope==="host"&&running.level==="hard"||until!==undefined)return{level,driver,action:"none"};
  const reaches=running.startFreeBytes+running.reclaimBytes>=input.marks.hardBytes+input.marks.hysteresisBytes&&input.nowMs-running.startedMs<policy.escalateStallMilliseconds;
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

/** 🛑️ The refusal text of a heavy command that the wait turned away at once: the free bytes against the bytes it needs, the futile passes and the one thing that helps, in the language asked for (both: English, then German). */
export function diskWatermarkRefusalTextV1(refused:Readonly<{stuck:DiskWatermarkStuckV1;free:number;required:number;partition:string}>,language:DiskWatermarkLanguageV1="both"):string{
 return diskWatermarkStuckTextV1("refuseStuck",language,refused.stuck,{free:formatDiskBytesV1(refused.free),required:formatDiskBytesV1(refused.required),partition:refused.partition,passes:refused.stuck.passes});
}

/** 🏁️ How the wait of a heavy admission ended: the volume had room at once (`clear`) or after the wait (`waited`), no controller publishes a state (`no-controller`), or the admission stopped waiting (`gave-up`, with the reason: `cooling`, `observe`, `idle` or `timeout`) and judges the volume itself. */
export type DiskWatermarkWaitV1=Readonly<{outcome:"clear"|"waited"|"no-controller"|"gave-up";reason?:"cooling"|"observe"|"idle"|"timeout"}>|Readonly<{outcome:"refused";reason:"stuck";stuck:DiskWatermarkStuckV1;free:number;required:number;partition:string}>;

/** ⏳️ Waits for host free bytes above the hard watermark plus the requested growth and for sufficient free file slots. */
export async function awaitDiskWatermarkV1(input:Readonly<{facts():DiskWatermarkFactsV1|undefined;marks(facts:DiskWatermarkFactsV1):DiskWatermarkMarksV1;state():DiskWatermarkStateV1|null;needBytes:number;needFiles?:number;now():number;sleep(milliseconds:number,signal?:AbortSignal):Promise<void>;signal?:AbortSignal;report?(line:string):void;language?:DiskWatermarkLanguageV1;policy?:DiskWatermarkPolicyV1}>):Promise<DiskWatermarkWaitV1>{
 const policy=input.policy??DISK_WATERMARK_POLICY_V1,rules=policy.admission,language=input.language??"both",say=input.report??(()=>undefined),began=input.now();
 let lastSaid=Number.NEGATIVE_INFINITY,waited=false;
 const gaveUp=(reason:"cooling"|"observe"|"idle"|"timeout",facts:DiskWatermarkFactsV1):DiskWatermarkWaitV1=>{say(diskWatermarkTextV1("waitGaveUp",language,{reason:diskWatermarkTextV1("reason."+reason,language),free:formatDiskBytesV1(facts.freeBytes)}));return{outcome:"gave-up",reason};};
 for(;;){
  input.signal?.throwIfAborted();
  const facts=input.facts();
  if(facts===undefined)return{outcome:waited?"waited":"clear"};
  const marks=input.marks(facts),inodeMarks=diskFactsInodeMarksV1(facts,policy),inodeRequired=inodeMarks===undefined?0:inodeMarks.hardFiles+(input.needFiles??policy.inodes.heavyNeedFiles),inodeShort=inodeMarks!==undefined&&facts.freeFiles!==undefined&&facts.freeFiles<inodeRequired;
  if(facts.freeBytes>=marks.hardBytes+input.needBytes&&!inodeShort){
   if(waited)say(diskWatermarkTextV1("waitDone",language,{free:formatDiskBytesV1(facts.freeBytes),partition:facts.partition}));
   return{outcome:waited?"waited":"clear"};
  }
  const state=input.state();
  if(state===null)return{outcome:"no-controller"};
  const elapsed=input.now()-began,hostRequired=marks.hardBytes+input.needBytes;
  if(state.stuck!==undefined&&state.enabled&&state.mode==="enforce"&&state.gc.state!=="running"&&facts.freeBytes<hostRequired){return{outcome:"refused",reason:"stuck",stuck:state.stuck,free:facts.freeBytes,required:hostRequired,partition:facts.partition};}
  if(elapsed>=rules.maximumWaitMilliseconds)return gaveUp("timeout",facts);
  waited=true;
  if(input.now()-lastSaid>=rules.progressMilliseconds){
   lastSaid=input.now();
   const progress=state.gc.state==="running"?state.gc.progress??diskWatermarkTextV1("progress.starting",language):diskWatermarkTextV1(state.gc.state==="cooling"?"progress.cooling":state.mode==="observe"||!state.enabled?"progress.observing":"progress.pending",language),seconds=Math.round(elapsed/1000),maximum=Math.round(rules.maximumWaitMilliseconds/1000);
   if(inodeShort&&facts.freeBytes>=marks.hardBytes+input.needBytes)say(diskWatermarkTextV1("waitingInodes",language,{free:facts.freeFiles!,partition:facts.partition,mark:inodeRequired,progress,seconds,maximum}));
   else say(diskWatermarkTextV1("waiting",language,{free:formatDiskBytesV1(facts.freeBytes),partition:facts.partition,mark:formatDiskBytesV1(marks.hardBytes+input.needBytes),progress:state.gc.state==="running"?state.gc.progress??diskWatermarkTextV1("progress.starting",language):diskWatermarkTextV1(state.gc.state==="cooling"?"progress.cooling":state.mode==="observe"||!state.enabled?"progress.observing":"progress.pending",language),seconds:Math.round(elapsed/1000),maximum:Math.round(rules.maximumWaitMilliseconds/1000)}));
  }
  await input.sleep(rules.pollMilliseconds,input.signal);
 }
}
