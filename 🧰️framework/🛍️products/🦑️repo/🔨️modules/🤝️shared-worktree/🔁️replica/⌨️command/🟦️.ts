import{renderMessageV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {noticeLanguagesV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {readFile,readdir,stat} from "node:fs/promises";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {isAbsolute,resolve} from "node:path";
import {groupV1,macosReplicaAgentV1,peerStorePathV1,platformV1,readTopologyV1,responsibleBinaryV1} from "../../🗺️topology/🟦️.ts";
import {COMPACTION_HELD_EXIT_V1,compactionHoldV1} from "../../🗜️compaction/✋️hold/🟦️.ts";
import {compactV1,dryOpenReplicaV1,localPathsV1,fleetCompactV1,joinV1,OriginTakenV1,ReplicaBusyV1,StateKeptV1,requestRepairV1,requireReplicaShapeV1,runV1,seedV1,setSyncEnabledV1,snapshotV1,statusV1,smokeBootV1,storeReachableV1,verifyV1,type ReplicaEventV1,type ReplicaOptionsV1,type StatusReportV1} from "../🟦️.ts";
import {homedOriginsV1,relayOnceV1,relayV1} from "../🛰️relay/🟦️.ts";
import {readinessReportV1,type ReadinessRowV1} from "../../🩺️attest/🚦️readiness/🟦️.ts";
import {attestPathV1,readActivityV1,codeDigestV1,fleetReportV1,freshSecondsV1,readAttestationV1,readRetirementV1,requireAttestShapeV1,viewDiffV1,writeRetirementV1,type FleetReportV1} from "../../🩺️attest/🟦️.ts";
import {formatHlcV1,listOriginsV1,parseHlcV1} from "../../📒️journal/🟦️.ts";
import {readOpenSetV1,releaseSetV1,releasedOfSetV1} from "../🧳️change-sets/🟦️.ts";
import {installBootStageV1,readFallbackV1,readHealthV1,rotateServiceLogsV1,selfCheckV1,serviceLogPolicyV1} from "../../🛡️resilience/🟦️.ts";
import type {LatencyReportV1} from "../../🎣️tiers/🟦️.ts";
import {refreshBootstrapV1,runBootstrapCommandV1} from "../🥾️bootstrap/🟦️.ts";
import {refreshKitV1} from "../../🗺️topology/🥾️provision/🟦️.ts";
import {consolidateGitV1,refreshConsolidationV1} from "../🧱️consolidate/🟦️.ts";
import {requestRebaseV1} from "../../🌿️git/🟦️.ts";
import {normaliseHintPathV1,parseHintTextV1,parseHookInputV1,RETIREMENT_POLICY_V1,writeHintV1} from "../../🎣️tiers/🟦️.ts";
import {parkV1,unparkV1} from "../🅿️park/🟦️.ts";
import {REPLICA_PROTOCOL_V1} from "../📶️protocol/🟦️.ts";
import texts from "../📖️texts/🔣️.json" with {type:"json"};
import conflictTexts from "../📣️conflicts/📖️texts/🔣️.json" with {type:"json"};
import breakerTexts from "../🧯️delete-breaker/📖️texts/🔣️.json" with {type:"json"};
import undoTexts from "../↩️undo/📖️texts/🔣️.json" with {type:"json"};
import {DELETE_TRASH_RETENTION_MILLISECONDS_V1,writeDeleteConfirmV1} from "../🧯️delete-breaker/🟦️.ts";
import {listDeleteBatchesV1,readDeleteDecisionsV1,writeDeleteIntentV1} from "../🧯️delete-breaker/🗑️ledger/🟦️.ts";
import {restoreDeletedV1,undoDeletesV1} from "../↩️undo/🟦️.ts";
import quarantineTexts from "../🚧️quarantine/📖️texts/🔣️.json" with {type:"json"};
import {quarantineStalePutsV1,reassertHeadPathsV1,releaseHeldPutsV1} from "../🚧️quarantine/🟦️.ts";
import {randomBytes} from "node:crypto";
import {openConflictsV1,queueResolutionV1} from "../📣️conflicts/🔒️holds/🟦️.ts";
import {acknowledgeConflictsV1,listConflictsV1,pendingNoticeV1,publicConflictV1,readLocalConflictsV1,retrieveConflictV1,type ConflictHomeV1} from "../📣️conflicts/🟦️.ts";
import {relocateV1,RelocateRefusedV1,type RelocatePhaseV1} from "../📍️relocate/🟦️.ts";
import {listAccessV1} from "../../🔐️access/🟦️.ts";
import {editHealthCommandV1} from "../🚒️edit-health/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 🎛️ Carries the issued phase into the command: where the repository is, the environment, cancellation, the stdout line sink (NDJSON events and reports) and the stderr line sink (human messages). */
export type ReplicaCommandContextV1=Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;signal:AbortSignal;write:(line:string)=>void;notice:(line:string)=>void;readStdin?:()=>Promise<string>}>;

/** 🏁️ How a command ended: the process exit code. */
export type ReplicaCommandResultV1=Readonly<{exitCode:number}>;

/** 🗣️ The languages of all messages; there is no default among them. */
export type ReplicaLanguageV1="en"|"de";

type Operation="seed"|"join"|"run"|"status"|"snapshot"|"relay"|"compact"|"compaction"|"consolidate"|"verify"|"bootstrap-archive"|"bootstrap-settle"|"sync"|"fleet"|"rebase"|"repair"|"retire"|"park"|"unpark"|"self-check"|"touch"|"relocate"|"edit-health"|"conflicts"|"confirm"|"release-set"|"undo"|"intend"|"restore"|"quarantine";
type Variables=Readonly<Record<string,string|number>>;

const LANGUAGES=texts.languages as readonly ReplicaLanguageV1[],
 IDENTITY=["--worktree","--store","--group","--origin","--language"],
 OPTIONS:Readonly<Record<Operation,Readonly<{valued:readonly string[];plain:readonly string[]}>>>={
  seed:{valued:IDENTITY,plain:[]},
  join:{valued:IDENTITY,plain:[]},
  relocate:{valued:["--worktree","--to","--phase","--wait","--language"],plain:[]},
  run:{valued:["--worktree","--store","--poll","--scan","--debounce","--language"],plain:[]},
  status:{valued:["--worktree","--store","--language"],plain:["--json","--deep"]},
  snapshot:{valued:["--worktree","--store","--language"],plain:[]},
  relay:{valued:["--store","--group","--worktree","--peers","--poll","--bootstrap-minutes","--consolidate-minutes","--concurrency","--language"],plain:["--once"]},
  compact:{valued:["--worktree","--store","--retention-days","--language"],plain:["--collect-blobs"]},
  compaction:{valued:["--worktree","--store","--language"],plain:["--plan","--apply","--no-blobs"]},
  consolidate:{valued:["--worktree","--store","--language"],plain:["--apply"]},
  verify:{valued:["--worktree","--store","--language"],plain:["--json"]},
  "bootstrap-archive":{valued:["--worktree","--store","--language"],plain:["--force"]},
  "bootstrap-settle":{valued:["--worktree","--store","--language"],plain:[]},
  sync:{valued:["--worktree","--language","--intent"],plain:["--on","--off"]},
  rebase:{valued:["--worktree","--language"],plain:[]},
  "edit-health":{valued:["--worktree","--store","--language","--wait"],plain:["--json","--own"]},
  repair:{valued:["--worktree","--language"],plain:[]},
  fleet:{valued:["--worktree","--store","--language","--wait"],plain:["--json","--diff"]},
  retire:{valued:["--worktree","--store","--language","--reason"],plain:["--undo","--force","--stay"]},
  park:{valued:["--worktree","--store","--language","--reason"],plain:[]},
  unpark:{valued:["--worktree","--store","--language"],plain:[]},
  touch:{valued:["--worktree","--language"],plain:["--stdin","--hook"]},
  conflicts:{valued:["--worktree","--store","--language","--loser","--show","--out","--resolve"],plain:["--json","--ack","--keep-local","--take-theirs","--merge"]},
  confirm:{valued:["--worktree","--origin","--language"],plain:["--discard"]},
  "release-set":{valued:["--worktree","--store","--origin","--count","--language"],plain:[]},
  undo:{valued:["--worktree","--store","--origin","--since","--until","--language"],plain:["--dry-run","--json"]},
  intend:{valued:["--worktree","--store","--origin","--prefix","--path","--max","--minutes","--reason","--agent","--language"],plain:["--revert"]},
  quarantine:{valued:["--worktree","--store","--origin","--since","--path","--stale","--language"],plain:["--dry-run","--json","--release","--reassert"]},
  restore:{valued:["--worktree","--store","--path","--batch","--language"],plain:["--audit","--dry-run","--json"]},
  "self-check":{valued:["--language","--boot-seconds"],plain:[]}
 };

/** 💬️ Renders one catalogue message in one language. */
export function replicaTextV1(language:ReplicaLanguageV1,key:string,variables:Variables={}):string{
 return renderMessageV1(({...texts.messages,...conflictTexts.messages,...breakerTexts.messages,...undoTexts.messages,...quarantineTexts.messages} as Readonly<Record<string,Readonly<Record<ReplicaLanguageV1,string>>>>),key,language,variables);
}

/** 💬️ Renders one notice in one language; a value `@<key>` is that message in the same language, rendered with the other values, so a referenced message may itself hold a resolved reference. */
export function replicaNoticeV1(language:ReplicaLanguageV1,key:string,variables:Variables={}):string{
 const refer=(values:Variables):Variables=>Object.fromEntries(Object.entries(variables).map(([name,value])=>[name,typeof value=="string"&&value.startsWith("@")?replicaTextV1(language,value.slice(1),values):value]));
 return replicaTextV1(language,key,refer(refer(variables)));
}

function both(key:string,variables:Variables={}):string{return LANGUAGES.map(language=>replicaTextV1(language,key,variables)).join("\n");}

/** ☁️ Picks the output languages: the explicit request, else the one the language protocol chooses, else all of them, because no language is the default. */
export function replicaLanguagesV1(requested:string|undefined,environment:Readonly<Record<string,string|undefined>>):readonly ReplicaLanguageV1[]{
 if(requested!==undefined){
  if(!LANGUAGES.includes(requested as ReplicaLanguageV1))throw Error(both("error.language",{language:requested}));
  return [requested as ReplicaLanguageV1];
 }
 return noticeLanguagesV1(LANGUAGES,environment);
}

/** 🔠️ Spells a byte count in binary units, deterministically. */
export function formatReplicaBytesV1(bytes:number):string{
 if(bytes<1024)return `${bytes} B`;
 const units=["KiB","MiB","GiB","TiB"];let value=bytes,index=-1;
 do{value/=1024;index++;}while(value>=1024&&index<units.length-1);
 return `${value.toFixed(2)} ${units[index]}`;
}

/** 📝️ The closed arguments of one replica operation: valued options by name, the plain flags that were given, for `retire` the origin named as the first argument and for `touch` every argument that is not an option as a path. */
export type ReplicaArgumentsV1=Readonly<{operation:Operation;target:string|undefined;paths:readonly string[];values:Readonly<Record<string,string>>;flags:ReadonlySet<string>}>;

/** 🧭️ Reads `seed|join|run|status|snapshot|relay|compact|verify|bootstrap-archive|bootstrap-settle|sync|fleet|edit-health|rebase|repair|retire <origin>|park <origin>|unpark <origin>|touch <path>…` with its options (`--name value` or `--name=value`); every unknown, misplaced or repeated option is refused in both languages. */
export function parseReplicaArgumentsV1(args:readonly string[]):ReplicaArgumentsV1{
 const operation=args[0];
 if(operation===undefined||!Object.hasOwn(OPTIONS,operation))throw Error(both("error.syntax"));
 const allowed=OPTIONS[operation as Operation],seen=new Set<string>(),values:Record<string,string>={},flags=new Set<string>(),paths:string[]=[];
 const target=(operation==="retire"||operation==="park"||operation==="unpark"||operation==="sync")&&args[1]!==undefined&&!args[1].startsWith("--")?args[1]:undefined;
 for(let index=target===undefined?1:2;index<args.length;index++){
  const argument=args[index]!,cut=argument.indexOf("="),name=cut<0?argument:argument.slice(0,cut);
  if(operation==="touch"&&!argument.startsWith("--")){paths.push(argument);continue;}
  if(seen.has(name))throw Error(both("error.repeated",{option:name}));
  if(allowed.valued.includes(name)){
   const value=cut<0?args[++index]:argument.slice(cut+1);
   if(value===undefined||value===""||value.startsWith("--"))throw Error(both("error.value",{option:name}));
   values[name]=value;
  }else if(allowed.plain.includes(name)&&cut<0)flags.add(name);
  else throw Error(both("error.option",{operation,option:argument}));
  seen.add(name);
 }
 return Object.freeze({operation:operation as Operation,target,paths:Object.freeze(paths),values:Object.freeze(values),flags});
}

const whole=(name:string,value:string,minimum:number,maximum:number):number=>{
 const number=Number(value);
 if(!/^[0-9]+$/u.test(value)||!Number.isSafeInteger(number)||number<minimum||number>maximum)throw Error(both("error.number",{option:name,minimum,maximum}));
 return number;
};

const where=(root:string,path:string):string=>isAbsolute(path)?path:resolve(root,path);

const peersOf=(root:string,text:string):Readonly<Record<string,string>>=>{
 const peers:Record<string,string>={};
 for(const item of text.split(",")){
  const cut=item.indexOf("="),id=item.slice(0,cut),path=item.slice(cut+1);
  if(cut<1||path===""||Object.hasOwn(peers,id))throw Error(both("error.peers",{option:"--peers"}));
  peers[id]=where(root,path);
 }
 return peers;
};

async function machineOf(worktree:string):Promise<Readonly<{originId:string;groupId:string;storeRoot:string}>|undefined>{
 try{
  const value=JSON.parse(await readFile(resolve(worktree,".cache","f","machine.json"),"utf8")) as unknown;
  requireReplicaShapeV1("Machine",value,"Closed replica machine required");
  return value as {originId:string;groupId:string;storeRoot:string};
 }catch(error){if((error as {code?:string}).code==="ENOENT")return undefined;throw error;}
}

type Resolved=Readonly<{options:ReplicaOptionsV1;worktree:string;storeRoot:string}>;

async function resolveOptions(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1):Promise<Resolved>{
 const topology=readTopologyV1(),worktree=where(context.root,parsed.values["--worktree"]??context.root),machine=await machineOf(worktree);
 const groupId=parsed.values["--group"]??machine?.groupId,originId=parsed.values["--origin"]??machine?.originId;
 if(groupId===undefined||originId===undefined)throw Error(both("error.identity"));
 groupV1(topology,groupId);
 const given=parsed.values["--store"],storeRoot=given!==undefined?where(context.root,given):machine?.storeRoot??topology.storeMount[platformV1()],defaults=topology.replica,limits=(name:string,fallback:number,minimum:number,maximum:number):number=>parsed.values[name]===undefined?fallback:whole(name,parsed.values[name]!,minimum,maximum);
 return {worktree,storeRoot,options:{worktree,storeRoot,originId,groupId,pollMilliseconds:limits("--poll",defaults.pollMilliseconds,10,60000),scanSeconds:limits("--scan",defaults.scanSeconds,1,3600),debounceMilliseconds:limits("--debounce",defaults.debounceMilliseconds,0,10000),retentionDays:limits("--retention-days",defaults.retentionDays,0,3650),compaction:defaults.compaction,restartStableMilliseconds:defaults.reload.quietSeconds*1000,minimumUptimeMilliseconds:defaults.reload.minimumIntervalSeconds*1000,restartDeferLimitMilliseconds:defaults.reload.maximumDeferSeconds*1000,restartJitterMilliseconds:defaults.reload.jitterSeconds*1000,fullWalkAfterGapMilliseconds:defaults.reload.fullWalkAfterGapSeconds*1000,...topology.sidecars===undefined?{}:{sidecars:topology.sidecars}}};
}

function reporter(context:ReplicaCommandContextV1,languages:readonly ReplicaLanguageV1[]):(key:string,variables?:Variables)=>void{
 return (key,variables)=>{
  for(const language of languages)context.notice(replicaNoticeV1(language,key,variables));
 };
}

const stream=(context:ReplicaCommandContextV1)=>(event:ReplicaEventV1):void=>{context.write(JSON.stringify(event));};

/** 🔐️ The notice of a replica that cannot read its worktree: its key and variables; on macOS `{binary}` names the process that the installed launch agent `label` (property list text `plist`) makes responsible (pure). */
export function replicaAccessNoticeV1(access:NonNullable<StatusReportV1["access"]>,label:string,plist:string|undefined):Readonly<{key:string;variables:Variables}>{
 const macos=access.platform==="darwin"||access.platform==="macos";
 return {key:`status.access.${access.state==="denied"?"denied":"waiting-for-consent"}`,variables:{worktree:access.worktree,platform:access.platform,hint:`@access.hint.${macos?"macos":"other"}`,...macos?{label,binary:responsibleBinaryV1(plist,"@access.program.unknown")}:{}}};
}

/** 🩺️ Selects confirmation guidance only for the two delete findings the confirm command accepts. */
export function replicaFindingNoticeV1(finding:NonNullable<NonNullable<StatusReportV1["health"]>["findings"]>[number],language:ReplicaLanguageV1):Readonly<{key:string;variables:Variables}>{
 const key=finding.kind==="publish-paused"||finding.kind==="apply-quarantined"?`status.health.finding.${finding.kind}`:"status.health.finding";
 return {key,variables:{kind:finding.kind,origin:finding.origin,count:finding.count,detail:finding[language]}};
}

function showStatus(report:StatusReportV1,say:(key:string,variables?:Variables)=>void,agent:Readonly<{label:string;plist:string|undefined}>,sayFinding:(finding:NonNullable<NonNullable<StatusReportV1["health"]>["findings"]>[number])=>void):void{
 if(report.access!==undefined){const notice=replicaAccessNoticeV1(report.access,agent.label,agent.plist);say(notice.key,notice.variables);}
 say("status.header",{origin:report.originId,group:report.groupId,store:report.storeRoot,state:report.reachable?"@status.reachable":"@status.unreachable"});
 if(report.sync)say("status.sync.on");else say("status.sync.off");
 if(report.daemon.running)say("status.daemon.running",{pid:report.daemon.pid??0});else say("status.daemon.stopped");
 if(report.disk!==undefined&&report.disk!==null){
  const gib=(bytes:number)=>`${(bytes/2**30).toFixed(1)} GiB`;
  say(report.disk.short?"status.disk.short":"status.disk.ok",{free:gib(report.disk.freeBytes),reserve:gib(report.disk.reserveBytes),waiting:report.queue.incoming});
 }
 say("status.queue",{files:report.files,incoming:report.queue.incoming,outgoing:report.queue.outgoing??"?",lost:report.lost});
 if(report.refused!==null&&report.refused>0)say("status.refused",{refused:report.refused});
 if(report.refusedPaths.recent.length>0){
  const reasons=new Map<string,number>();
  for(const item of report.refusedPaths.recent)reasons.set(item.reason,(reasons.get(item.reason)??0)+1);
  say("status.refusals",{count:report.refusedPaths.recent.length,total:report.refusedPaths.total,reasons:[...reasons].map(([reason,count])=>`${reason} ${count}`).join(", ")});
  for(const item of report.refusedPaths.recent.slice(-5).reverse())say("status.refusals.item",{reason:item.reason,path:item.path});
 }
 if(report.retired!==null)say("status.retired",{origin:report.originId,by:report.retired.by,reason:report.retired.reason===""?"-":report.retired.reason});
 if(report.daemon.busySeconds!==undefined)say("status.daemon.busy",{seconds:report.daemon.busySeconds});
 if(report.daemon.memory!==undefined){const {footprintMegabytes:footprint,residentMegabytes:resident,heapMegabytes:heap,budgetMegabytes:budget}=report.daemon.memory;say(footprint>budget?"status.daemon.memory.over":"status.daemon.memory",{footprint,resident,heap,budget});}
 if(report.code!==undefined&&report.code.source!=="worktree")say("status.code.fallback",{source:`@status.code.${report.code.source}`,phase:`@status.code.phase.${report.code.phase}`});
 if(report.health!==null){
  const seconds=(since:number):number=>Math.max(0,Math.floor((Date.now()-since)/1000));
  if(report.health.store!=="ok")say("status.health.store",{state:report.health.store,seconds:seconds(report.health.storeSinceMs)});
  if(report.health.pending!==null)say("status.health.pending",{digest:report.health.pending.code.slice(0,12),reason:report.health.pending.reason});
  if(report.health.trust.verifiedMs===null)say("status.health.trust.pending");
  else if(report.health.trust.lostMs!==null&&report.health.trust.verifiedMs<=report.health.trust.lostMs)say("status.health.trust.lost",{seconds:seconds(report.health.trust.lostMs),kind:report.health.trust.lostKind??"-"});
  for(const finding of report.health.findings??[])sayFinding(finding);
  for(const failure of report.health.failures)say("status.health.failure",{kind:failure.kind,count:failure.count,seconds:seconds(failure.lastMs)});
  for(const item of report.health.sidecars??[])say("status.health.sidecar",{name:item.name,state:`@status.sidecar.${item.state}`,pid:item.pid??"-",restarts:item.restarts,seconds:seconds(item.sinceMs),exit:item.lastExit??"-"});
 }
 if(report.store!==null){
  say("status.store.journal",{origins:report.store.journal.origins,segments:report.store.journal.segments,bytes:formatReplicaBytesV1(report.store.journal.bytes)});
  if(report.store.snapshot===null)say("status.store.nosnapshot");
  else say("status.store.snapshot",{origin:report.store.snapshot.origin,age:`${report.store.snapshot.ageSeconds}s`,bytes:formatReplicaBytesV1(report.store.snapshot.bytes)});
  say("status.store.reclaim",{segments:report.store.reclaimable.segments,bytes:formatReplicaBytesV1(report.store.reclaimable.bytes)});
  if(report.store.reclaimable.blobs!==null)say("status.store.blobs",{blobs:report.store.reclaimable.blobs.count,bytes:formatReplicaBytesV1(report.store.reclaimable.blobs.bytes),pending:report.store.reclaimable.blobs.pending,pendingbytes:formatReplicaBytesV1(report.store.reclaimable.blobs.pendingBytes)});
  if(report.store.last!==null)say("status.store.last",{age:`${Math.max(0,Math.floor((Date.now()-report.store.last.wallMs)/1000))}s`,blobs:report.store.last.blobs,bytes:formatReplicaBytesV1(report.store.last.blobBytes),pending:report.store.last.pending,pendingbytes:formatReplicaBytesV1(report.store.last.pendingBytes)});
 }
 say(`status.git.${report.git.reason}`,{tree:report.git.indexTree??"-",objects:(report.git.waitingFor??[]).map(oid=>oid.slice(0,12)).join(", ")||"-"});
 if(report.latency!==null){const tier=(row:Readonly<{passes:number;lastMs:number|null;dutyPercent:number|null}>):string=>row.lastMs===null?"-":`${row.lastMs} ms ${row.dutyPercent}%`,rows=report.latency.tiers;say("status.tiers",{hot:tier(rows.hot),sweep:tier(rows.sweep),file:tier(rows.file),walk:tier(rows.walk),view:tier(rows.view)});}
 if(report.latency!==null)say("status.latency",{publish:report.latency.samples.publish,apply:report.latency.samples.apply,publishp50:report.latency.publishMs.p50??"-",publishp95:report.latency.publishMs.p95??"-",applyp50:report.latency.applyMs.p50??"-",applyp95:report.latency.applyMs.p95??"-"});
 for(const lag of report.origins){
  if(lag.retired)say("status.origin.retired",{origin:lag.origin});
  else if(lag.rejoinRequired)say("status.origin.rejoin",{origin:lag.origin});
  else say("status.origin",{origin:lag.origin,events:lag.behindEvents,bytes:formatReplicaBytesV1(lag.behindBytes),age:lag.ageSeconds===null?"-":`${lag.ageSeconds}s`});
 }
}

const spellQuantiles=(quantiles:Readonly<{p50:number|null;p95:number|null}>):string=>`${quantiles.p50??"-"}/${quantiles.p95??"-"}`;
const spellLatency=(latency:LatencyReportV1|null):string=>latency===null?"-":`${spellQuantiles(latency.publishMs)}|${spellQuantiles(latency.applyMs)}`;

const differsKey=(report:FleetReportV1,item:Readonly<{originId:string;field:string}>):string=>report.rows.find(row=>row.originId===item.originId)?.basis==="checkpoint"&&["manifest","head.commit","indexTree","view.digest"].includes(item.field)?"fleet.differs.checkpoint":"fleet.differs";

async function showPeerStores(groupId:string,originId:string,say:(key:string,variables?:Variables)=>void):Promise<void>{
 if(originId!==`${groupId}-server`)return;
 let peers:readonly (readonly [string,string])[];
 try{const topology=readTopologyV1(),group=groupV1(topology,groupId);peers=Object.keys(group.peers).sort().map(peer=>[peer,peerStorePathV1(topology,group,peer)] as const);}catch{return;}
 for(const [peer,path] of peers)if(!await storeReachableV1(path,3000))say("status.peer.unreachable",{group:peer,path,own:groupId});
}

/** 🌱️ The boot fault of an origin (`origins/<origin>/boot-fault.json`, written by the boot program after identical failed ends in a row); `undefined` when there is none or it is unreadable. */
async function readBootFaultV1(storeRoot:string,originId:string):Promise<Readonly<{count:number;reason:string}>|undefined>{
 try{const value=JSON.parse(await readFile(join(dirname(attestPathV1(storeRoot,originId)),"boot-fault.json"),"utf8")) as {originId?:unknown;count?:unknown;reason?:unknown};return value.originId===originId&&Number.isSafeInteger(value.count)&&typeof value.reason==="string"?{count:value.count as number,reason:value.reason}:undefined;}catch{return undefined;}
}

/** 🛰️ Shows what the mesh sidecars probed: one table of the logins of every machine to every other machine of the roster (`probes` of `origins/<origin>/mesh.json`, one light call of the gate each, no status): the counts, then every pair that cannot log in with its reason, how long ago it was probed and the address tried; a store without any probe says so. @see ../🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json */
export async function showMeshLoginsV1(storeRoot:string,say:(key:string,variables?:Variables)=>void,nowMs:number=Date.now()):Promise<void>{
 const rows:{from:string;to:string;ok:boolean;reason:string;atMs:number;address?:string}[]=[],observers=new Set<string>();
 let origins:string[]=[];
 try{origins=(await readdir(join(storeRoot,"v1","origins"))).sort();}catch{}
 for(const from of origins){
  let probes:Record<string,{atMs?:unknown;ok?:unknown;reason?:unknown;address?:unknown}>|undefined;
  try{probes=(JSON.parse(await readFile(join(storeRoot,"v1","origins",from,"mesh.json"),"utf8")) as {probes?:typeof probes}).probes;}catch{}
  if(probes===undefined||probes===null||typeof probes!=="object")continue;
  for(const [to,row] of Object.entries(probes).sort(([left],[right])=>left<right?-1:1))if(Number.isSafeInteger(row?.atMs)&&typeof row.ok==="boolean"&&typeof row.reason==="string"){observers.add(from);rows.push({from,to,ok:row.ok,reason:row.reason,atMs:row.atMs as number,...typeof row.address==="string"?{address:row.address}:{}});}
 }
 if(rows.length===0){say("fleet.mesh.none");return;}
 say("fleet.mesh.header",{ok:rows.filter(row=>row.ok).length,total:rows.length,observers:observers.size,age:Math.max(0,Math.round((nowMs-Math.max(...rows.map(row=>row.atMs)))/1000))});
 for(const row of rows.filter(item=>!item.ok))say("fleet.mesh.row",{from:row.from,to:row.to,reason:`@fleet.mesh.reason.${row.reason}`,age:`${Math.max(0,Math.round((nowMs-row.atMs)/1000))}s`,address:row.address??"-"});
}

async function showFleet(report:FleetReportV1,say:(key:string,variables?:Variables)=>void,header:string,storeRoot:string):Promise<void>{
 say(header);
 for(const row of report.rows)say("fleet.row",{origin:row.originId,platform:row.platform??"-",age:row.ageSeconds===null?"-":`${row.ageSeconds}s`,lag:row.behindOrigins===null?"-":`${row.behindOrigins}/${row.incoming}`,basis:row.basis===undefined?"now":`cp:${row.checkpointSeconds??"-"}${row.checkpointSeconds===null||row.checkpointSeconds===undefined?"":"s"}`,sync:row.sync===null?"-":row.sync?"@fleet.on":"@fleet.off",code:row.code??"-",view:row.view===null?"-":`${row.view.modified}/${row.view.deleted}/${row.view.untracked}`,latency:spellLatency(row.latency),verdict:`@fleet.verdict.${row.verdict}`});
 for(const row of report.rows){
  const [activity,fault]=await Promise.all([readActivityV1(storeRoot,row.originId).catch(()=>undefined),readBootFaultV1(storeRoot,row.originId)]);
  if(activity!==undefined)say("fleet.activity",{origin:row.originId,stage:activity.stage,progress:activity.total>0?`${activity.done}/${activity.total}`:"-",age:`${Math.max(0,Math.round((Date.now()-activity.sinceMs)/1000))}s`,advanced:`${Math.max(0,Math.round((Date.now()-activity.progressMs)/1000))}s`});
  if(fault!==undefined)say("fleet.boot-fault",{origin:row.originId,count:fault.count,reason:fault.reason});
 }
 await showMeshLoginsV1(storeRoot,say);
 for(const item of report.warnings){
  const kind=item.kind==="stage"&&item.detail.startsWith("observe-")?"stage-observation":item.kind;
  say(`fleet.warning.${kind}`,{origin:item.originId,detail:item.detail});
 }
 for(const item of report.differing)say(differsKey(report,item),{origin:item.originId,field:item.field,value:item.value?.slice(0,80)??"-",expected:item.expected?.slice(0,80)??"-"});
 say(report.ok?"fleet.ok":"fleet.failed",{origins:report.rows.length,fresh:report.freshSeconds});
}

const readinessLine=(value:string):string=>value.replace(/[\u0000-\u001f\u007f-\u009f]/gu," ").trim();

/** 🚥️ Shows current readiness and labels older observations as last reported, with the worker's diagnostic text in the requested language. */
function showReadiness(rows:readonly ReadinessRowV1[],context:ReplicaCommandContextV1,languages:readonly ReplicaLanguageV1[]):void{
 const workers=rows.filter(row=>row.kind==="worker");
 if(workers.length===0)return;
 const counts={ready:0,stale:0,future:0,missing:0,workers:workers.length};
 for(const row of workers){
  if(row.currentReady===true)counts.ready+=1;
  if(row.freshness!=="fresh")counts[row.freshness]+=1;
 }
 for(const language of languages){
  const text=(key:string,variables:Variables={}):string=>replicaTextV1(language,key,variables);
  context.notice(text("fleet.ready.header"));
  for(const row of workers){
   const report=row.lastReport;
   if(report===null){context.notice(text("fleet.ready.absent",{origin:row.originId}));continue;}
   const current=row.freshness==="fresh";
   const state=current?report.state:text("fleet.ready.last",{freshness:text("fleet.ready."+row.freshness),state:report.state});
   const ready=text((row.currentReady??report.ready)?"fleet.ready.yes":"fleet.ready.no");
   const stage=report.stageCount===0?"-":`${report.stageIndex}/${report.stageCount}${report.stage===null?"":`:${readinessLine(report.stage)}`}`;
   const refusal=readinessLine(report.refusal?.[language]??"")||"-";
   const reason=readinessLine(report.reason?.[language]??"")||"-";
   const progress=readinessLine(report.tail.findLast(line=>readinessLine(line)!=="")??"").slice(0,300)||"-";
   context.notice(text("fleet.ready.row",{origin:row.originId,state,ready,stage,attempts:report.attempts,exit:report.exit??"-",peak:report.peakMegabytes??"-",age:row.ageSeconds===null?"-":`${row.ageSeconds}s`,digest:report.digest.slice(0,8),refusal,reason,progress}));
  }
  context.notice(text("fleet.ready.summary",counts));
 }
}

export const skippedV1=Symbol("scratch-full");

/** 🪫️ Runs one self-check step that needs scratch space and reports `skippedV1` instead of failing when the temporary directory is full (`ENOSPC`): a worker whose disk is full must not refuse every code update because of a check that cannot even create its mirror; the report names the skipped step and the finding `selfcheck.skipped` says so. */
export const scratchOrSkipV1=async(run:()=>Promise<string|null>):Promise<string|null|typeof skippedV1>=>run().catch((error:NodeJS.ErrnoException)=>error.code==="ENOSPC"?skippedV1:Promise.reject(error));

const viewCap=40;

async function viewDiff(originId:string,storeRoot:string,signal:AbortSignal,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const report=await viewDiffV1(storeRoot,originId,signal);
 const fleet=await fleetReportV1(storeRoot,Date.now(),signal);
 for(const row of fleet.rows.filter(item=>item.verdict!=="ok"&&item.verdict!=="off"&&item.verdict!=="retired"))say("fleet.diff.row",{origin:row.originId,verdict:`@fleet.verdict.${row.verdict}`,fields:row.differs.join(", ")||"-"});
 for(const item of fleet.differing)say(differsKey(fleet,item),{origin:item.originId,field:item.field,value:item.value?.slice(0,80)??"-",expected:item.expected?.slice(0,80)??"-"});
 const diverged=fleet.rows.filter(row=>row.verdict==="diverged").length;
 if(report.here===null){say("fleet.diff.nohere",{origin:originId});return {exitCode:1};}
 for(const origin of report.unavailable)say("fleet.diff.unavailable",{origin});
 for(const item of report.differing){
  say("fleet.diff.origin",{origin:item.originId,there:item.onlyThere.length,here:item.onlyHere.length});
  for(const line of item.onlyThere.slice(0,viewCap))say("fleet.diff.there",{origin:item.originId,line});
  if(item.onlyThere.length>viewCap)say("fleet.diff.more",{count:item.onlyThere.length-viewCap});
  for(const line of item.onlyHere.slice(0,viewCap))say("fleet.diff.here",{origin:originId,line});
  if(item.onlyHere.length>viewCap)say("fleet.diff.more",{count:item.onlyHere.length-viewCap});
 }
 const bad=report.differing.length+report.unavailable.length;
 const checkpointed=fleet.rows.some(row=>row.basis==="checkpoint");
 if(checkpointed&&diverged===0&&bad>0)say("fleet.diff.moving",{count:bad});
 else say(bad===0?"fleet.diff.same":"fleet.diff.failed",{origin:originId,count:bad});
 return {exitCode:(checkpointed?diverged===0:bad===0)?0:1};
}

const nextHlc=(now:number,previous:string|undefined,originId:string):string=>{
 const last=previous===undefined?undefined:parseHlcV1(previous);
 return last!==undefined&&last.ms>=now?formatHlcV1({ms:last.ms,counter:last.counter+1},originId):formatHlcV1({ms:now,counter:0},originId);
};

async function retire(parsed:ReplicaArgumentsV1,options:ReplicaOptionsV1,storeRoot:string,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const origin=parsed.target,undo=parsed.flags.has("--undo"),force=parsed.flags.has("--force"),reason=parsed.values["--reason"];
 if(origin===undefined)throw Error(both("error.retire.origin"));
 if(undo&&(force||reason!==undefined||parsed.flags.has("--stay")))throw Error(both("error.retire.options"));
 if(origin===options.originId){say("error.retire.own",{origin});return {exitCode:1};}
 if(!await storeReachableV1(storeRoot)){say("error.retire.store",{store:storeRoot});return {exitCode:1};}
 if(!(await listOriginsV1(storeRoot)).includes(origin)){say("error.retire.unknown",{origin,store:storeRoot});return {exitCode:1};}
 const current=await readRetirementV1(storeRoot,origin),now=Date.now();
 if(undo&&current?.retired!==true){say("retire.notretired",{origin});return {exitCode:0};}
 if(!undo){
  if(current?.retired===true){say("retire.already",{origin,by:current.by});return {exitCode:0};}
  const attested=await readAttestationV1(storeRoot,origin),age=attested===undefined?undefined:Math.max(0,Math.floor((now-attested.wallMs)/1000));
  if(!force&&attested===undefined&&await stat(attestPathV1(storeRoot,origin)).then(()=>true,()=>false)){say("error.retire.unreadable",{origin});return {exitCode:1};}
  if(!force&&age!==undefined&&age<=freshSecondsV1){say("error.retire.alive",{origin,age});return {exitCode:1};}
 }
 const hlc=nextHlc(now,current?.hlc,options.originId);
 await writeRetirementV1(storeRoot,{version:1,originId:origin,by:options.originId,hlc,wallMs:parseHlcV1(hlc).ms,reason:undo?"":reason??"",retired:!undo,...undo?{probation:{untilMs:now+RETIREMENT_POLICY_V1.probationMilliseconds}}:parsed.flags.has("--stay")?{}:{autoLift:true}});
 say(undo?"retire.undone":"retire.done",{origin,by:options.originId});
 return {exitCode:0};
}

/** 🅿️ `park <origin> [--reason text]` writes `origins/<origin>/parked.json` (the daemon of the origin pauses follow and publish); `unpark <origin>` removes it through the lift gate and refuses an origin below the protocol of this code. */
async function park(parsed:ReplicaArgumentsV1,options:ReplicaOptionsV1,storeRoot:string,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const origin=parsed.target,lift=parsed.operation==="unpark";
 if(origin===undefined)throw Error(both(lift?"error.unpark.origin":"error.park.origin"));
 if(!await storeReachableV1(storeRoot)){say("error.retire.store",{store:storeRoot});return {exitCode:1};}
 if(!(await listOriginsV1(storeRoot)).includes(origin)){say("error.retire.unknown",{origin,store:storeRoot});return {exitCode:1};}
 if(!lift){say(await parkV1(storeRoot,origin,options.originId,parsed.values["--reason"]??"",Date.now())==="parked"?"park.done":"park.already",{origin,by:options.originId});return {exitCode:0};}
 const result=await unparkV1(storeRoot,origin);
 if(result.resumed){say("unpark.done",{origin});return {exitCode:0};}
 if(result.reason==="not-parked"){say("unpark.notparked",{origin});return {exitCode:0};}
 say("unpark.refused",{origin,protocol:result.protocol===null?"none":String(result.protocol),need:String(REPLICA_PROTOCOL_V1)});return {exitCode:1};
}

const timeOf=(text:string|undefined,fallback:number):number=>{
 if(text===undefined)return fallback;
 const value=/^[0-9]+$/u.test(text)?Number(text):Date.parse(text);
 if(!Number.isSafeInteger(value)||value<0)throw Error(both("undo.window"));
 return value;
};

async function storeOf(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1):Promise<Readonly<{worktree:string;storeRoot:string}>>{
 const worktree=where(context.root,parsed.values["--worktree"]??context.root),given=parsed.values["--store"],machine=await machineOf(worktree);
 return {worktree,storeRoot:given!==undefined?where(context.root,given):machine?.storeRoot??readTopologyV1().storeMount[platformV1()]};
}

async function confirm(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const worktree=where(context.root,parsed.values["--worktree"]??context.root),origin=parsed.values["--origin"],discard=parsed.flags.has("--discard");
 if(discard&&origin===undefined){say("confirm.discard");return {exitCode:1};}
 const health=await readHealthV1(worktree);
 if(health===undefined){say("confirm.unreadable",{reason:"health.json"});return {exitCode:1};}
 const found=(health.findings??[]).find(item=>origin===undefined?item.kind==="publish-paused":item.kind==="apply-quarantined"&&item.origin===origin);
 if(found===undefined){say("confirm.nothing");return {exitCode:1};}
 for(const language of replicaLanguagesV1(parsed.values["--language"],context.environment))context.notice(found[language]);
 await writeDeleteConfirmV1(join(worktree,".cache","f"),{version:1,wallMs:Date.now(),scope:origin===undefined?"publish":"origin",...origin===undefined?{}:{origin},decision:discard?"discard":"confirm",count:found.count});
 say("confirm.recorded",{count:found.count,scope:origin===undefined?"publish":`${origin}${discard?" (discard)":""}`});
 return {exitCode:0};
}

/** 🔓️ Lists the members of the set `--origin` never completed and releases them on this machine once `--count` names their number. */
async function releaseSet(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const origin=parsed.values["--origin"];
 if(origin===undefined){say("releaseSet.origin");return {exitCode:1};}
 const {worktree,storeRoot}=await storeOf(parsed,context),record=readOpenSetV1(storeRoot,origin);
 const released=record===undefined?0:releasedOfSetV1(worktree,origin,record.id),held=record===undefined||record.complete?[]:record.members.slice(released);
 if(record===undefined||held.length===0){say("releaseSet.none",{origin});return {exitCode:1};}
 const wanted=new Set(held),paths=new Map<string,string>(),segments=join(storeRoot,"v1","origins",origin,"segments");
 for(const name of await readdir(segments)){
  context.signal.throwIfAborted();
  for(const line of (await readFile(join(segments,name),"utf8")).split("\n")){
   if(line==="")continue;
   const event=JSON.parse(line) as {hlc:string;path:string};
   if(wanted.has(event.hlc))paths.set(event.hlc,event.path);
  }
 }
 say("releaseSet.list",{origin,count:held.length});
 for(const hlc of held)say("releaseSet.member",{path:paths.get(hlc)??hlc});
 if(parsed.values["--count"]!==String(record.count)){say("releaseSet.confirm",{origin,count:record.count});return {exitCode:1};}
 releaseSetV1(worktree,origin,record.id,record.count,Date.now());
 say("releaseSet.released",{origin,count:held.length});
 return {exitCode:0};
}

async function undo(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const origin=parsed.values["--origin"],since=parsed.values["--since"];
 if(origin===undefined){say("undo.origin");return {exitCode:1};}
 if(since===undefined){say("undo.window");return {exitCode:1};}
 const sinceMs=timeOf(since,0),untilMs=timeOf(parsed.values["--until"],Date.now()),{worktree,storeRoot}=await storeOf(parsed,context);
 if(sinceMs>untilMs)throw Error(both("undo.window"));
 let last=0;
 const dryRun=parsed.flags.has("--dry-run"),report=await undoDeletesV1(storeRoot,worktree,{origin,sinceMs,untilMs,dryRun},{signal:context.signal,progress:(stage,done,total)=>{if(done>=total||Date.now()-last>=250){last=Date.now();say(stage==="scan"?"undo.scan":"undo.restore",{origin,done,total});}}});
 if(parsed.flags.has("--json"))context.write(JSON.stringify(report));
 say("undo.report",{mode:dryRun?"@undo.mode.dry":"@undo.mode.apply",origin,candidates:report.candidates,present:report.present,restored:report.restored,links:report.links,blocked:report.blocked,missing:report.missingBlob,mismatch:report.mismatch,unknown:report.unknown,scanned:report.scanned});
 if(report.cancelled){say("undo.cancelled");return {exitCode:130};}
 return {exitCode:0};
}

async function intend(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const revert=parsed.flags.has("--revert"),prefix=(parsed.values["--path"]??parsed.values["--prefix"])?.replace(/^\.\//u,"").replace(/\/+$/u,""),maximum=Number(parsed.values["--max"]??(revert?"1":"")),minutes=Number(parsed.values["--minutes"]??"60");
 if(prefix===undefined||prefix===""||isAbsolute(prefix)||prefix.includes("\\")||prefix.split("/").some(part=>part===""||part==="."||part==="..")){say(revert?"intend.path":"intend.prefix");return {exitCode:1};}
 if(!Number.isSafeInteger(maximum)||maximum<1||maximum>10_000_000||!Number.isSafeInteger(minutes)||minutes<1||minutes>240){say("intend.maximum");return {exitCode:1};}
 const {worktree,storeRoot}=await storeOf(parsed,context),origin=parsed.values["--origin"]??(await machineOf(worktree))?.originId;
 if(origin===undefined){say("intend.origin");return {exitCode:1};}
 const now=Date.now(),id=`${now.toString(36)}-${randomBytes(3).toString("hex")}`,agent=parsed.values["--agent"];
 await writeDeleteIntentV1(storeRoot,{version:1,id,origin,prefix,maximum,wallMs:now,untilMs:now+minutes*60_000,reason:parsed.values["--reason"]??"",...agent===undefined?{}:{agent},...revert?{kind:"revert" as const}:{}});
 say(revert?"intend.recorded.revert":"intend.recorded",{id,origin,maximum,prefix,until:new Date(now+minutes*60_000).toISOString()});
 return {exitCode:0};
}

async function quarantine(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const origin=parsed.values["--origin"],since=parsed.values["--since"];
 if(parsed.flags.has("--reassert")){
  const stale=parsed.values["--stale"],paths=(parsed.values["--path"]??"").split(",").filter(path=>path!=="");
  if(stale===undefined||paths.length===0){say("quarantine.reassert.arguments");return {exitCode:1};}
  const {worktree,storeRoot}=await storeOf(parsed,context),dryRun=parsed.flags.has("--dry-run"),rows=await reassertHeadPathsV1(storeRoot,worktree,{paths,stale,dryRun},{signal:context.signal});
  if(parsed.flags.has("--json"))context.write(JSON.stringify(rows));
  for(const row of rows)say("quarantine.reassert.row",{path:row.path,sha:row.sha256.slice(0,8),stale:stale.slice(0,8),outcome:row.outcome});
  if(!dryRun){const queued=rows.filter(row=>row.outcome==="reasserted").map(row=>row.path);if(queued.length>0)await writeHintV1(worktree,queued);}
  return {exitCode:rows.every(row=>row.outcome==="reasserted"||row.outcome==="would-reassert")?0:1};
 }
 if(origin===undefined){say("quarantine.origin");return {exitCode:1};}
 if(since===undefined){say("quarantine.window");return {exitCode:1};}
 const {worktree,storeRoot}=await storeOf(parsed,context),origins=origin.split(",").filter(name=>name!==""),dryRun=parsed.flags.has("--dry-run");
 if(parsed.flags.has("--release")){
  const released=await releaseHeldPutsV1(storeRoot,worktree,{origins,sinceMs:timeOf(since,0),dryRun},{signal:context.signal});
  if(parsed.flags.has("--json"))context.write(JSON.stringify(released));
  for(const row of released.rows)say("quarantine.release.row",{path:row.path,origin:row.origin,hlc:row.hlc,outcome:row.outcome});
  say("quarantine.release.report",{mode:dryRun?"@undo.mode.dry":"@undo.mode.apply",origins:origins.join(", "),released:released.released,stale:released.stale,applied:released.applied,deletes:released.deletes,scanned:released.scanned});
  return {exitCode:0};
 }
 const report=await quarantineStalePutsV1(storeRoot,worktree,{origins,sinceMs:timeOf(since,0),dryRun},{signal:context.signal});
 if(parsed.flags.has("--json"))context.write(JSON.stringify(report));
 if(!dryRun){const changed=report.rows.filter(row=>row.outcome==="restored"||row.outcome==="reasserted").map(row=>row.path);if(changed.length>0)await writeHintV1(worktree,changed);}
 for(const row of report.rows)say("quarantine.row",{path:row.path,stale:row.stale.slice(0,8),restored:row.restored.slice(0,8),origin:row.origin,hlc:row.hlc,outcome:row.outcome});
 say("quarantine.report",{mode:dryRun?"@undo.mode.dry":"@undo.mode.apply",candidates:report.candidates,origins:origins.join(", "),restored:report.restored,reasserted:report.reasserted,changed:report.changed,missing:report.missing,scanned:report.scanned});
 return {exitCode:0};
}

async function restore(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const path=parsed.values["--path"],batch=parsed.values["--batch"];
 if(path!==undefined&&batch!==undefined){say("restore.target");return {exitCode:1};}
 const {worktree,storeRoot}=await storeOf(parsed,context);
 if(parsed.flags.has("--audit")){
  const rows=await readDeleteDecisionsV1(join(worktree,".cache","f"),200);
  if(parsed.flags.has("--json"))context.write(JSON.stringify(rows));
  if(rows.length===0)say("restore.audit.none");
  for(const row of rows)say("restore.audit.row",{time:new Date(row.wallMs).toISOString(),kind:row.kind,count:row.count,origin:row.origin,machine:row.machine,pid:row.pid,reason:row.reason,paths:row.sample.join(", ")});
  return {exitCode:0};
 }
 if(path===undefined&&batch===undefined){
  const rows=await listDeleteBatchesV1(storeRoot,Date.now()-DELETE_TRASH_RETENTION_MILLISECONDS_V1);
  if(parsed.flags.has("--json"))context.write(JSON.stringify(rows));
  if(rows.length===0)say("restore.none",{hours:DELETE_TRASH_RETENTION_MILLISECONDS_V1/3_600_000});
  for(const row of rows)say("restore.row",{id:row.id,count:row.count,origin:row.origin,machine:row.machine,pid:row.pid,reason:row.reason,time:new Date(row.wallMs).toISOString(),process:row.process??"@restore.unknown",intent:row.intent??"@restore.nointent",paths:row.sample.join(", ")});
  return {exitCode:0};
 }
 let last=0;
 const dryRun=parsed.flags.has("--dry-run"),report=await restoreDeletedV1(storeRoot,worktree,{...path===undefined?{}:{target:path},...batch===undefined?{}:{batch},dryRun},{signal:context.signal,progress:(stage,done,total)=>{if(stage==="restore"&&(done>=total||Date.now()-last>=250)){last=Date.now();say("restore.progress",{done,total});}}});
 if(parsed.flags.has("--json"))context.write(JSON.stringify(report));
 say("restore.report",{mode:dryRun?"@undo.mode.dry":"@undo.mode.apply",candidates:report.candidates,present:report.present,restored:report.restored,links:report.links,blocked:report.blocked,missing:report.missingBlob,mismatch:report.mismatch,unknown:report.unknown});
 if(report.cancelled){say("restore.cancelled");return {exitCode:130};}
 return {exitCode:report.candidates===0?1:0};
}

async function relocate(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const values=parsed.values,target=values["--to"],phase=values["--phase"]??"all";
 if(target===undefined)throw Error(both("error.relocate.to"));
 if(!["prepare","move","finish","all"].includes(phase))throw Error(both("error.relocate.phase"));
 const from=where(context.root,values["--worktree"]??context.root),to=where(context.root,target);
 say("relocate.start",{from,to,phase});
 try{
  const result=await relocateV1({from,to,phase:phase as RelocatePhaseV1,waitSeconds:values["--wait"]===undefined?0:whole("--wait",values["--wait"],0,86400)},context.signal,stream(context));
  if(result.join!==undefined&&result.join.differing>0)say("join.rebaseline",{count:result.join.differing});
  if(result.verify!==undefined)say("relocate.verified",{checked:result.verify.checked});
  say("relocate.done",{step:result.step,origin:(await machineOf(to)??await machineOf(from))?.originId??"-",from,to});
  return {exitCode:0};
 }catch(error){
  if(error instanceof RelocateRefusedV1){say(`error.relocate.${error.reason}`);return {exitCode:1};}
  throw error;
 }
}

const conflictHomeOf=(worktree:string,storeRoot:string,originId:string):ConflictHomeV1=>({directory:localPathsV1(worktree).directory,storeRoot,originId,now:Date.now});

async function noticeConflicts(home:ConflictHomeV1,say:(key:string,variables?:Variables)=>void):Promise<void>{
 const pending=await pendingNoticeV1(home).catch(()=>[]);
 if(pending.length>0)say("conflicts.notice",{count:pending.length});
}

const sha256Pattern=/^[0-9a-f]{64}$/u;

async function conflicts(parsed:ReplicaArgumentsV1,options:ReplicaOptionsV1,context:ReplicaCommandContextV1,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const values=parsed.values,home=conflictHomeOf(options.worktree,options.storeRoot,options.originId),show=values["--show"];
 if(show!==undefined){
  if(!sha256Pattern.test(show))throw Error(both("error.value",{option:"--show"}));
  if(values["--out"]===undefined)throw Error(both("conflicts.out"));
  const file=where(context.root,values["--out"]),result=await retrieveConflictV1(options.storeRoot,show,file,context.signal);
  if(result==="ok"){say("conflicts.shown",{sha:show,file,bytes:(await stat(file)).size});return {exitCode:0};}
  say(result==="missing"?"conflicts.missing":"conflicts.corrupt",{sha:show});
  return {exitCode:1};
 }
 const resolve=values["--resolve"];
 if(resolve!==undefined){
  const picked=(["--keep-local","--take-theirs","--merge"] as const).filter(flag=>parsed.flags.has(flag));
  if(picked.length!==1)throw Error(both("conflicts.resolve.choice"));
  const choice=picked[0]!.slice(2) as "keep-local"|"take-theirs"|"merge";
  if(!openConflictsV1(options.worktree).has(resolve)){say("conflicts.resolve.none",{path:resolve});return {exitCode:1};}
  queueResolutionV1(options.worktree,resolve,choice);
  say("conflicts.resolve.queued",{path:resolve,choice:`@conflicts.choice.${choice}`});
  return {exitCode:0};
 }
 const own=(await readLocalConflictsV1(home)).map(publicConflictV1),loser=values["--loser"];
 const seen=new Set(own.map(item=>`${item.path}\0${item.winnerHlc}\0${item.loserSha256}`)),stored=(await listConflictsV1(options.storeRoot).catch(()=>[])).filter(item=>!seen.has(`${item.path}\0${item.winnerHlc}\0${item.loserSha256}`));
 const records=[...stored,...own].filter(item=>loser===undefined||item.loserOrigin===loser).sort((left,right)=>left.atMs-right.atMs);
 if(parsed.flags.has("--json"))context.write(JSON.stringify(records));
 else if(records.length===0)say("conflicts.none");
 else{
  say("conflicts.header",{count:records.length});
  for(const item of records)say("conflicts.item",{time:new Date(item.atMs).toISOString(),path:item.path,loser:item.loserOrigin,winner:item.winnerOrigin,operation:item.winnerOperation,sha:item.loserSha256.slice(0,12),state:item.retrievable?"@conflicts.state.retrievable":"@conflicts.state.gone"});
 }
 if(parsed.flags.has("--ack"))say("conflicts.acked",{count:await acknowledgeConflictsV1(home)});
 return {exitCode:0};
}

async function touch(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const hook=parsed.flags.has("--hook"),stdin=parsed.flags.has("--stdin"),worktree=where(context.root,parsed.values["--worktree"]??context.root),read=context.readStdin??(async()=>"");
 if(hook){
  try{
   const machine=await machineOf(worktree);
   if(machine===undefined)return {exitCode:0};
   await noticeConflicts(conflictHomeOf(worktree,machine.storeRoot,machine.originId),say);
   const accepted:string[]=[];
   for(const path of parseHookInputV1(await read()))if(await normaliseHintPathV1(worktree,path)!==undefined)accepted.push(path);
   if(accepted.length>0)await writeHintV1(worktree,accepted);
  }catch{}
  return {exitCode:0};
 }
 if((parsed.paths.length>0?1:0)+(stdin?1:0)!==1)throw Error(both("error.touch"));
 const machine=await machineOf(worktree);
 if(machine===undefined)throw Error(both("error.identity"));
 await noticeConflicts(conflictHomeOf(worktree,machine.storeRoot,machine.originId),say);
 const accepted:string[]=[];
 for(const path of stdin?parseHintTextV1(await read()):parsed.paths)if(await normaliseHintPathV1(worktree,path)!==undefined)accepted.push(path);
 if(accepted.length===0){say("touch.none",{worktree});return {exitCode:1};}
 await writeHintV1(worktree,accepted);
 say("touch.done",{count:accepted.length,worktree});
 return {exitCode:0};
}

async function execute(parsed:ReplicaArgumentsV1,context:ReplicaCommandContextV1,say:(key:string,variables?:Variables)=>void):Promise<ReplicaCommandResultV1>{
 const values=parsed.values,sink=stream(context),signal=context.signal;
 if(parsed.operation==="relay"){
  const machine=await machineOf(where(context.root,values["--worktree"]??context.root)),groupId=values["--group"]??machine?.groupId;
  if(groupId===undefined)throw Error(both("error.group"));
  const topology=readTopologyV1(),group=groupV1(topology,groupId),given=values["--store"],ownStore=given!==undefined?where(context.root,given):machine?.storeRoot??topology.storeMount[platformV1()];
  const peers=values["--peers"]===undefined?group.peers as Readonly<Record<string,string>>:peersOf(context.root,values["--peers"]),poll=values["--poll"]===undefined?topology.replica.pollMilliseconds*4:whole("--poll",values["--poll"],10,3600000);
  const concurrency=values["--concurrency"]===undefined?undefined:whole("--concurrency",values["--concurrency"],1,64);
  say("relay.start",{group:groupId,peers:Object.keys(peers).length,store:ownStore});
  if(parsed.flags.has("--once")){
   let bytes=0;
   for(const [peerGroup,peerStore] of Object.entries(peers)){
    const result=await relayOnceV1(ownStore,peerStore,await homedOriginsV1(peerStore,peerGroup),signal,sink,true,concurrency);
    bytes+=result.bytes;
   }
   say("relay.done",{bytes:formatReplicaBytesV1(bytes)});
   return {exitCode:0};
  }
  const consolidateMinutes=values["--consolidate-minutes"]===undefined?1440:whole("--consolidate-minutes",values["--consolidate-minutes"],0,10080);
  const minutes=values["--bootstrap-minutes"]===undefined?topology.replica.bootstrapMinutes:whole("--bootstrap-minutes",values["--bootstrap-minutes"],1,10080);
  const relaySink=(event:Parameters<typeof sink>[0]):void=>{sink(event);if(event.event==="store-unreachable"&&event.groupId!==undefined)say("relay.peer.unreachable",{group:event.groupId,path:event.path??"-",own:groupId});else if(event.event==="store-reachable"&&event.groupId!==undefined)say("relay.peer.reachable",{group:event.groupId});};
  await rotateServiceLogsV1();
  const rotation=setInterval(()=>{void rotateServiceLogsV1();},serviceLogPolicyV1.intervalMilliseconds);
  rotation.unref();
  await Promise.all([relayV1({ownStore,peers,pollMilliseconds:poll,concurrency},signal,relaySink),machine===undefined||consolidateMinutes===0?Promise.resolve():refreshConsolidationV1({worktree:where(context.root,values["--worktree"]??context.root),storeRoot:ownStore,minutes:consolidateMinutes},signal,sink),machine===undefined?Promise.resolve():refreshBootstrapV1({worktree:where(context.root,values["--worktree"]??context.root),storeRoot:ownStore,originId:machine.originId,minutes},signal,sink),machine===undefined||machine.originId!==`${machine.groupId}-server`?Promise.resolve():refreshKitV1({root:where(context.root,values["--worktree"]??context.root),moduleRoot:resolve(import.meta.dirname,"..",".."),store:ownStore,originId:machine.originId,digestOf:codeDigestV1,attested:async()=>(await readAttestationV1(ownStore,machine.originId))?.code,minutes,sink},signal)]);
  clearInterval(rotation);
  say("relay.stopped");
  return {exitCode:0};
 }
 if(parsed.operation==="touch")return touch(parsed,context,say);
 if(parsed.operation==="bootstrap-archive"||parsed.operation==="bootstrap-settle")return {exitCode:await runBootstrapCommandV1(parsed.operation,parsed.flags.has("--force")?{...values,"--force":"1"}:values,{root:context.root,signal,write:context.write,say,format:formatReplicaBytesV1})};
 if(parsed.operation==="relocate")return relocate(parsed,context,say);
 if(parsed.operation==="self-check"){
  const root=resolve(import.meta.dirname,"..",".."),checked0=await selfCheckV1(root,signal),state=checked0.ok?await scratchOrSkipV1(()=>dryOpenReplicaV1(context.root)):null,smoke=checked0.ok&&(state===null||state===skippedV1)?await scratchOrSkipV1(()=>smokeBootV1(signal,values["--boot-seconds"]===undefined?undefined:whole("--boot-seconds",values["--boot-seconds"],1,86_400)*1000)):null,skipped=[state===skippedV1?"dry-open":"",smoke===skippedV1?"smoke-boot":""].filter(name=>name!==""),failure=typeof state==="string"?`local state cannot be opened: ${state}`:typeof smoke==="string"?`the daemon does not boot: ${smoke}`:null,checked=failure===null?checked0:{...checked0,ok:false,error:failure},report={...checked,...skipped.length===0?{}:{skipped},digest:checked.ok?await codeDigestV1(root).catch(()=>null):null};
  context.write(JSON.stringify(report));
  if(report.ok)say("selfcheck.ok",{modules:report.modules,schemas:report.schemas,texts:report.texts});else say("selfcheck.failed",{error:report.error??"-"});
  if(report.ok&&skipped.length>0)say("selfcheck.skipped",{checks:skipped.join(", "),temporary:tmpdir()});
  return {exitCode:report.ok?0:1};
 }
 if(parsed.operation==="confirm")return confirm(parsed,context,say);
 if(parsed.operation==="release-set")return releaseSet(parsed,context,say);
 if(parsed.operation==="undo")return undo(parsed,context,say);
 if(parsed.operation==="intend")return intend(parsed,context,say);
 if(parsed.operation==="restore")return restore(parsed,context,say);
 if(parsed.operation==="quarantine")return quarantine(parsed,context,say);
 const resolved=await resolveOptions(parsed,context),{options,storeRoot}=resolved;
 if(parsed.operation==="sync"){
  const on=parsed.flags.has("--on")||parsed.target==="on",off=parsed.flags.has("--off")||parsed.target==="off";
  if(on===off||parsed.target!==undefined&&parsed.target!=="on"&&parsed.target!=="off")throw Error(both("error.sync"));
  const intent=parsed.values["--intent"];
  if(intent!==undefined&&(on||(intent!=="deliberate"&&intent!=="temporary")))throw Error(both("error.sync-intent"));
  await setSyncEnabledV1(resolved.worktree,on,intent);
  say(on?"sync.on":"sync.off",{worktree:resolved.worktree});
  return {exitCode:0};
 }
 if(parsed.operation==="repair"){
  await requestRepairV1(resolved.worktree);
  say("repair.requested",{worktree:resolved.worktree});
  return {exitCode:0};
 }
 if(parsed.operation==="rebase"){
  await requestRebaseV1(resolved.worktree);
  say("rebase.requested",{worktree:resolved.worktree});
  return {exitCode:0};
 }
 if(parsed.operation==="retire")return retire(parsed,options,storeRoot,say);
 if(parsed.operation==="park"||parsed.operation==="unpark")return park(parsed,options,storeRoot,say);
 if(parsed.operation==="edit-health")return {exitCode:await editHealthCommandV1({worktree:resolved.worktree,storeRoot,originId:options.originId,languages:replicaLanguagesV1(values["--language"],context.environment),json:parsed.flags.has("--json"),own:parsed.flags.has("--own"),...values["--wait"]===undefined?{}:{waitSeconds:whole("--wait",values["--wait"],0,3600)},write:context.write,signal})};
 if(parsed.operation==="fleet"){
  if(parsed.flags.has("--diff")){
   if(parsed.flags.has("--json")||values["--wait"]!==undefined)throw Error(both("error.fleet.diff"));
   return viewDiff(options.originId,storeRoot,signal,say);
  }
  const wait=values["--wait"]===undefined?0:whole("--wait",values["--wait"],0,86400),deadline=Date.now()+wait*1000;
  let report=await fleetReportV1(storeRoot,Date.now(),signal);
  while(!report.ok&&wait>0&&Date.now()<deadline&&!signal.aborted){
   say("fleet.waiting",{seconds:Math.max(0,Math.ceil((deadline-Date.now())/1000)),pending:report.rows.filter(row=>row.verdict!=="ok"&&row.verdict!=="off"&&row.verdict!=="retired").length});
   await sleepUnlessAborted(Math.min(1000,Math.max(0,deadline-Date.now())),signal);
   if(!signal.aborted)report=await fleetReportV1(storeRoot,Date.now(),signal);
  }
  if(signal.aborted)return {exitCode:130};
  if(parsed.flags.has("--json")){requireAttestShapeV1("Report",report,"Closed fleet report required");context.write(JSON.stringify(report));}
  else{await showFleet(report,say,"fleet.header",storeRoot);showReadiness(await readinessReportV1(storeRoot),context,replicaLanguagesV1(parsed.values["--language"],context.environment));}
  const blocked=await listAccessV1(storeRoot);
  for(const item of blocked)say("fleet.access",{origin:item.originId,worktree:item.worktree,state:item.state});
  if(!parsed.flags.has("--json"))await showPeerStores(options.groupId,options.originId,say);
  return {exitCode:report.ok&&blocked.length===0?0:1};
 }
 if(parsed.operation==="seed"){
  say("seed.start",{worktree:resolved.worktree,store:storeRoot,origin:options.originId,group:options.groupId});
  const result=await seedV1(options,signal,sink);
  await installBootStageV1(resolved.worktree,join(import.meta.dirname,"..","🛟️supervisor","🟦️.ts")).catch(()=>{});
  say("seed.done",{files:result.published,bytes:formatReplicaBytesV1(result.bytes)});
  return {exitCode:0};
 }
 if(parsed.operation==="join"){
  say("join.start",{worktree:resolved.worktree,store:storeRoot,origin:options.originId,group:options.groupId});
  const result=await joinV1(options,signal,sink);
  await installBootStageV1(resolved.worktree,join(import.meta.dirname,"..","🛟️supervisor","🟦️.ts")).catch(()=>{});
  if(result.differing>0)say("join.rebaseline",{count:result.differing});
  say("join.done",{files:result.files,adopted:result.adopted,queued:result.queued});
  return {exitCode:result.queued>0?1:0};
 }
 if(parsed.operation==="run"){
  say("run.start",{worktree:resolved.worktree,store:storeRoot,origin:options.originId,group:options.groupId});
  let restarting=false;
  const fallback=readFallbackV1(context.environment);
  await runV1({...options,editHealth:true,watchRoot:context.environment.SEMIO_FLEET_CODE_WATCH,...fallback===undefined?{}:{fallback}},signal,event=>{
   if(event.event==="restarting")restarting=true;
   if(event.event==="store-stuck")say("event.store-stuck",{seconds:String(event.seconds??0),reason:event.reason??"-"});
   if(event.event==="restart-refused")say("event.restart-refused",{digest:(event.reason??"").slice(0,12),reason:event.message??"-"});
   if(event.event==="code-reverted")say("event.code-reverted",{digest:(event.reason??"").slice(0,12),reason:event.message??"-"});
   if(event.event==="retired")say("event.retired",{origin:options.originId,by:event.origin??"-",reason:event.message===""?"-":event.message??"-"});
   if(event.event==="superseded")say("event.superseded",{path:event.path??"",winner:event.winner??"",reason:event.reason??"-"});
   if(event.event==="held-ancestor")say("event.held-ancestor",{origin:event.origin??"",path:event.path??"",sha:(event.loser??"").slice(0,12),commit:(event.reason??"").slice(0,12)});
   if(event.event==="stale-put-held")say("event.stale-put-held",{origin:event.origin??"",path:event.path??"",sha:(event.loser??"").slice(0,12),base:(event.message??"").split("base=")[1]?.split(" ")[0]??"-"});
   if(event.event==="stale-base-write")say("event.stale-base-write",{path:event.path??"",sha:(event.loser??"").slice(0,12),base:event.hlc??"-"});
   if(event.event==="stale-republish")say("event.stale-republish",{path:event.path??""});
   if(event.event==="conflict")say("event.conflict",{path:event.path??"",winner:event.winner??"-",sha:(event.loser??"").slice(0,12)});
   if(event.event==="merged")say("event.merged",{path:event.path??"",lost:event.lost??""});
   if(event.event==="fence-open")say("event.fence-open",{count:event.count??0});
   if(event.event==="held-back")say("event.held-back",{path:event.path??"",winner:event.winner??"-",lost:event.lost??""});
   if(event.event==="drift")say("event.drift",{fields:event.reason??"-",attempt:event.count??0});
   if(event.event==="linearised")say(event.reason==="duplicate"?"event.linearised.duplicate":(event.count??0)>0?"event.linearised.conflict":"event.linearised",{path:event.path??"",winner:(event.winner??"").slice(0,12),loser:(event.loser??"").slice(0,12),result:(event.result??"").slice(0,12),count:event.count??0});
   sink(event);
  });
  say(restarting?"run.restarting":"run.stopped");
  return {exitCode:0};
 }
 if(parsed.operation==="status"){
  const report=await statusV1(options,parsed.flags.has("--deep"),signal);
  if(parsed.flags.has("--json"))context.write(JSON.stringify(report));
  else{
   const agent=macosReplicaAgentV1(context.environment.HOME??homedir());
   showStatus(report,say,{label:agent.label,plist:report.access===undefined?undefined:await readFile(agent.plist,"utf8").catch(()=>undefined)},finding=>{for(const language of replicaLanguagesV1(parsed.values["--language"],context.environment)){const notice=replicaFindingNoticeV1(finding,language);context.notice(replicaNoticeV1(language,notice.key,notice.variables));}});
   await noticeConflicts(conflictHomeOf(options.worktree,options.storeRoot,options.originId),say);
   if(report.reachable){const fleet=await fleetReportV1(storeRoot,Date.now(),signal).catch(()=>undefined);if(fleet!==undefined&&(fleet.rows.length>0||fleet.warnings.length>0))await showFleet(fleet,say,"status.fleet.header",storeRoot);}
   await showPeerStores(options.groupId,options.originId,say);
  }
  return {exitCode:0};
 }
 if(parsed.operation==="conflicts")return conflicts(parsed,options,context,say);
 if(parsed.operation==="snapshot"){
  const result=await snapshotV1(storeRoot,options.originId,signal,sink);
  if(result===undefined)say("snapshot.empty");else say("snapshot.done",{entries:result.entries,file:result.file,state:result.created?"@snapshot.created":"@snapshot.existing"});
  return {exitCode:0};
 }

 if(parsed.operation==="consolidate"){
  const result=await consolidateGitV1({worktree:options.worktree,apply:parsed.flags.has("--apply"),storeRoot,signal,sink:event=>sink(event)});
  say(`consolidate.${result.outcome}`,{packs:result.packsBefore,bytes:formatReplicaBytesV1(result.bytesBefore),retired:result.retired,freed:formatReplicaBytesV1(result.bytesFreed),objects:result.objects??0});
  return {exitCode:["failed","unpublished","space","locked"].includes(result.outcome)?1:0};
 }
 const hold=parsed.operation==="compact"||parsed.operation==="compaction"&&parsed.flags.has("--apply")&&!parsed.flags.has("--plan")?compactionHoldV1(options.worktree):undefined;
 if(hold!==undefined){context.notice(hold.line);return {exitCode:COMPACTION_HELD_EXIT_V1};}
 if(parsed.operation==="compaction"){
  const plan=parsed.flags.has("--plan"),apply=parsed.flags.has("--apply");
  if(plan===apply)throw Error(both("error.compaction"));
  const result=await fleetCompactV1(storeRoot,options.originId,options.compaction!,apply?"apply":"plan",signal,sink,Date.now,{blobs:!parsed.flags.has("--no-blobs"),worktree:options.worktree});
  if(result.skipped==="locked"||result.skipped==="refused"||result.skipped==="empty"||result.skipped==="nosnapshot"){say(`compaction.${result.skipped}`);return {exitCode:result.skipped==="locked"||result.skipped==="refused"?1:0};}
  for(const [origin,why] of Object.entries(result.ignored))say("compaction.ignored",{origin,why:`@compaction.why.${why}`});
  say(apply?"compaction.done":"compaction.plan",{entries:result.entries,segments:result.segments,segmentbytes:formatReplicaBytesV1(result.segmentBytes),blobs:result.blobs,blobbytes:formatReplicaBytesV1(result.blobBytes),pending:result.pending,pendingbytes:formatReplicaBytesV1(result.pendingBytes),snapshots:result.snapshots});
  if(result.skipped==="aborted")say("compaction.aborted");
  return {exitCode:result.skipped==="aborted"?1:0};
 }
 if(parsed.operation==="compact"){
  await rotateServiceLogsV1();
  const result=await compactV1(storeRoot,options.originId,options.retentionDays!,signal,sink,Date.now,{collectBlobs:parsed.flags.has("--collect-blobs"),worktree:options.worktree});
  say("compact.done",{segments:result.segments,blobs:result.blobs,snapshots:result.snapshots,staging:result.staging,bytes:formatReplicaBytesV1(result.bytes)});
  return {exitCode:0};
 }
 const report=await verifyV1(options,signal,sink);
 if(parsed.flags.has("--json")){requireReplicaShapeV1("VerifyReport",report,"Closed replica verify report required");context.write(JSON.stringify(report));return {exitCode:report.ok?0:1};}
 if(report.ok)say("verify.ok",{checked:report.checked});
 else{
  say("verify.drift",{count:report.total,checked:report.checked});
  for(const item of report.drift.slice(0,50))say("verify.item",{kind:`@verify.kind.${item.kind}`,path:item.path});
  if(report.total>50)say("verify.more",{count:report.total-50});
 }
 if(report.refusedTotal>0){
  say("verify.refused",{count:report.refusedTotal});
  for(const item of report.refused.slice(0,50))say("verify.refused.item",{reason:item.reason,path:item.path});
  if(report.refusedTotal>50)say("verify.more",{count:report.refusedTotal-50});
 }
 return {exitCode:report.ok?0:1};
}

/** 🔒️ The exit code of `run` when a live daemon already holds the worktree lock or the origin: the daemon does not start and the service shim waits for the holder to end instead of restarting (75 asks for an immediate restart, 0 and every other code are ordinary ends); the boot stage and the shims end with it unchanged. */
export const replicaHeldExitV1=74;

/** 🎬️ Routes `seed|join|run|status|snapshot|relay|compact|verify|bootstrap-archive|bootstrap-settle|sync|fleet|rebase|repair|retire|touch|self-check`; `self-check` loads every module of the replica, compiles every embedded schema, validates every text catalogue, opens the local state on a private mirror with the checked code and boots the checked daemon once in a scratch worktree and store (it never writes the real state or the real store), prints one report line and exits 0 only when all is well (the daemon runs it in a fresh process on new code before it restarts); `args` are the words after the script name. Streaming operations write NDJSON events to stdout and human messages to stderr; `status --json` and `verify --json` write one document; `verify` exits non-zero on drift. `sync --off` stops publish and apply on this machine until `sync --on`. `retire <origin> [--reason text] [--force]` writes the retirement record of a silent origin into its store directory (refused for the own origin, an unknown origin, or one that attested within 60 s unless `--force`); `retire <origin> --undo` re-admits it. `fleet --diff` compares the working-tree view (`git status`, `origins/<origin>/view.txt`) of this machine with every other origin that attests one and prints, per differing origin, the lines only there and only here (40 per side, then `+N more`); exit 1 when any differs or a view is unavailable. `touch <path>…`, `touch --stdin` (paths separated by newlines or NUL) and `touch --hook` (a Claude Code `PostToolUse` payload on stdin: `tool_input.file_path` and `tool_input.notebook_path`) drop a hint file into `.cache/f/hints/` of the worktree, which the running replica consumes within about 50 ms and publishes at once; relative paths are relative to the worktree, paths outside it are ignored, `touch` exits 1 when nothing is left to hand over, and `touch --hook` exits 0 whatever it reads or finds. */
export async function runReplicaCommandV1(args:readonly string[],context:ReplicaCommandContextV1):Promise<ReplicaCommandResultV1>{
 const parsed=parseReplicaArgumentsV1(args),say=reporter(context,replicaLanguagesV1(parsed.values["--language"],context.environment));
 try{return await execute(parsed,context,say);}
 catch(error){
  if(error instanceof ReplicaBusyV1){say("error.busy",{pid:error.pid});return {exitCode:parsed.operation==="run"?replicaHeldExitV1:1};}
  if(error instanceof StateKeptV1){say("error.state.kept",{reason:error.reason});return {exitCode:1};}
  if(error instanceof OriginTakenV1){say("error.origin.taken",{origin:error.originId});return {exitCode:parsed.operation==="run"?replicaHeldExitV1:1};}
  if(context.signal.aborted)return {exitCode:130};
  throw error;
 }
}
