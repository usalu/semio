import {createHash,randomBytes,randomUUID} from "node:crypto";
import {inflateSync} from "node:zlib";
import {createReplicaProgressWatchV1,replicaProgressRestartDueV1,type ReplicaProgressScopeV1} from "./💓️progress/🟦️.ts";
import {createStorageKitWatchV1,probeStorageKitV1,storageKitRunnerV1,STORAGEKIT_FAILURE_V1,type StorageKitVerdictV1} from "../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🩺️storagekit/🟦️.ts";
import {type StepSchedulerV1,APPLY_STALL_POLICY_V1,ApplyStepTimeoutV1,applyStallReportableV1,applyStallTokenV1,boundApplyStepV1,createApplyPhaseV1,createApplyStallWatchV1,readApplyStallV1,withinApplyStallProbeV1,writeApplyStallV1,type ApplyPhaseV1,type ApplyStallPolicyV1} from "./🐕️apply-stall/🟦️.ts";

import {createApplyGuardV1,type ApplySpaceV1} from "./🛑️apply-guard/🟦️.ts";
import {bootModuleRelativeV1} from "./🧭️boot-path/🟦️.ts";
import {ignoreWatchEventV1} from "./👁️watch-ignore/🟦️.ts";
import {StatBudgetV1,isStatsV1,type StatResultV1} from "./🐌️slow-fs/🟦️.ts";
import {appendFileSync,closeSync,existsSync,mkdirSync,openSync,readFileSync,readSync,readlinkSync,renameSync,rmSync,statSync,watch,writeFileSync,type BigIntStats,type Stats} from "node:fs";
import {appendFile,chmod,copyFile,link,lstat,mkdir,open,readdir,readFile,readlink,rename,rm,stat,symlink,truncate,unlink,utimes,writeFile} from "node:fs/promises";
import {homedir,uptime,userInfo} from "node:os";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {basename,dirname,join,relative,sep} from "node:path";

import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {isEventV1,lineStartV1,loadKeptCorruptLinesV1,quarantineCorruptLineV1,replaceOriginFileV1,appendEventsV1,expiredHorizonV1,blobPathV1,largeBlobBytesV1,readFlatHeadsV1,storeBlobV1,ensureStoreDirectoryV1,foldEventsV1,markStoreSeenV1,formatHlcV1,listOriginsV1,mergeClockV1,parseHlcV1,readEventSpansV1,reclaimStagingV1,readHeadV1,readNewestSnapshotV1,requireOriginIdV1,streamMembersV1,storePathsV1,tickClockV1,winsV1,writeBlobV1,type FleetClockV1,type FleetCursorV1,type FleetEventV1,type FleetHeadV1,type FleetManifestEntryV1} from "../📒️journal/🟦️.ts";
import {compileIgnoreV1,foldNameV1,gitPrivateV1,hashFileV1,linkRefusalV1,litterPathV1,localOnlyPathV1,refusePathV1,scanSharedV1,sharedV1,sweepLitterV1,type FleetIgnoreV1,type FleetScanEntryV1} from "../🚧️boundary/🟦️.ts";
import {compactionDefaultsV1,cursorAheadV1,estimateEventsBehindV1,listSnapshotsV1,snapshotSavesV1,type CompactionSettingsV1,type StoreReportV1} from "../🗜️compaction/🟦️.ts";
import {createAttesterV1,reflogEntriesV1,readRestartV1,restartDueV1,fleetReportV1,readAttestationsV1,readRetirementV1,retireAfterProbationBreachV1,liftDrainedRetirementsV1,repairableDriftV1,type AttesterGitV1,type AttesterViewV1,type FleetFallbackV1,type FleetGuardsV1} from "../🩺️attest/🟦️.ts";
import {gitPathAncestryV1,boundFsmonitorV1,fsmonitorPidsV1,fsmonitorRunsV1,fsmonitorWorktreeV1,stopFsmonitorV1,type FsmonitorPortsV1,observeTreeV1,sweepGitGarbageV1,repairGitConfigV1,repairGitShallowV1,applyIndexV1,gitBrokenV1,gitGuardsV1,gitStageRetryDelayV1,gitStateV1,gitViewDeltaV1,gitViewV1,INDEX_BASE_V1,INDEX_PREFIX_V1,indexCertifiedV1,indexRealmV1,checkoutPathV1,indexSignatureV1,normaliseGitConfigV1,publishIndexV1,stageHealthV1,stageObjectsForApplyV1,stageRecordedV1,type GitBrokenV1,type GitViewV1,type IndexHostV1,type StageReasonV1,clearInfoExcludeV1} from "../🌿️git/🟦️.ts";
import {HELPER_REAPING_V1,reapHelperDaemonsV1,systemHelperReapPortsV1} from "../🌿️git/🧯️daemons/🟦️.ts";
import {convergeJudgementOfV1,createConvergeV1,writeConvergeV1} from "./🧩️converge/🟦️.ts";
import {createReplicaStatusPublisherV1} from "./🏮️status/🟦️.ts";
import {createReplicaCutPublisherV1} from "./✂️live-cut/🟦️.ts";
import {dryImportRefusalV1,supervisorEntryOfV1,swapRefusedMessageV1} from "./🧯️dry-import/🟦️.ts";
import {lostCopyV1,lostEventPathV1} from "./🗃️lost-layout/🟦️.ts";
import {blindOutcomesV1,contentFirstSeenAtV1,pathJournalsV1,type BlindOutcomeV1} from "./🕳️blind-journal/🟦️.ts";
import {recordConflictStoredV1} from "./📣️conflicts/🟦️.ts";
import {historyDueV1,historyFailedV1,historyReportedV1,type HistoryRetryV1} from "../🎣️tiers/⏳️history-retry/🟦️.ts";
import {BLIND_PUT_POLICY_V1,fileBeforeApplyV1,gitBlobIdOfFileV1,KEPT_CLASH_POLICY_V1,keptBurstV1,keptReapplyV1,appliedRunContinuousV1,putBaseVerdictV1,keptClashVerdictV1,keptEditVerdictV1,publishBaseVerdictV1,replayVerdictV1} from "../🎣️tiers/🟦️.ts";
import {committedBlobsV1,committedPathsV1} from "../🌿️git/🟦️.ts";
import {mergeBytesLimitV1,mergeTextV1} from "./🔀️merge/🟦️.ts";
import {unprovenRevertIsStaleV1,unpublishedEditVerdictV1,UNPUBLISHED_EDIT_POLICY_V1,breachAuthorityVerdictV1,REBASELINE_POLICY_V1,REGISTER_LAG_POLICY_V1,registerLagVerdictV1,publishGroundVerdictV1,PUBLISH_GROUND_POLICY_V1,type PublishGroundReasonV1,rebaselineVerdictV1,liftResyncVerdictV1,type PathAncestryV1,heldFastForwardV1,retiredPutVerdictV1,newPathPutVerdictV1,probationPutVerdictV1,type ProbationObservationV1,fallbackCodeV1,ECHO_REVERT_POLICY_V1,echoRevertVerdictV1,STALE_BASE_POLICY_V1,staleBaseVerdictV1,RECENT_HASH_RING_POLICY_V1,JUMP_POLICY_V1,ringPushV1,ringVerdictV1,staleWriterVerdictV1,STALE_WRITER_POLICY_V1,deletedPutVerdictV1,heldReleaseVerdictV1,absentHeadVerdictV1,REJUDGE_POLICY_V1,rejudgeVerdictV1,jumpPublishVerdictV1,PUBLISH_FLOOR_POLICY_V1,RETIREMENT_POLICY_V1,publishGateVerdictV1,type PublishGateVerdictV1,type PublishObservationV1,type EchoRecordV1,type EventDaemonGenerationV1,type EventSourcePolicyV1,decodeScanCursorV1,EVENT_DAEMON_POLICY_V1,eventDaemonGenerationV1,eventDaemonStepV1,DirectoryTableV1,encodeScanCursorV1,EVENT_SOURCE_POLICY_V1,eventSourceStartV1,eventSourceStepV1,HotSetV1,LatencyV1,nextDelayV1,readHintsV1,recencyOrderV1,recentDirectoriesV1,scanResumeV1,ensureHintsV1,type EventSourceV1,type HintReadCursorV1,type HintReceiptV1,type LatencyReportV1} from "../🎣️tiers/🟦️.ts";
import {StateCorruptV1,appendWalV1,bytesOfV1,checkpointPartsV1,decodeRecordsV1,partWidthV1,payloadsV1,readCheckpointV1,readWalV1,syncDirectoryV1,writeCheckpointV1,type CheckpointV1,type WalRecordV1} from "./💾️state/🟦️.ts";
import {clashKeyV1,clashV1,outranksV1,staleRepublishV1,type ContentEventV1} from "./⚖️clash/🟦️.ts";

import {createChurnGateV1,type ChurnGateV1} from "../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🟦️.ts";
import {awaitWorktreeAccessV1,type AccessRecordV1} from "../🔐️access/🟦️.ts";
import {openWatchSetV1,watchLayoutV1,type WatchSetV1} from "../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🌳️roots/🟦️.ts";
import {codeDigestV1,codeRootV1,readPublishObservationV1,type RestartCheckV1} from "../🩺️attest/🟦️.ts";
import {entryDirectoryV1,maintainEntryV1,migrateAgentV1} from "./🥾️entry/🟦️.ts";
import {ensureLauncherConsentV1} from "../../📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/🍎️launchd/🟨️.mjs";
import {packLocalV1,packPartsV1,prepareStagePackedObjectsV1,readPackAuthorisationV1,rescueLocalPacksV1} from "./🧷️packgate/🟦️.ts";
import {looseObjectIdV1} from "./🧷️packgate/🪨️loose/🟦️.ts";
import {caseCollisionFindingV1,caseTwinV1,foldedIndexV1,foldPathV1,renameCaseV1} from "./🔠️case-guard/🟦️.ts";
import {coverRevertsV1} from "./🧯️delete-breaker/🟦️.ts";
import {readDeleteIntentsV1} from "./🧯️delete-breaker/🗑️ledger/🟦️.ts";
import {absorbLooseV1,absorbQueuedLooseV1,drainLooseStepV1,looseHeldV1} from "./🪨️loose-drain/🟦️.ts";
import {createSidecarsV1,sidecarGateOpenV1,sidecarProtocolV1,type SidecarSettingsV1} from "./🧷️sidecars/🟦️.ts";
import {probeStoreAccessV1,type StoreAccessV1} from "../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🔌️probe/🟦️.ts";
import {observeTreeMegabytesV1,runHostCommandV1,type HostCommandRunnerV1} from "../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {WINDOWS_PROCESS_LISTING_V1} from "../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts";
import {type HealthFindingV1,type StoreTurnV1,CODE_SNAPSHOT_PUBLICATION_RETRY_MAXIMUM_V1,yieldingV1,activityV1,memoryV1,createFailuresV1,progressV1,createStoreGuardV1,createBoundedReadV1,installBootStageV1,pruneLostV1,pruneStoreCodeV1,publishCodeSnapshotV1,codeSharingQuietV1,codeSnapshotStaleV1,codeSharingFirstAtV1,CODE_RESTART_POLICY_V1,readBeatV1,readBlockedRestartV1,StoreStalledV1,withinDeadlineV1,readRefusedPathsV1,readRunHistoryV1,recordRefusedV1,withdrawRefusedV1,recordRunV1,rotateLogV1,runSelfCheckV1,sealCodeV1,suspectCodeV1,writeHealthV1,healthPulseV1,writeRefusedPathsV1,noteRefusedPathV1,NO_REFUSED_PATHS_V1,type MemorySampleV1,type FailuresV1,type HealthV1,type RefusedPathsV1,type RenameEpermTargetV1,type TargetSharingCodeV1,type TargetSharingOperationV1} from "../🛡️resilience/🟦️.ts";
import {maintainKitV1} from "../🗺️topology/🥾️provision/🟦️.ts";
import {readTopologyV1} from "../🗺️topology/🟦️.ts";
import {maintainServiceDefinitionV1,realServiceDefinitionPortsV1,serviceDefinitionTextV1,takeReloadOutcomeV1} from "../🗺️topology/🛠️service/🟦️.ts";
import {classifyFailureV1,createTrustTrackerV1,driftVerdictV1,sourcePathV1,trustPolicyV1,type TrustTrackerV1} from "../🔏️trust/🟦️.ts";
import {blamesCheckV1,blamesStartV1,blamesWatchdogV1,judgedByV1,transientStartV1,publishRefusalV1,refusalProofMsV1,watchdogWindowMsV1,withdrawRefusalV1} from "../🚦️canary/🟦️.ts";

import {sampleMemoryV1,type MemoryVerdictV1} from "./🧠️memory/🟦️.ts";
import {createReplicaClaimNotifierV1,type ReplicaClaimNotifierV1} from "./🏷️claims/🟦️.ts";
import {type HeldFoldV1,storeHeldFoldV1,foldInto,foldStoreV1,autoCompactV1,autoLagSnapshotV1,verifyV1,statusV1,createAdmissionStateV1,admitCodeV1} from "./🧮️operations/🟦️.ts";
export {seedV1,foldInto,foldStoreV1,storeHeldFoldV1,type HeldFoldV1,joinV1,snapshotV1,compactV1,type FleetCompactResultV1,fleetCompactV1,autoCompactV1,autoLagSnapshotV1,verifyV1,statusV1,dryOpenStateV1,authoredCodeV1,type AdmissionStateV1,createAdmissionStateV1,admitCodeV1,dryOpenReplicaV1,smokeBootV1} from "./🧮️operations/🟦️.ts";
import {contentStandingV1,retrying,differs,keepLost,tendConflictsV1,structural,prune,stagedPuts,stagedPutCurrent,materialise,editedAfterRebaselineV1,keptEditV1,keptBaseV1,wanted,tendBlobsV1,stranded,abandonBlob,durabilityOf,restoreTornV1,tornFindingsV1,type Outcome} from "./🛬️materialise/🟦️.ts";
import {tornVerdictV1,zeroFileV1} from "./⚓️durable/🟦️.ts";
export {tendConflictsV1,tendBlobsV1} from "./🛬️materialise/🟦️.ts";
import {attachEditHealthV1,detachEditHealthV1,noteEditHealthV1,type EditHealthOptionsV1} from "./🚒️edit-health/🔗️replica/🟦️.ts";
import {attachModuleHoldV1,moduleDeleteHeldV1,moduleFindingsV1,moduleHeldV1,moduleWarmV1,type ModuleHoldOptionsV1} from "./🧵️module-hold/🔗️replica/🟦️.ts";
import {CompactTableV1,ReplicaBookV1,encoder,hashText,localPathsV1,pageBytes,racyMilliseconds,settleHeap,widen,type LocalPathsV1,type ReplicaStateEntryV1} from "./📇️book/🟦️.ts";
export {CompactTableV1,ReplicaBookV1,localPathsV1,type LocalPathsV1} from "./📇️book/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {parseProcessIdentityV1,processHolderAliveV1,ownProcessIdentityV1} from "../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {fleetReadsKindV1,fleetReadsSetsV1} from "./📶️protocol/🟦️.ts";
import {markSetsV1} from "./🧳️change-sets/🟦️.ts";
import {conflictedV1} from "./📣️conflicts/🔒️holds/🟦️.ts";
import {tendResolutionsV1} from "./📣️conflicts/🔒️holds/🛠️resolve/🟦️.ts";
import {readParkV1} from "./🅿️park/🟦️.ts";
import {gateSetsV1,takeSetsAppliedV1,noteReadV1,settleReadV1,setCountsV1} from "./🧳️change-sets/🚦️gate/🟦️.ts";
import {watchProfileRequestV1} from "./🔬️profile/🟦️.ts";
import {authorityExcludedV1,authorityVerdictV1,pendingAuthorityRequestsV1,takeAuthorityRequestsV1,writeAuthorityBatchV1,type AuthorityRequestV1} from "./🏛️authority/🟨️.mjs";
import {admitOwnDeletesV1,deleteFindingsV1,deleteKindV1,liftPublishPauseV1,quarantineFullV1,quarantineIncomingV1,recordDeleteBatchV1,settleQuarantineV1} from "./🧯️delete-breaker/🔗️replica/🟦️.ts";
import {followAbort,openDeadline,sleepUnlessAborted} from "../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 🎚️ The explicit inputs of every replica operation: both directories, the identity of this machine and the tunables that default to the topology's `replica` block. `modeless` (default: Windows) says that the volume cannot represent the executable bit: such a replica never reads the bit from disk, keeps the bit of the manifest entry when a file changes, takes it from the staged index entry for a new file and never writes it. */
export type ReplicaOptionsV1=Readonly<{echoRevertSeconds?:number;stepScheduler?:StepSchedulerV1;applyMilliseconds?:number;roundMilliseconds?:number;resubscribeMilliseconds?:number;eventDaemon?:(signal:AbortSignal)=>Promise<string>;observeMilliseconds?:number;eventSource?:EventSourcePolicyV1;recentMilliseconds?:number;storageKit?:()=>Promise<StorageKitVerdictV1>;applyStall?:ApplyStallPolicyV1;newerCode?:boolean;editHealth?:EditHealthOptionsV1;moduleHold?:ModuleHoldOptionsV1;openStoreMilliseconds?:number;openNoticeMilliseconds?:number;concurrentEditMilliseconds?:number;catchUpProbeEvents?:number;catchUpMilliseconds?:number;storeStuckRestartMilliseconds?:number;rescueMilliseconds?:number;rescueAgeMilliseconds?:number;gitCheckMilliseconds?:number;gitHealMilliseconds?:number;worktree:string;storeRoot:string;originId:string;groupId:string;pollMilliseconds?:number;scanSeconds?:number;debounceMilliseconds?:number;retentionDays?:number;concurrency?:number;persistMilliseconds?:number;modeless?:boolean;symlinks?:boolean;caseInsensitive?:boolean;lock?:boolean;now?:()=>number;space?:(directory:string)=>Promise<ApplySpaceV1|undefined>;attestMilliseconds?:number;restartStableMilliseconds?:number;restartDeferLimitMilliseconds?:number;fullWalkAfterGapMilliseconds?:number;codeRoot?:string;gitState?:(worktree:string,signal?:AbortSignal)=>Promise<AttesterGitV1>;gitGuards?:(worktree:string,signal?:AbortSignal)=>Promise<FleetGuardsV1|null>;guardsMilliseconds?:number;guardsMinimumMilliseconds?:number;gitView?:(worktree:string,signal?:AbortSignal)=>Promise<AttesterViewV1|null>;viewMilliseconds?:number;viewDebounceMilliseconds?:number;deltaDebounceMilliseconds?:number;deltaLimit?:number;watch?:boolean;watchImpl?:typeof watch;bookCompaction?:BookCompactionRuleV1&Readonly<{checkMilliseconds:number}>;hintMilliseconds?:number;hotMilliseconds?:number;sweepMilliseconds?:number;walkSeconds?:number;watchRoot?:string;selfCheck?:(digest:string,signal?:AbortSignal)=>Promise<RestartCheckV1>;selfCheckMilliseconds?:number;restartJitterMilliseconds?:number;minimumUptimeMilliseconds?:number;storeDeadlineMilliseconds?:number;storeProbe?:(storeRoot:string)=>Promise<boolean>;storeGate?:()=>Promise<void>;logFiles?:readonly string[];compaction?:CompactionSettingsV1;fallback?:FleetFallbackV1;admit?:(digest:string,signal?:AbortSignal)=>Promise<Readonly<{ok:true}>|Readonly<{ok:false;reason:string}>>;publishCodeMilliseconds?:number;entryDirectory?:string;entryMilliseconds?:number;codeKeep?:number;returnMilliseconds?:number;driftMilliseconds?:number;opened?:(replica:ReplicaV1)=>void;sidecars?:SidecarSettingsV1;ancestry?:PathAncestryV1}>;

/** 📡️ One NDJSON progress line, shaped by `ProgressEvent` of the schema. */
export type ReplicaEventV1=Readonly<{version:1;event:"started"|"stopped"|"scan"|"progress"|"published"|"applied"|"overwritten"|"merged"|"held-back"|"fence-open"|"kept"|"linearised"|"repaired"|"state-rebuilt"|"state-missing"|"refused"|"skipped"|"blocked"|"unstable"|"store-unreachable"|"store-reachable"|"ignore-reloaded"|"clock-refused"|"clock-skew"|"blob-missing"|"rejoin-required"|"relayed"|"snapshot"|"compacted"|"sync"|"restarting"|"store-stuck"|"restart-refused"|"code-reverted"|"journal-repaired"|"retired"|"superseded"|"stale-republish"|"drift"|"blob-repaired"|"torn-restored"|"error"|"claimed"|"edit-health"|"memory"|"conflict"|"resubscribed"|"echo-revert"|"echo-restored"|"echo-refused"|"stale-base-write"|"stale-put-held"|"held-ancestor"|"publish-held"|"module-held"|"module-forced"|"set-abandoned"|"set-deferred"|"set-conflict"|"set-wait"|"set-escalate"|"set-veto"|"set-applied";stage?:string;path?:string;origin?:string;originId?:string;groupId?:string;hlc?:string;reason?:string;message?:string;lost?:string;winner?:string;loser?:string;result?:string;count?:number;done?:number;total?:number;bytes?:number;seconds?:number}>;

/** 🚰️ Receives progress events; it must not throw. */
export type ReplicaSinkV1=(event:ReplicaEventV1)=>void;

type Say=(event:Omit<ReplicaEventV1,"version">)=>void;
type Settings=Readonly<{stepScheduler?:StepSchedulerV1;echoRevertSeconds:number;applyMilliseconds:number;roundMilliseconds:number;observeMilliseconds:number;newerCode:boolean;worktree:string;storeRoot:string;originId:string;groupId:string;pollMilliseconds:number;scanSeconds:number;debounceMilliseconds:number;retentionDays:number;concurrency:number;persistMilliseconds:number;modeless:boolean;symlinks:boolean|undefined;caseInsensitive:boolean|undefined;now:()=>number;space?:(directory:string)=>Promise<ApplySpaceV1|undefined>;concurrentEditMilliseconds:number;catchUpProbeEvents:number;catchUpMilliseconds:number;compaction:CompactionSettingsV1;ancestry:PathAncestryV1}>;
export type StateEntry=ReplicaStateEntryV1;
export type Machine=Readonly<{version:1;originId:string;groupId:string;storeRoot:string;key?:string}>;
export type Drift=Readonly<{path:string;kind:"missing-local"|"extra-local"|"content"|"torn"|"target"|"state";expected?:string;actual?:string}>;

/** 🔁️ An opened replica: the loaded local state, the folded store view and the single-daemon lock; the loops mutate it in place and `closeReplicaV1` persists and unlocks. */
export type ReplicaV1={
 readonly settings:Settings;
 readonly paths:LocalPathsV1;
 readonly book:ReplicaBookV1;
 readonly files:CompactTableV1;
 readonly queue:ReplicaQueueV1;
 readonly manifest:CompactTableV1;
 readonly cursors:Record<string,FleetCursorV1>;
 readonly folds:ReplicaFoldsV1;
 readonly noted:Set<string>;
 readonly refusedPaths:{record:RefusedPathsV1;dirty:boolean};
 readonly failures:FailuresV1;
 readonly trust:TrustTrackerV1;
 beat:()=>void;
 readonly key:string;
 applying:number;
 readonly changed:Set<number>;
 readonly held:Map<string,number>;
 readonly hot:HotSetV1;
 readonly warm:HotSetV1;
 readonly dirs:DirectoryTableV1;
 readonly latency:LatencyV1;
 readonly startedMs:number;
 readonly say:Say;
 readonly release:()=>Promise<void>;
 clock:FleetClockV1;
 ignore:FleetIgnoreV1;
 ignoreHash:string;
 dirty:boolean;
 persistedAt:number;
 homeWritten:boolean;
 readonly memo:Map<string,Uint8Array>;
 readonly memoDirty:Set<string>;
 generation:number;
 logBytes:number;
 checkpointBytes:number;
 joined:boolean;
 activity:number;
 readonly viewDirt:{paths:Set<string>;overflow:boolean};
};

/** 🚶️ What one walk of the tree saw: the entries that differ from the recorded state (the only ones a publish needs), a bit per known path that was seen, the number of shared entries and the refused paths. */
export type WalkV1=Readonly<{changed:ReplicaFoundV1;seen:Readonly<{has(id:number):boolean}>;universe:number;scanned:number;startedMs:number;refused:readonly Readonly<{path:string;reason:string}>[]}>;

/** 🧾️ What one publish round did: events written, files whose observation was refreshed without an event, paths that were unstable and should be retried. */
export type PublishResultV1=Readonly<{scanned:number;published:number;deleted:number;touched:number;bytes:number;retry:readonly string[]}>;

/** 📬️ What one follow round did: events read, paths materialised, local edits that were newer than the remote event and were published instead, paths still waiting. */
export type FollowResultV1=Readonly<{events:number;applied:number;dropped:number;kept:number;queued:number}>;

/** 🧳️ What a join materialised and what is still queued. */
export type JoinResultV1=Readonly<{files:number;adopted:number;queued:number;differing:number}>;

/** 🗃️ The store folded to one manifest: the newest snapshot plus every journal event after it. */
export type StoreFoldV1=Readonly<{manifest:CompactTableV1;cursors:Record<string,FleetCursorV1>;hlc:string}>;

/** 🧭️ One disagreement between the local tree, the local state and the folded store. */
export type DriftV1=Drift;

/** 📋️ The report of `verifyV1`, shaped by `VerifyReport` of the schema. */
export type VerifyReportV1=Readonly<{version:1;ok:boolean;checked:number;total:number;truncated:boolean;drift:readonly Drift[];summary:readonly Readonly<{kind:string;prefix:string;count:number}>[];refusedTotal:number;refused:readonly Readonly<{path:string;reason:string}>[]}>;

/** 📊️ The report of `statusV1`, shaped by `Status` of the schema. */
export type StatusReportV1=Readonly<{access?:AccessRecordV1;version:1;originId:string;groupId:string;storeRoot:string;reachable:boolean;daemon:Readonly<{running:boolean;pid:number|null;busySeconds?:number;memory?:MemorySampleV1}>;code?:Readonly<{source:"worktree"|"snapshot"|"store";phase:"boot"|"open"|"run"}>;sync:boolean;files:number;queue:Readonly<{incoming:number;outgoing:number|null}>;disk?:Readonly<{freeBytes:number;reserveBytes:number;short:boolean}>|null;lost:number;refused:number|null;refusedPaths:RefusedPathsV1;git:Readonly<{shared:boolean;reason:"shared"|"no-git"|"no-repository"|StageReasonV1;indexTree:string|null;waitingFor?:readonly string[]}>;origins:readonly Readonly<{origin:string;behindEvents:number;behindBytes:number;lastHlc:string|null;ageSeconds:number|null;rejoinRequired:boolean;retired:boolean}>[];latency:LatencyReportV1|null;retired:Readonly<{by:string;reason:string;wallMs:number}>|null;health:Omit<HealthV1,"version"|"pid">|null;store:StoreReportV1|null;bootstrap?:Readonly<{wallMs:number;archive:string|null;bytes:number;held:Readonly<{files:number;bytes:number}>;retiredBytes:number;refusal:Readonly<{need:string;free:string;reserve:string;wallMs:number}>|null}>}>;

/** 🎞️ A written snapshot. */
export type SnapshotResultV1=Readonly<{file:string;hlc:string;entries:number;created:boolean}>;

/** 🧹️ What a compaction removed. */
export type CompactResultV1=Readonly<{snapshot:SnapshotResultV1|undefined;segments:number;blobs:number;snapshots:number;staging:number;bytes:number}>;

/** 🪨️ The largest loose object that is inflated to prove its name (twin of `LOOSE_LIMIT` of the Rust object check). */
const LOOSE_INFLATE_LIMIT_V1=4*1024*1024;

/** 🪨️ Whether the loose object file at `path` inflates to an object of the id its path names (system zlib): another zlib framing of an object that already has a head is the same object, so it is no edit (twin of the loose branch of `publish_paths` of the Rust engine). */
export async function looseSoundV1(worktree:string,path:string):Promise<boolean>{
 const id=looseObjectIdV1(path);
 if(id===undefined)return false;
 try{
  const raw=inflateSync(await readFile(join(worktree,...path.split("/")))),end=raw.indexOf(0);
  return end>0&&Number(raw.subarray(0,end).toString("latin1").split(" ").pop())===raw.length-end-1&&createHash("sha1").update(raw).digest("hex")===id;
 }catch{return false;}
}

const originPattern=/^[a-z0-9][a-z0-9-]{0,39}$/u,chunkSize=256,futureMilliseconds=60_000,walLimitBytes=8*1024*1024,compatWindowMilliseconds=7*86_400_000,checkpointChanges=50_000,heapRounds=20,stateBytesPerEntry=320,staleLockMilliseconds=60_000,noteCapacity=4096,healthMilliseconds=5000,tendMilliseconds=20_000,maintenanceMilliseconds=3_600_000,lostEntries=20_000,logLimitFileBytes=64*1024*1024,logKeepBytes=4*1024*1024;
export const paceEntries=2000;
export const code=(error:unknown):string|undefined=>(error as {code?:string}).code;
export const gone=(error:unknown):boolean=>code(error)==="ENOENT"||code(error)==="ENOTDIR";
export const sharingCode=(error:unknown):TargetSharingCodeV1|undefined=>{
 const nativeCode=code(error);
 return nativeCode==="EBUSY"||nativeCode==="EPERM"||nativeCode==="EACCES"?nativeCode:undefined;
};
const sharing=(error:unknown):boolean=>sharingCode(error)!==undefined;

/** 📇️ Classifies target metadata already held by a staged put without another filesystem read. */
export function renameEpermTarget(here:Stats|undefined):RenameEpermTargetV1{
 if(here===undefined)return "unseen";
 if(!here.isFile())return "other";
 return (here.mode&0o200)===0?"no-owner-write":"owner-write";
}
export const messageOf=(error:unknown):string=>error instanceof Error?error.message:String(error);
export const digest=(text:string):string=>createHash("sha256").update(text).digest("hex");
export const token=():string=>randomBytes(8).toString("hex");
export const capable=new WeakMap<object,boolean>(),caseless=new WeakMap<object,boolean>(),unicode=new WeakMap<object,boolean>(),churn=new WeakMap<ReplicaV1,ChurnGateV1>();

/** 🌀️ Tells whether the watch policy holds a changed path back because it is rewritten again and again (a growing log shipped 340 times as 11.6 MB blobs on 2026-11-28): the newest state ships once the path was quiet or its hold ran out, the retry brings it back. */
/** 🪞️ The echo-revert verdict on one local write: holds the path while the replaced content comes back inside the window, asks for a restore once the window expired with it still on disk, and forgets the hold for any other content.
 * @see ../🎣️tiers/🧬️schema/🔣️.json */
function echoVerdictOf(replica:ReplicaV1,path:string,sha256:string,writeMs:number,nowMs:number):"publish"|"hold"|"restore"{
 const record=echoRecords.get(replica)?.get(path)??null,held=echoHeld.get(replica)??new Map<string,string>();
 echoHeld.set(replica,held);
 const verdict=echoRevertVerdictV1(record,sha256,writeMs,nowMs,replica.settings.echoRevertSeconds,held.get(path)===sha256);
 if(verdict==="hold")held.set(path,sha256);
 else if(verdict==="publish")held.delete(path);
 return verdict;
}

/** 🧾️ The newest entries of the HEAD reflog of the local Git without identity (old and new commit, unix time, message), newest last: names the local writer when stale content is written back over an applied file.
 * @see ../🩺️attest/🧬️schema/🔣️.json */
export function reflogOf(worktree:string,limit:number=8):readonly string[]{
 try{return reflogEntriesV1(readFileSync(join(worktree,".git","logs","HEAD"),"utf8").split("\n").slice(-limit-1).join("\n"),limit);}
 catch{return [];}
}

/** 🪞️ The HEAD commit of the Git repository of the worktree (twelve characters, `unknown` when it cannot be read), named in the echo-revert finding. */
async function gitHeadOf(worktree:string):Promise<string>{
 try{
  const head=(await readFile(join(worktree,".git","HEAD"),"utf8")).trim();
  if(!head.startsWith("ref: "))return head.slice(0,12);
  return (await readFile(join(worktree,".git",head.slice(5)),"utf8")).trim().slice(0,12);
 }catch{return "unknown";}
}

/** 🧓️ Logs one held stale write as a line of `.cache/f/lost/stale-writes.jsonl` (path, loser digest with this origin, head digest with the origin of its hlc; the record the stale-write blocker reporter folds per path); a failing append never fails the publish.
 * @see ./📣️stale-report/🧬️schema/🔣️.json `StaleWrite` */
async function logStaleWriteV1(replica:ReplicaV1,path:string,loser:string,headHlc:string,headSha256:string):Promise<void>{
 try{
  const file=join(replica.settings.worktree,".cache","f","lost","stale-writes.jsonl");
  await mkdir(dirname(file),{recursive:true});
  await appendFile(file,`${JSON.stringify({version:1,path,loser:{sha256:loser,origin:replica.settings.originId},head:{sha256:headSha256,origin:parseHlcV1(headHlc).originId},atMs:replica.settings.now()})}\n`);
 }catch{}
}

/** 🧓️ Answers a local write that predates its base (`staleBaseVerdictV1`): keeps the stale bytes under `lost/`, raises the `stale-base-write` finding (path, hash of the stale content, hlc of the base) and applies the fleet content over the disk. */
async function staleBaseActOn(replica:ReplicaV1,path:string,sha256:string,base:string,headSha256:string):Promise<void>{
 const target=absolute(replica.settings.worktree,path);
 try{const here=await lstat(target);if(here.isFile())await keepLost(replica,path,target,here,base);}catch(error){if(!gone(error))throw error;}
 await logStaleWriteV1(replica,path,sha256,base,headSha256);
 noteOnce(replica,`stale-base-write:${path}:${sha256}`,{event:"stale-base-write",path,reason:"stale-base-write",hlc:base,loser:sha256,message:`stale=${shortSha(sha256)} base=${base}`});
 const id=replica.book.find(path);
 if(id===undefined)return;
 const restores=echoRestores.get(replica)??new Set<string>();
 echoRestores.set(replica,restores);
 restores.add(path);
 enqueueId(replica,id);
}

/** 🪞️ Raises the echo-revert finding of a held write (path, replaced and applied hash, the HEAD of the local Git) or queues the applied content to be written back over the disk once the window expired. */
async function echoActOn(replica:ReplicaV1,path:string,verdict:"hold"|"restore",sha256:string):Promise<void>{
 const record=echoRecords.get(replica)?.get(path);
 if(record===undefined)return;
 if(verdict==="hold"){
  const head=await gitHeadOf(replica.settings.worktree);
  noteOnce(replica,`echo-revert:${path}:${sha256}`,{event:"echo-revert",path,reason:"echo-revert",message:`replaced=${shortSha(record.replacedSha256)} applied=${shortSha(record.appliedSha256)} head=${head}`,lost:record.replacedSha256,winner:record.appliedSha256});
  return;
 }
 const id=replica.book.find(path);
 if(id===undefined)return;
 const restores=echoRestores.get(replica)??new Set<string>();
 echoRestores.set(replica,restores);
 restores.add(path);
 enqueueId(replica,id);
}

const heldBack=(replica:ReplicaV1,entry:FleetScanEntryV1):boolean=>{
 let gate=churn.get(replica);
 if(gate===undefined){gate=createChurnGateV1(replica.settings.now);churn.set(replica,gate);}
 return gate.admit(entry.path,`${entry.mtimeMs}:${entry.bytes}:${entry.target??""}`,entry.bytes)==="hold";
};

/** 🔡️ Tells whether the volume that holds `directory` ignores case: a probe file is looked up under another spelling. */
async function caseIgnored(directory:string):Promise<boolean>{
 const stem=token(),name=join(directory,`Case-${stem}`);
 try{await mkdir(directory,{recursive:true});await writeFile(name,"");return await lstat(join(directory,`case-${stem}`)).then(()=>true,()=>false);}
 catch{return false;}
 finally{await rm(name,{force:true}).catch(()=>{});}
}

/** 🔣️ Tells whether the volume that holds `directory` ignores Unicode normalisation (APFS, HFS+): a probe file with a composed name is looked up under its decomposed spelling. */
async function normalisationIgnored(directory:string):Promise<boolean>{
 const stem=token(),name=join(directory,`N-${stem}-\u00e9`);
 try{await mkdir(directory,{recursive:true});await writeFile(name,"");return await lstat(join(directory,`N-${stem}-e\u0301`)).then(()=>true,()=>false);}
 catch{return false;}
 finally{await rm(name,{force:true}).catch(()=>{});}
}

/** 🔤️ Tells whether the exact spelling of an absolute path is what its directory lists; `listings` remembers one listing per directory for the caller. */
async function spelledIn(listings:Map<string,Set<string>>,target:string):Promise<boolean>{
 const directory=dirname(target);
 let names=listings.get(directory);
 if(names===undefined){names=new Set((await readdir(directory).catch(()=>[] as string[])).map(name=>name.normalize("NFC")));listings.set(directory,names);}
 return names.has(basename(target));
}

/** 🔠️ On a volume that ignores case, gives the file at `path` the spelling of the manifest by renaming the entry that the directory lists under another case (a file written over an existing one keeps the old spelling); nothing happens when the spelling is right, when another live path of this machine owns the other spelling or when the rename fails. */
export async function respell(replica:ReplicaV1,path:string):Promise<void>{
 if(caseless.get(replica)!==true)return;
 const owner=replica.folds.find(path);
 if(owner!==undefined&&owner!==path)return;
 const target=absolute(replica.settings.worktree,path),directory=dirname(target),base=basename(path);
 const names=await readdir(directory).catch(()=>[] as string[]);
 if(names.some(name=>name.normalize("NFC")===base))return;
 const actual=names.find(name=>foldNameV1(name.normalize("NFC"))===foldNameV1(base));
 if(actual===undefined)return;
 try{await rename(join(directory,actual),target);}catch{return;}
 replica.say({event:"repaired",path,reason:"respelled",count:1});
}

/** 🔤️ The directory entry that stands for `path` when its volume ignores Unicode normalisation and the directory lists the name decomposed (NFD) next to the composed (NFC) spelling the fleet carries: such a name is refused by the path policy and so never carried, yet a lookup of the carried name finds it. `undefined` when the carried spelling is listed, or nothing is. */
export async function variantOf(replica:ReplicaV1,path:string):Promise<string|undefined>{
 const base=basename(path),names=await readdir(dirname(absolute(replica.settings.worktree,path))).catch(()=>[] as string[]);
 if(names.includes(base))return undefined;
 return names.find(name=>name.normalize("NFC")===base);
}

/** 🔗️ Tells whether the volume that holds `directory` can hold symbolic links (a Windows account without the privilege or the developer mode cannot): one link is created, read back and removed. */
export async function linksWork(directory:string):Promise<boolean>{
 const name=join(directory,`probe-${token()}`);
 try{await mkdir(directory,{recursive:true});await symlink("probe-target",name);return await readlink(name)==="probe-target";}
 catch{return false;}
 finally{await rm(name,{force:true}).catch(()=>{});}
}
const linkless=(replica:ReplicaV1,id:number):boolean=>capable.get(replica)===false&&replica.files.operationAt(id)==="link";
export const sleep=(milliseconds:number):Promise<void>=>new Promise(done=>{setTimeout(done,milliseconds);});
export const absolute=(root:string,path:string):string=>join(root,...path.split("/"));
/** 🔠️ Tells whether the directory of `path` lists a name that differs from its basename only by letter case: on a case-insensitive volume `lstat` then succeeds for a spelling that is not on the disk. */
const caseVariantListed=async(root:string,path:string):Promise<boolean>=>{
 const wanted=foldPathV1(basename(path)),own=basename(path);
 return (await readdir(dirname(absolute(root,path))).catch(()=>[] as string[])).some(name=>name.normalize("NFC")!==own&&foldPathV1(name)===wanted);
};
const listedExact=async(root:string,path:string):Promise<boolean>=>{
 let directory=root;
 for(const component of path.split("/")){
  if(!(await readdir(directory).catch(()=>[] as string[])).some(name=>name.normalize("NFC")===component))return false;
  directory=join(directory,component);
 }
 return true;
};
const listed=async(root:string,path:string):Promise<boolean>=>(await readdir(dirname(absolute(root,path))).catch(()=>[] as string[])).some(name=>name.normalize("NFC")===basename(path));
const asciiOnly=/^[\u0000-\u007f]*$/u;
export const segmentName=(segment:number):string=>`${String(segment).padStart(12,"0")}.jsonl`;
export const plain=(entry:FleetManifestEntryV1):FleetManifestEntryV1=>entry.operation==="put"?{hlc:entry.hlc,operation:"put",sha256:entry.sha256!,bytes:entry.bytes!,executable:entry.executable!}:entry.operation==="link"?{hlc:entry.hlc,operation:"link",target:entry.target!}:{hlc:entry.hlc,operation:"delete"};
const sealed=(path:string):boolean=>path===".cache/f"||path.startsWith(".cache/f/");
export const guarded=(ignore:FleetIgnoreV1,local?:(path:string)=>boolean):FleetIgnoreV1=>({digest:ignore.digest,ignores:(path,isDirectory)=>sealed(path)||localOnlyPathV1(path)||litterPathV1(path)||ignore.ignores(path,isDirectory),child:(path,isDirectory)=>sealed(path)||localOnlyPathV1(path)||litterPathV1(path)||(ignore.child??ignore.ignores)(path,isDirectory),...local===undefined?{}:{local}});

const fleetPackMemo=new WeakMap<ReplicaV1,Readonly<{at:number;has:boolean}>>();
/** 🧷️ Tells whether the fleet register holds a pack of `.git/objects/pack` at all (once true it stays true; a negative answer is kept for five seconds): until the first machine has seeded its packs every pack is shared. */
function fleetHasPacks(replica:ReplicaV1):boolean{
 const held=fleetPackMemo.get(replica),now=Date.now();
 if(held?.has===true)return true;
 if(held!==undefined&&now-held.at<5000)return false;
 let has=false;
 for(const id of replica.manifest.ids())if(replica.manifest.operationAt(id)==="put"){const name=replica.book.name(id);if(name.startsWith(".git/objects/pack/")&&name.endsWith(".pack")){has=true;break;}}
 fleetPackMemo.set(replica,{at:now,has});
 return has;
}

const fleetPack=(replica:ReplicaV1,pack:string):boolean=>{
 const id=replica.manifest.idOf(pack);
 return id!==undefined&&replica.manifest.operationAt(id)==="put";
};

/** 🧷️ The pack gate of a replica: a pack the fleet does not hold, that the consolidator did not authorise, stays on its machine (never scanned, never published, its deletion never published); see `🧷️packgate`. */
export const packLocalOf=(replica:ReplicaV1):((path:string)=>boolean)=>path=>packLocalV1(path,pack=>fleetPack(replica,pack),()=>fleetHasPacks(replica),replica.settings.worktree);
export const racy=(entry:StateEntry):boolean=>entry.seenMs===undefined||entry.seenMs-entry.mtimeMs<racyMilliseconds;
export const unsafePath=(path:string):boolean=>path===""||path.split("/").some(part=>part===""||part==="."||part==="..")||path.includes("\\")||path.startsWith("/");

/** 📥️ The store winners that the tree does not hold yet; the entry of a queued path is its row in the manifest table, so the queue itself costs one byte per path. A parked path (flag 2) is a manifest entry that lost the structural conflict rule: it is not pending and not counted, but its manifest row stays in the persisted queue so that it survives a restart and can come back when its winner goes away. */
export class ReplicaQueueV1{
 flags:Uint8Array=new Uint8Array(0);
 size=0;
 readonly book:ReplicaBookV1;
 readonly manifest:CompactTableV1;
 constructor(book:ReplicaBookV1,manifest:CompactTableV1){this.book=book;this.manifest=manifest;}
 reserve(count:number):void{if(count>this.flags.length)this.flags=widen(this.flags,count);}
 hasId(id:number):boolean{return id<this.flags.length&&this.flags[id]===1;}
 has(path:string):boolean{const id=this.book.find(path);return id!==undefined&&this.hasId(id);}
 get(path:string):StateEntry|undefined{return this.has(path)?this.manifest.get(path):undefined;}
 heldId(id:number):boolean{return id<this.flags.length&&this.flags[id]!==0;}
 parkId(id:number):void{
  if(id>=this.flags.length)this.flags=widen(this.flags,Math.max(id+1,Math.ceil(this.flags.length*1.5),1024));
  if(this.flags[id]===1)this.size--;
  this.flags[id]=2;
 }
 addId(id:number):boolean{
  if(id>=this.flags.length)this.flags=widen(this.flags,Math.max(id+1,Math.ceil(this.flags.length*1.5),1024));
  if(this.flags[id]===1)return false;
  this.flags[id]=1;this.size++;return true;
 }
 removeId(id:number):boolean{
  if(id>=this.flags.length||this.flags[id]===0)return false;
  const pending=this.flags[id]===1;
  this.flags[id]=0;if(pending)this.size--;return pending;
 }
 heldSnapshot():Int32Array{
  let count=0;
  for(let id=0;id<this.flags.length;id++)if(this.flags[id]!==0)count++;
  const ids=new Int32Array(count);
  count=0;
  for(let id=0;id<this.flags.length&&count<ids.length;id++)if(this.flags[id]!==0)ids[count++]=id;
  return ids;
 }
 snapshot():Int32Array{
  const ids=new Int32Array(this.size);
  let count=0;
  for(let id=0;id<this.flags.length&&count<ids.length;id++)if(this.flags[id]===1)ids[count++]=id;
  return ids;
 }
 /** 🪦️ Marks every pending or parked id in `keep`. */
 markLive(keep:Uint8Array):void{for(let id=0;id<this.flags.length;id++)if(this.flags[id]!==0)keep[id]=1;}
 /** 🗜️ Moves every pending or parked id to the id `map` gives it after `ReplicaBookV1.compact`. */
 remap(map:Int32Array,rows:number):void{
  const flags=new Uint8Array(rows);
  for(let id=0;id<this.flags.length;id++)if(this.flags[id]!==0)flags[map[id]!]=this.flags[id]!;
  this.flags=flags;
 }
 *keys():Generator<string>{for(const id of this.snapshot())yield this.book.name(id);}
 *entries():Generator<[string,StateEntry]>{for(const id of this.snapshot())yield [this.book.name(id),this.manifest.entryAt(id)];}
 [Symbol.iterator]():Generator<[string,StateEntry]>{return this.entries();}
}

/** 🔠️ Finds the live path that equals a given one when case is ignored, without keeping a lower-cased copy of every path: a table of ids keyed by the 32-bit hash of the folded name that the path table stored when it met the path, whose candidates are confirmed by folding their real name only when the hashes agree. */
export class ReplicaFoldsV1{
 private slots:Int32Array=new Int32Array(2048);
 private used=0;
 private revision=0;
 private dirs:Int32Array=new Int32Array(1<<20);
 private parents:Int32Array=new Int32Array(1<<20);
 readonly book:ReplicaBookV1;
 constructor(book:ReplicaBookV1){this.book=book;}
 get writes():number{return this.revision;}
 private count(id:number,step:number):void{
  this.revision++;
  const name=this.book.name(id),mask=this.dirs.length-1;
  let hash=2166136261,parent=hash;
  for(let index=0;index<name.length;index++){
   const code=name.charCodeAt(index);
   if(code===47){const slot=(hash>>>0)&mask;this.dirs[slot]=(this.dirs[slot]??0)+step;parent=hash;}
   hash=Math.imul(hash^code,16777619);
  }
  const owner=(parent>>>0)&mask;
  this.parents[owner]=(this.parents[owner]??0)+step;
 }
 private slot(directory:string):number{
  let hash=2166136261;
  for(let index=0;index<directory.length;index++)hash=Math.imul(hash^directory.charCodeAt(index),16777619);
  return (hash>>>0)&(this.dirs.length-1);
 }
 below(directory:string):number{return this.dirs[this.slot(directory)]!;}
 /** 🏘️ The live paths directly inside a directory (`""` is the worktree root); hash collisions can only raise the count, never lower it. */
 inside(directory:string):number{return this.parents[this.slot(directory)]!;}
 reserve(count:number):void{
  let size=this.slots.length;
  while(size<count*2+2)size*=2;
  if(size>this.slots.length){this.slots=new Int32Array(size);this.revision++;}
 }
 columns():Readonly<{slots:Int32Array;used:number;dirs:Int32Array;parents:Int32Array}>{return {slots:this.slots,used:this.used,dirs:this.dirs,parents:this.parents};}
 adopt(slots:Int32Array,used:number,dirs:Int32Array,parents:Int32Array):void{this.revision++;this.slots=slots;this.used=used;this.dirs=dirs;this.parents=parents;}
 find(path:string):string|undefined{
  const fold=foldNameV1(path),hash=hashText(fold),mask=this.slots.length-1;
  for(let slot=hash&mask;;slot=(slot+1)&mask){
   const held=this.slots[slot]!;
   if(held===0)return undefined;
   if(held>0&&this.book.foldHash(held-1)===hash&&foldNameV1(this.book.name(held-1))===fold)return this.book.name(held-1);
  }
 }
 add(id:number):void{
  const hash=this.book.foldHash(id),mask=this.slots.length-1;
  let fold:string|undefined,reusable=-1,slot=hash&mask;
  for(;;slot=(slot+1)&mask){
   const held=this.slots[slot]!;
   if(held===0)break;
   if(held<0){if(reusable<0)reusable=slot;continue;}
   if(this.book.foldHash(held-1)!==hash)continue;
   if(held-1===id){return;}
   if((fold??=foldNameV1(this.book.name(id)))===foldNameV1(this.book.name(held-1))){this.slots[slot]=id+1;this.count(id,1);return;}
  }
  if(reusable>=0){this.slots[reusable]=id+1;this.count(id,1);return;}
  if((this.used+1)*2>this.slots.length){this.grow();this.add(id);return;}
  this.used++;this.slots[slot]=id+1;this.count(id,1);
 }
 remove(id:number):void{
  const hash=this.book.foldHash(id),mask=this.slots.length-1;
  for(let slot=hash&mask;;slot=(slot+1)&mask){
   const held=this.slots[slot]!;
   if(held===0)return;
   if(held===id+1){this.slots[slot]=-1;this.count(id,-1);return;}
  }
 }
 /** 🪦️ Marks every id the table holds in `keep`. */
 markLive(keep:Uint8Array):void{for(const held of this.slots)if(held>0)keep[held-1]=1;}
 /** 🗜️ Points every slot at the id `map` gives it after `ReplicaBookV1.compact`; slots and counts are keyed by the folded name and stay where they are. */
 remap(map:Int32Array):void{
  this.revision++;
  for(let slot=0;slot<this.slots.length;slot++){const held=this.slots[slot]!;if(held>0)this.slots[slot]=map[held-1]!+1;}
 }
 private grow():void{
  const old=this.slots;
  this.slots=new Int32Array(old.length*2);this.used=0;
  const mask=this.slots.length-1;
  for(const held of old){
   if(held<=0)continue;
   let slot=this.book.foldHash(held-1)&mask;
   while(this.slots[slot]!==0)slot=(slot+1)&mask;
   this.slots[slot]=held;this.used++;
  }
 }
}

/** 🗒️ A list of scan entries stored as columns of ids, sizes and times in the path table instead of one object and one string per entry. */
export class ReplicaFoundV1{
 ids=new Int32Array(1024);
 bytes=new Float64Array(1024);
 mtime=new Float64Array(1024);
 flags=new Uint8Array(1024);
 readonly targets=new Map<number,string>();
 length=0;
 readonly book:ReplicaBookV1;
 constructor(book:ReplicaBookV1){this.book=book;}
 push(entry:FleetScanEntryV1):void{
  const index=this.length++;
  if(index>=this.ids.length){
   const size=Math.ceil(this.ids.length*1.5);
   this.ids=widen(this.ids,size);this.bytes=widen(this.bytes,size);this.mtime=widen(this.mtime,size);this.flags=widen(this.flags,size);
  }
  this.ids[index]=this.book.intern(entry.path);this.bytes[index]=entry.bytes;this.mtime[index]=entry.mtimeMs;
  this.flags[index]=(entry.kind==="link"?1:0)|(entry.executable?2:0);
  if(entry.target!==undefined)this.targets.set(index,entry.target);
 }
 at(index:number):FleetScanEntryV1{
  const flag=this.flags[index]!,base={path:this.book.name(this.ids[index]!),bytes:this.bytes[index]!,mtimeMs:this.mtime[index]!,executable:(flag&2)!==0};
  return (flag&1)!==0?{...base,kind:"link",target:this.targets.get(index)}:{...base,kind:"file"};
 }
}

export class Bits{
 bytes=new Uint8Array(0);
 mark(id:number):void{
  if(id>=this.bytes.length)this.bytes=widen(this.bytes,Math.max(id+1,this.bytes.length*2,1024));
  this.bytes[id]=1;
 }
 has(id:number):boolean{return id<this.bytes.length&&this.bytes[id]===1;}
}

export const pacer=(every:number):(()=>void)=>{let count=0;return ()=>{if(++count%every===0)settleHeap();};};

/** ⏳️ How much later than the remote event a local edit may have been written and still count as simultaneous (30 s): an edit written after that had the whole propagation time to see the remote content and was written on a stale view. */
export const concurrentEditMillisecondsV1=30_000;

const replicaValidators=new Map<string,CompiledJsonSchemaSubset>();

/** 🛡️ Validates one document against a named definition of the replica schema and names the first problem. */
export function requireReplicaShapeV1(definition:"Machine"|"Cursor"|"Clock"|"Lock"|"SyncSwitch"|"Home"|"ProgressEvent"|"Status"|"VerifyReport",value:unknown,message:string):void{
 let validator=replicaValidators.get(definition);
 if(validator===undefined){validator=compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},schema);replicaValidators.set(definition,validator);}
 const errors=validator.validate(value);
 if(errors.length)throw Error(`${message}: ${errors[0]}`);
}

const syncSeen=new Map<string,boolean>();

/** 🔌️ Reads the machine-local switch. Only a missing file means synchronization is on. `false` means this machine neither publishes nor applies. A switch that cannot be read (a transient error) keeps the answer of the last read and is a pause when there was none, and a switch that is no closed `SyncSwitch` is a pause: a pause is never lifted by a torn, empty or unreadable file. */
export async function syncEnabledV1(worktree:string):Promise<boolean>{
 let answer:boolean;
 try{
  const value=await readJson(localPathsV1(worktree).sync);
  if(value===undefined)answer=true;
  else{
   try{requireReplicaShapeV1("SyncSwitch",value,"Closed replica sync switch required");answer=(value as {enabled:boolean}).enabled;}
   catch{answer=false;}
  }
 }catch(error){if(!(error instanceof SyntaxError))return syncSeen.get(worktree)??false;answer=false;}
 syncSeen.set(worktree,answer);
 return answer;
}

/** 🎚️ Turns synchronization on or off for this worktree only. On removes the switch file. Off writes `.cache/f/sync.json` with the `intent` (`deliberate` by default: the fleet healer never switches such a pause on again; only `temporary` may be ended by it). The running daemon notices it on its next pass. */
export async function setSyncEnabledV1(worktree:string,enabled:boolean,intent:"deliberate"|"temporary"="deliberate"):Promise<void>{
 const paths=localPathsV1(worktree);
 if(enabled){await unlink(paths.sync).catch(error=>{if(!gone(error))throw error;});return;}
 await mkdir(paths.directory,{recursive:true});
 await writeJson(paths,paths.sync,{version:1,enabled:false,intent});
}

const probesInFlight=new Map<string,Promise<boolean>>();
const storeAccessSeen=new Map<string,StoreAccessV1>();

/** 🔌️ What the last probe of the store root found (`undefined` before the first one): `waiting-for-consent` names a volume that answers a `stat` while every open of it blocks. */
export function storeAccessSeenV1(storeRoot:string):StoreAccessV1|undefined{return storeAccessSeen.get(storeRoot);}

/** 📶️ Tells whether the store directory answers and can be opened (a probe thread lists it, so a volume that only answers `stat` counts as unreachable, see `probeStoreAccessV1`); an unmounted export leaves an empty mount point and counts as unreachable, and a store that does not answer within `deadlineMilliseconds` (15 s) counts as unreachable too. A `stat` that a hard mount blocks cannot be cancelled, so concurrent callers share the one probe that is still in flight instead of blocking one more worker thread each. */
export async function storeReachableV1(storeRoot:string,deadlineMilliseconds:number=15_000):Promise<boolean>{
 let probe=probesInFlight.get(storeRoot);
 if(probe===undefined){
  probe=stat(storePathsV1(storeRoot).root).then(async info=>{
   if(!info.isDirectory())return false;
   const access=await probeStoreAccessV1(storePathsV1(storeRoot).root,Math.round(deadlineMilliseconds*0.9));
   storeAccessSeen.set(storeRoot,access);
   if(access==="ok")markStoreSeenV1(storeRoot);
   return access==="ok";
  },()=>{storeAccessSeen.set(storeRoot,"missing");return false;}).finally(()=>{probesInFlight.delete(storeRoot);});
  probesInFlight.set(storeRoot,probe);
 }
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{return await Promise.race([probe,new Promise<boolean>(done=>{timer=setTimeout(()=>{if(storeAccessSeen.get(storeRoot)===undefined)storeAccessSeen.set(storeRoot,"stalled");done(false);},deadlineMilliseconds);timer.unref?.();})]);}
 finally{clearTimeout(timer);}
}

export const indexes=(length:number):Int32Array=>Int32Array.from({length},(_,index)=>index);

export async function pool<T>(items:ArrayLike<T>,limit:number,work:(item:T,index:number)=>Promise<void>,signal?:AbortSignal):Promise<void>{
 let next=0;
 await Promise.all(Array.from({length:Math.min(Math.max(1,limit),items.length)},async()=>{
  while(next<items.length){signal?.throwIfAborted();const index=next++;await work(items[index]!,index);}
 }));
}

async function readJson(file:string):Promise<unknown>{
 try{return JSON.parse(await readFile(file,"utf8")) as unknown;}catch(error){if(gone(error))return undefined;throw error;}
}

async function syncPath(path:string,directory:boolean):Promise<void>{
 if(directory&&process.platform==="win32")return;
 try{const handle=await open(path,directory?"r":"r+");try{await handle.sync();}finally{await handle.close();}}catch{}
}

const syncDirectory=async(directory:string):Promise<void>=>{await syncPath(directory,true);};

async function writeJson(paths:LocalPathsV1,file:string,value:unknown):Promise<void>{
 await mkdir(paths.tmp,{recursive:true});
 const temporary=join(paths.tmp,token());
 try{
  await writeFile(temporary,JSON.stringify(value));await syncPath(temporary,false);
  await rename(temporary,file);await syncDirectory(dirname(file));
 }catch(error){await rm(temporary,{force:true});throw error;}
}

export async function readIgnoreText(paths:LocalPathsV1):Promise<string>{
 try{return await readFile(paths.gitignore,"utf8");}catch(error){if(gone(error))return "";throw error;}
}

/** 🔒️ Raised when another live daemon already holds `daemon.lock` of the worktree. */
export class ReplicaBusyV1 extends Error{
 readonly pid:number;
 constructor(pid:number,file:string){super(`Another replica daemon (pid ${pid}) holds ${file}`);this.name="ReplicaBusyV1";this.pid=pid;}
}

/** 🛑️ Raised when code that runs only because the worktree code failed to start (a fallback of the boot stage) finds the local state unreadable: it keeps the state as it is instead of rebuilding it, because an older code reads a newer state as damaged. */
export class StateKeptV1 extends Error{
 readonly reason:string;
 constructor(reason:string){super(`The code started as a fallback does not rebuild the state: ${reason}`);this.reason=reason;this.name="StateKeptV1";}
}

/** 🪪️ Raised when the origin id of this machine is already owned by another machine: `origins/<origin>/home.json` carries the key of the machine that published first. Two machines for one origin would truncate each other's journal, so the second one is refused instead. */
export class OriginTakenV1 extends Error{
 readonly originId:string;
 constructor(originId:string){super(`Origin ${originId} belongs to another machine: its home.json carries another key`);this.name="OriginTakenV1";this.originId=originId;}
}

/** ⏰️ Raised instead of issuing a clock value more than 60 s ahead of the wall clock: the own journal holds events from the future (the wall clock was set forward and corrected), and a new edit stamped lower would lose against them, one stamped higher would freeze this origin on every other machine. Publishing resumes when the wall clock has caught up. */
export class ClockAheadV1 extends Error{
 readonly seconds:number;
 constructor(seconds:number){super(`Own clock is ${seconds} s ahead of the wall clock; publishing waits until the wall clock has caught up`);this.name="ClockAheadV1";this.seconds=seconds;}
}

const bootMilliseconds=():number=>Date.now()-Math.round(uptime()*1000);

export async function readLock(file:string):Promise<Readonly<{pid:number;stale:boolean}>|undefined>{
 let text:string;
 try{text=await readFile(file,"utf8");}catch(error){if(gone(error))return undefined;throw error;}
 try{
  const value=JSON.parse(text) as {pid?:unknown;startMs?:unknown;bootMs?:unknown;hb?:unknown},holder=parseProcessIdentityV1(value);
  if(holder!==undefined){
   const own=holder.pid===process.pid;
   let stale=!processHolderAliveV1(holder);
   if(!stale&&!own){
    const age=Date.now()-((await stat(file).catch(()=>undefined))?.mtimeMs??Date.now());
    if(value.hb===true&&age>staleLockMilliseconds)stale=(await readBeatV1(dirname(dirname(dirname(file))),Date.now()))?.pid!==holder.pid;
    else if(typeof value.bootMs==="number"&&Math.abs(value.bootMs-bootMilliseconds())>120_000&&age>30_000)stale=true;
   }
   return {pid:holder.pid,stale};
  }
 }catch{}
 const info=await stat(file).catch(()=>undefined);
 return {pid:0,stale:info===undefined||Date.now()-info.mtimeMs>5000};
}

async function takeSteal(file:string):Promise<boolean>{
 try{const handle=await open(file,"wx");await handle.close();return true;}
 catch(error){
  if(code(error)!=="EEXIST")throw error;
  const info=await stat(file).catch(()=>undefined);
  if(info!==undefined&&Date.now()-info.mtimeMs>10_000)await rm(file,{force:true});
  return false;
 }
}

async function acquireLock(paths:LocalPathsV1,originId:string):Promise<()=>Promise<void>>{
 await mkdir(paths.directory,{recursive:true});
 const body=JSON.stringify({version:1,...ownProcessIdentityV1(),originId,bootMs:bootMilliseconds(),hb:true}),steal=`${paths.lock}.steal`;
 for(let attempt=0;attempt<20;attempt++){
  try{
   const handle=await open(paths.lock,"wx");
   try{await handle.writeFile(body);await handle.sync();}finally{await handle.close();}
   const beat=setInterval(()=>{const now=new Date();utimes(paths.lock,now,now).catch(()=>{});},5000);
   beat.unref();
   return async()=>{clearInterval(beat);const held=await readLock(paths.lock);if(held?.pid===process.pid)await rm(paths.lock,{force:true});};
  }catch(error){
   if(code(error)!=="EEXIST")throw error;
   const held=await readLock(paths.lock);
   if(held===undefined)continue;
   if(held.stale){
    if(!await takeSteal(steal)){await sleep(50);continue;}
    try{const again=await readLock(paths.lock);if(again?.stale===true)await rm(paths.lock,{force:true});}
    finally{await rm(steal,{force:true});}
    continue;
   }
   if(held.pid===0){await sleep(50);continue;}
   throw new ReplicaBusyV1(held.pid,paths.lock);
  }
 }
 throw new ReplicaBusyV1(0,paths.lock);
}

export type Tables=Readonly<{book:ReplicaBookV1;files:CompactTableV1;manifest:CompactTableV1;queue:ReplicaQueueV1;folds:ReplicaFoldsV1;dirs:DirectoryTableV1}>;
export type Local=Readonly<{machine:Machine|undefined;cursors:Record<string,FleetCursorV1>;clock:FleetClockV1;generation:number;log:Readonly<{size:number;good:number}>;source:"checkpoint"|"takeover"|"empty";memo:Map<string,Uint8Array>;checkpointBytes:number;mixed:boolean;recovered?:string}>;

export function tablesV1():Tables{
 const book=new ReplicaBookV1(),manifest=new CompactTableV1(book,false);
 return {book,files:new CompactTableV1(book,true),manifest,queue:new ReplicaQueueV1(book,manifest),folds:new ReplicaFoldsV1(book),dirs:new DirectoryTableV1(book)};
}

export type BookCompactionRuleV1=Readonly<{deadShare:number;minimumPaths:number}>;
export type BookCompactionV1=Readonly<{before:number;after:number}>;

/** 🪦️ The live mask of the path book: 1 for every id a file row, a manifest row, a queue entry, a case fold or a present directory holds, 0 for a path no table needs any more. */
export function bookLiveV1(tables:Tables):Uint8Array{
 const keep=new Uint8Array(tables.book.count);
 tables.files.markLive(keep);tables.manifest.markLive(keep);tables.queue.markLive(keep);tables.folds.markLive(keep);tables.dirs.markLive(keep);
 return keep;
}

/** ⚖️ The interned and the live path count when the dead share has reached the rule (`BookCompaction` in the replica schema), otherwise `undefined`.
 * @see ./🧬️schema/🔣️.json */
export function bookCompactionDueV1(tables:Tables,rule:BookCompactionRuleV1=schema.definitions.BookCompaction.const):BookCompactionV1|undefined{
 const before=tables.book.count;
 if(before<rule.minimumPaths)return undefined;
 let after=0;
 for(const byte of bookLiveV1(tables))after+=byte;
 return before-after>=before*rule.deadShare?{before,after}:undefined;
}

/** 🗜️ Drops the paths no table holds and remaps every table to dense ids in the old order when the rule is due; replicated state, digests and every path's row are unchanged. Call it only where nothing else holds an id: the open does, before the replica exists, and writes a checkpoint right after, so a crash before that rename leaves the previous checkpoint and its path-keyed log.
 * @see ./🧬️schema/🔣️.json */
export function compactTablesV1(tables:Tables,rule:BookCompactionRuleV1=schema.definitions.BookCompaction.const):BookCompactionV1|undefined{
 const due=bookCompactionDueV1(tables,rule);
 if(due===undefined)return undefined;
 const map=tables.book.compact(bookLiveV1(tables));
 tables.files.remap(map,due.after);tables.manifest.remap(map,due.after);tables.queue.remap(map,due.after);tables.folds.remap(map);tables.dirs.remap(map,due.after);
 return due;
}

function storeEntry(tables:Tables,kind:"files"|"queue",path:string,entry:StateEntry|null):void{
 if(kind==="files"){
  if(entry===null){const id=tables.book.find(path);if(id!==undefined){tables.files.clearId(id);tables.folds.remove(id);}return;}
  const id=tables.book.intern(path);
  tables.files.write(id,entry);
  if(entry.operation==="delete"||indexRealmV1(path))tables.folds.remove(id);else tables.folds.add(id);
  return;
 }
 const id=tables.book.intern(path);
 if(entry===null){tables.queue.removeId(id);return;}
 tables.manifest.write(id,entry);
 tables.queue.addId(id);
}

function apply(tables:Tables,memo:Map<string,Uint8Array>,record:WalRecordV1):void{
 if(record.kind==="memo"){if(record.value===null)memo.delete(record.name);else memo.set(record.name,record.value);return;}
 storeEntry(tables,record.kind,record.path,record.entry as StateEntry|null);
}

async function replayLog(paths:LocalPathsV1,generation:number,tables:Tables,memo:Map<string,Uint8Array>):Promise<Readonly<{size:number;good:number}>>{
 const found=await readWalV1(paths.wal);
 if(found===undefined)return {size:0,good:0};
 const {data,scan}=found;
 if(scan.verdict==="corrupt")throw new StateCorruptV1("log");
 if(scan.generation===undefined||scan.generation<generation)return {size:data.length,good:0};
 if(scan.generation>generation)throw new StateCorruptV1("log generation");
 for(const payload of scan.payloads)for(const record of decodeRecordsV1(payload))apply(tables,memo,record);
 return {size:data.length,good:scan.good};
}

const typedArrays={u8:Uint8Array,u16:Uint16Array,u32:Uint32Array,i32:Int32Array,f64:Float64Array,text:Uint8Array} as const;
const headroom=(rows:number):number=>rows+(rows>>4)+1024;
const growing=(name:string):boolean=>(name.startsWith("files.")&&name!=="files.targets")||name.startsWith("book.")||name.startsWith("dirs.");

function targetsOf(bytes:Uint8Array,into:Map<number,string>):void{
 const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
 for(let position=0;position<bytes.length;){
  const id=view.getUint32(position,true),length=view.getUint32(position+4,true);
  into.set(id,Buffer.from(bytes.subarray(position+8,position+8+length)).toString("utf8"));position+=8+length;
 }
}

function targetBlob(targets:Iterable<readonly [number,string]>):Uint8Array{
 const parts:Buffer[]=[];
 for(const [id,target] of targets){
  const text=Buffer.from(target,"utf8"),head=Buffer.alloc(8);
  head.writeUInt32LE(id,0);head.writeUInt32LE(text.length,4);parts.push(head,text);
 }
 return Buffer.concat(parts);
}

async function loadCheckpoint(file:string,tables:Tables):Promise<Readonly<{generation:number;bytes:number;memo:Map<string,Uint8Array>}>|undefined>{
 const arrays=new Map<string,ArrayBufferView>(),rowsOf=new Map<string,number>(),memo=new Map<string,Uint8Array>();
 let pages:Buffer|undefined,pageUsed=0;
 const header=await readCheckpointV1(file,(name,length)=>{
  if(name.startsWith("memo:")){const bytes=new Uint8Array(length);memo.set(name.slice(5),bytes);return bytes;}
  const kind=checkpointPartsV1[name];
  if(kind===undefined)return undefined;
  const width=partWidthV1[kind]!;
  if(length%width!==0)throw new StateCorruptV1(`part ${name}`);
  if(name==="book.pages"){pages=Buffer.allocUnsafe(Math.ceil(length/pageBytes)*pageBytes);pageUsed=length;return pages.subarray(0,length);}
  const stride=name.endsWith(".sha")?32:1,rows=length/width/stride,capacity=(growing(name)?headroom(rows):rows)*stride+(name==="book.starts"?1:0),array=new typedArrays[kind](capacity);
  arrays.set(name,array);rowsOf.set(name,rows);
  return new Uint8Array(array.buffer,0,length);
 });
 if(header===undefined)return undefined;
 const get=<T extends ArrayBufferView>(name:string):T=>{const value=arrays.get(name);if(value===undefined)throw new StateCorruptV1(`missing part ${name}`);return value as unknown as T;};
 const agree=(names:readonly string[],rows:number):void=>{for(const name of names)if(rowsOf.get(name)!==rows)throw new StateCorruptV1(`rows of ${name}`);};
 const meta=get<Float64Array>("meta"),fileRows=meta[2]!,queued=rowsOf.get("queue.ids")!;
 if(meta.length<3||(rowsOf.get("folds.dirs")??1)%2!==0)throw new StateCorruptV1("meta");
 agree(["book.starts","book.lengths","book.hashes","book.folded"],header.paths);
 agree(["files.flags","files.ms","files.counter","files.origin","files.bytes","files.sha","files.mtime","files.seen"],fileRows);
 agree(["queue.flags","queue.ms","queue.counter","queue.origin","queue.bytes","queue.sha"],queued);
 if(fileRows>header.paths||queued>header.paths)throw new StateCorruptV1("row counts");
 const pageList:Buffer[]=[];
 if(pages!==undefined)for(let offset=0;offset<pages.length;offset+=pageBytes)pageList.push(pages.subarray(offset,offset+pageBytes));
 const origins=Buffer.from(get<Uint8Array>("origins")).toString("utf8");
 tables.book.adopt({starts:get("book.starts"),lengths:get("book.lengths"),hashes:get("book.hashes"),folded:get("book.folded"),pages:pageList,used:pageList.length===0?pageBytes:pageUsed-(pageList.length-1)*pageBytes},header.paths,origins===""?[]:origins.split("\n"));
 const column=(table:"files"|"queue")=>({flags:get<Uint8Array>(`${table}.flags`),ms:get<Float64Array>(`${table}.ms`),counter:get<Uint32Array>(`${table}.counter`),origin:get<Uint16Array>(`${table}.origin`),bytes:get<Float64Array>(`${table}.bytes`),sha:get<Uint8Array>(`${table}.sha`)});
 tables.files.adopt({...column("files"),mtime:get("files.mtime"),seen:get("files.seen")},get("fold"),meta[0]!);
 targetsOf(get<Uint8Array>("files.targets"),tables.files.targets);
 const ids=get<Int32Array>("queue.ids");
 tables.manifest.reserve(tables.files.flags.length);
 tables.manifest.adoptRows(ids,column("queue"));
 targetsOf(get<Uint8Array>("queue.targets"),tables.manifest.targets);
 tables.queue.reserve(ids.reduce((top,id)=>Math.max(top,id+1),0));
 for(const id of ids)tables.queue.addId(id);
 const buckets=(name:string):Int32Array=>{
  const dense=new Int32Array(1<<20),pairs=get<Int32Array>(name);
  for(let index=0;index<rowsOf.get(name)!;index+=2){if(pairs[index]!<0||pairs[index]!>=dense.length)throw new StateCorruptV1("folds");dense[pairs[index]!]=pairs[index+1]!;}
  return dense;
 };
 tables.folds.adopt(get("folds.slots"),meta[1]!,buckets("folds.dirs"),buckets("folds.parents"));
 const members=get<Int32Array>("dirs.members");
 agree(["dirs.present"],rowsOf.get("dirs.mtime")!);
 tables.dirs.adopt(get("dirs.mtime"),get("dirs.present"),members,rowsOf.get("dirs.members")!);
 return {generation:header.generation,bytes:96+header.payloadBytes,memo};
}

async function takeOverState(paths:LocalPathsV1,tables:Tables):Promise<number|undefined>{
 const expected=Math.ceil(((await stat(paths.takeoverState).catch(()=>undefined))?.size??0)/stateBytesPerEntry);
 if(expected===0)return undefined;
 tables.book.reserve(expected);tables.files.reserve(expected);tables.manifest.reserve(expected);tables.queue.reserve(expected);tables.folds.reserve(expected);
 let version:unknown,generation:unknown,sawFiles=false,sawQueue=false;
 const pace=pacer(paceEntries),fail=():never=>{throw new StateCorruptV1("state.json");};
 try{
  await streamMembersV1(paths.takeoverState,new Set(["files","queue"]),(outer,inner,text)=>{
   if(inner===undefined){
    const value=JSON.parse(text) as unknown;
    if(outer==="version")version=value;
    else if(outer==="generation")generation=value;
    else if(outer==="files"||outer==="queue")fail();
    return;
   }
   pace();
   storeEntry(tables,outer==="files"?"files":"queue",inner,JSON.parse(text) as StateEntry);
  },outer=>{if(outer==="files")sawFiles=true;else sawQueue=true;});
 }catch(error){
  if(gone(error))return undefined;
  if(error instanceof StateCorruptV1||error instanceof SyntaxError||(error as Error).message.startsWith("Closed JSON object required")||(error as Error).message.startsWith("Closed replica state"))return fail();
  throw error;
 }
 if(version!==1||typeof generation!=="number"||!sawFiles||!sawQueue)return fail();
 return generation;
}

async function takeOverLog(paths:LocalPathsV1,generation:number,tables:Tables):Promise<void>{
 let data:Buffer;
 try{data=await readFile(paths.takeoverLog);}catch(error){if(gone(error))return;throw error;}
 const good=data.lastIndexOf(10)+1,lines=data.toString("utf8",0,good).split("\n");
 lines.pop();
 if(lines.length===0)return;
 const parse=(line:string):Record<string,unknown>=>{try{return JSON.parse(line) as Record<string,unknown>;}catch{throw new StateCorruptV1("state.log");}};
 if(parse(lines[0]!).generation!==generation)return;
 for(let index=1;index<lines.length;index++){
  const value=parse(lines[index]!);
  if((value.kind!=="files"&&value.kind!=="queue")||typeof value.path!=="string"||value.path===""||typeof value.entry!=="object")throw new StateCorruptV1("state.log");
  storeEntry(tables,value.kind,value.path,value.entry as StateEntry|null);
 }
}

export type LoadMode="open"|"read"|"ignore";

async function foldOlderFormat(paths:LocalPathsV1,tables:Tables):Promise<void>{
 const older=tablesV1(),generation=await takeOverState(paths,older);
 if(generation!==undefined)await takeOverLog(paths,generation,older);
 for(const id of older.files.ids()){
  const path=older.book.name(id),entry=older.files.entryAt(id),known=tables.files.get(path);
  if(known===undefined||winsV1(entry.hlc,known.hlc))storeEntry(tables,"files",path,entry);
 }
}

const mtimeOf=async(file:string):Promise<number>=>(await stat(file).catch(()=>undefined))?.mtimeMs??0;
const memoJson=(memo:Map<string,Uint8Array>,name:string):unknown=>{
 const raw=memo.get(name);
 if(raw===undefined)return undefined;
 try{return JSON.parse(Buffer.from(raw).toString("utf8")) as unknown;}catch{throw new StateCorruptV1(`memo ${name}`);}
};

export async function readMachine(file:string):Promise<unknown>{
 try{
  const value=await readJson(file);
  if(value!==undefined)requireReplicaShapeV1("Machine",value,"Closed replica machine required");
  return value;
 }catch(error){
  if(error instanceof SyntaxError||messageOf(error).startsWith("Closed replica machine"))return undefined;
  throw error;
 }
}

async function replayPrevious(paths:LocalPathsV1,generation:number,tables:Tables,memo:Map<string,Uint8Array>):Promise<void>{
 let complete=true;
 for(const file of [paths.walPrevious,paths.wal]){
  const found=await readWalV1(file);
  if(found===undefined)continue;
  const {scan}=found;
  if(scan.verdict==="corrupt")throw new StateCorruptV1("log");
  const wanted=file===paths.walPrevious?generation:scan.generation===generation?generation:generation+1;
  if(scan.generation!==wanted||!complete)continue;
  for(const payload of scan.payloads)for(const record of decodeRecordsV1(payload))apply(tables,memo,record);
  if(scan.verdict==="torn")complete=false;
 }
}

/** 🛟️ Loads the local state: the newest checkpoint with its delta log; when the newest checkpoint is corrupt or missing (a torn or failed write, a lost rename) the previous good checkpoint with the logs that extend it (`state.wal.prev`, then `state.wal`), reported in `recovered` with the reason, so a bad checkpoint costs the changes since the previous one and never the whole state. Only when both fail does the error reach the caller, which rebuilds from the store. */
export async function loadLocal(paths:LocalPathsV1,tables:Tables,mode:LoadMode="read"):Promise<Local>{
 if(mode==="ignore")return loadSlot(paths,tables,mode,"newest");
 try{return await loadSlot(paths,tables,mode,"newest");}
 catch(error){
  if(!(error instanceof StateCorruptV1)||!await stat(paths.checkpointPrevious).then(()=>true,()=>false))throw error;
  Object.assign(tables,tablesV1());
  try{return {...await loadSlot(paths,tables,mode,"previous"),recovered:error.message};}
  catch(second){if(!(second instanceof StateCorruptV1))throw second;Object.assign(tables,tablesV1());throw error;}
 }
}

async function loadSlot(paths:LocalPathsV1,tables:Tables,mode:LoadMode,slot:"newest"|"previous"):Promise<Local>{
 const machine=await readMachine(paths.machine);
 let source:Local["source"]="empty",generation=0,checkpointBytes=0,memo=new Map<string,Uint8Array>(),log={size:0,good:0},mixed=false;
 if(mode!=="ignore"){
  const jsonNewer=Math.max(await mtimeOf(paths.takeoverState),await mtimeOf(paths.takeoverLog))>Math.max(await mtimeOf(paths.checkpoint),await mtimeOf(paths.wal));
  const loaded=await loadCheckpoint(slot==="newest"?paths.checkpoint:paths.checkpointPrevious,tables);
  if(loaded===undefined&&slot==="newest"&&await stat(paths.checkpointPrevious).then(()=>true,()=>false))throw new StateCorruptV1("checkpoint missing");
  if(loaded===undefined){
   const taken=await takeOverState(paths,tables);
   if(taken!==undefined){source="takeover";generation=taken;await takeOverLog(paths,taken,tables);}
  }
  if(loaded!==undefined){source="checkpoint";generation=loaded.generation;checkpointBytes=loaded.bytes;memo=loaded.memo;}
  if(source!=="takeover"){
   if(slot==="newest")log=await replayLog(paths,generation,tables,memo);
   else await replayPrevious(paths,generation,tables,memo);
  }
  if(source==="checkpoint"&&jsonNewer){await foldOlderFormat(paths,tables);mixed=true;}
  if(mode==="open"&&source==="empty"&&machine!==undefined)throw new StateCorruptV1("state missing");
 }
 tables.manifest.mirror(tables.files,tables.queue);
 let cursors:unknown,clock:unknown;
 if(source==="checkpoint"){
  cursors=memoJson(memo,"cursors");clock=memoJson(memo,"clock");
  if(cursors!==undefined)try{requireReplicaShapeV1("Cursor",{version:1,cursors},"Closed replica cursor required");}catch{throw new StateCorruptV1("memo cursors");}
  if(clock!==undefined)try{requireReplicaShapeV1("Clock",{version:1,...(clock as object)},"Closed replica clock required");}catch{throw new StateCorruptV1("memo clock");}
 }
 if(cursors===undefined&&mode!=="ignore"){
  const document=await readJson(paths.cursor);
  if(document!==undefined)requireReplicaShapeV1("Cursor",document,"Closed replica cursor required");
  cursors=(document as {cursors:Record<string,FleetCursorV1>}|undefined)?.cursors;
 }
 if(clock===undefined){
  const document=await readJson(paths.clock);
  if(document!==undefined)requireReplicaShapeV1("Clock",document,"Closed replica clock required");
  clock=document;
 }
 const hybrid=clock as {ms:number;counter:number}|undefined;
 return {machine:machine as Machine|undefined,cursors:{...(cursors as Record<string,FleetCursorV1>|undefined)},clock:{ms:hybrid?.ms??0,counter:hybrid?.counter??0},generation,log,source,memo,checkpointBytes,mixed};
}

export function settle(options:ReplicaOptionsV1):Settings{
 requireOriginIdV1(options.originId);
 if(!originPattern.test(options.groupId))throw Error(`Closed replica group id required: ${options.groupId}`);
 return {stepScheduler:options.stepScheduler,echoRevertSeconds:options.echoRevertSeconds??ECHO_REVERT_POLICY_V1.windowSeconds,applyMilliseconds:options.applyMilliseconds??APPLY_BUDGET_MILLISECONDS_V1,roundMilliseconds:options.roundMilliseconds??ROUND_BUDGET_MILLISECONDS_V1,observeMilliseconds:options.observeMilliseconds??OBSERVE_BUDGET_MILLISECONDS_V1,newerCode:options.newerCode===true,worktree:options.worktree,storeRoot:options.storeRoot,originId:options.originId,groupId:options.groupId,pollMilliseconds:options.pollMilliseconds??250,scanSeconds:options.scanSeconds??90,debounceMilliseconds:options.debounceMilliseconds??150,retentionDays:options.retentionDays??14,concurrency:options.concurrency??8,persistMilliseconds:options.persistMilliseconds??5000,modeless:options.modeless??process.platform==="win32",symlinks:options.symlinks,caseInsensitive:options.caseInsensitive,now:options.now??Date.now,...options.space===undefined?{}:{space:options.space},concurrentEditMilliseconds:options.concurrentEditMilliseconds??concurrentEditMillisecondsV1,catchUpProbeEvents:options.catchUpProbeEvents??catchUpProbeEventsV1,catchUpMilliseconds:options.catchUpMilliseconds??catchUpMillisecondsV1,compaction:options.compaction??compactionDefaultsV1,ancestry:options.ancestry??gitPathAncestryV1(options.worktree)};
}

export const filesKey=(id:number):number=>id*2,queueKey=(id:number):number=>id*2+1;

export function setFile(replica:ReplicaV1,path:string,entry:StateEntry):void{
 const id=replica.book.intern(path);
 if(entry.operation==="put"&&entry.unverified!==true){
  const before=replica.files.get(path);
  if(before?.operation!=="put"||before.unverified===true||before.hlc!==entry.hlc||before.sha256!==entry.sha256){let runs=appliedRuns.get(replica);if(runs===undefined){runs=new Map();appliedRuns.set(replica,runs);}runs.set(path,replica.settings.now());}
 }
 replica.files.write(id,entry);
 if(entry.operation==="delete")replica.folds.remove(id);else replica.folds.add(id);
 replica.changed.add(filesKey(id));replica.dirty=true;
}

function forget(replica:ReplicaV1,path:string):void{
 const id=replica.book.find(path);
 if(id===undefined||!replica.files.live(id))return;
 replica.folds.remove(id);replica.files.clearId(id);
 replica.changed.add(filesKey(id));replica.dirty=true;
}

const foldedLive=new WeakMap<ReplicaV1,{at:number;index:Map<string,string>}>();
function liveFoldedV1(replica:ReplicaV1):Map<string,string>{
 const now=replica.settings.now(),held=foldedLive.get(replica);
 if(held!==undefined&&now-held.at<30_000)return held.index;
 const index=foldedIndexV1((function*(){for(const id of replica.manifest.ids())if(replica.manifest.operationAt(id)!=="delete"&&replica.manifest.live(id))yield replica.book.name(id);})());
 foldedLive.set(replica,{at:now,index});
 return index;
}

const repairRequest=(worktree:string):string=>join(worktree,".cache","f","repair");

/** 🩹 Tells whether this machine was asked to repair its worktree (`.cache/f/repair` exists). */
export async function repairRequestedV1(worktree:string):Promise<boolean>{
 try{await lstat(repairRequest(worktree));return true;}catch{return false;}
}

/** 🔁️ The nonce of the restart directive this machine handled last (`null` when none): kept in the worktree so that a respawned daemon does not run the same order again.
 * @see ../🩺️attest/🧬️schema/🔣️.json */
export function handledRestart(worktree:string):string|null{
 try{const value=JSON.parse(readFileSync(join(worktree,".cache","f","restart-handled.json"),"utf8")) as {nonce?:unknown};return typeof value.nonce==="string"?value.nonce:null;}catch{return null;}
}

/** 🔁️ Records the nonce of a restart directive before the daemon exits for it. */
export function noteRestartHandled(worktree:string,nonce:string):void{
 mkdirSync(join(worktree,".cache","f"),{recursive:true});
 writeFileSync(join(worktree,".cache","f","restart-handled.json"),JSON.stringify({version:1,nonce}));
}

const verifyRequestPath=(worktree:string):string=>join(worktree,".cache","f","verify-request.json"),verifyReportPath=(worktree:string):string=>join(worktree,".cache","f","verify-report.json");

/** 🔍️ Takes the verify request a client left for the running daemon (`.cache/f/verify-request.json`) and returns its nonce; `undefined` while none waits. */
export async function takeVerifyRequestV1(worktree:string):Promise<string|undefined>{
 try{
  const value=JSON.parse(await readFile(verifyRequestPath(worktree),"utf8")) as {nonce?:unknown};
  await rm(verifyRequestPath(worktree),{force:true});
  return typeof value.nonce==="string"?value.nonce:undefined;
 }catch{return undefined;}
}

/** 🔍️ Leaves the answer of a daemon verify (`.cache/f/verify-report.json`): the closed `VerifyReport`, or the error text when the verify failed. */
export async function answerVerifyV1(worktree:string,nonce:string,answer:Readonly<{report:VerifyReportV1}|{error:string}>):Promise<void>{
 const file=verifyReportPath(worktree),temporary=`${file}.${process.pid}.tmp`;
 await writeFile(temporary,JSON.stringify({version:1,nonce,...answer}));
 await rename(temporary,file);
}

/** 🔍️ The identity (pid and start time) of the daemon that holds the lock of this machine, so that a request can follow a restart: a daemon that took the request and went away leaves it unanswered. */
const daemonOfV1=async(worktree:string):Promise<string|undefined>=>{
 try{const value=JSON.parse(await readFile(join(worktree,".cache","f","daemon.lock"),"utf8")) as {pid?:unknown;startMs?:unknown};return `${String(value.pid)}:${String(value.startMs)}`;}catch{return undefined;}
};

/** 🔍️ Asks the running daemon of this machine to verify through its control channel and waits for the answer: the `VerifyReport` it computed, or an error when it failed, when none came within `limitMilliseconds` or when the signal fired. */
export async function askDaemonVerifyV1(worktree:string,signal:AbortSignal,limitMilliseconds:number,pollMilliseconds=500):Promise<VerifyReportV1>{
 const nonce=randomUUID();
 await mkdir(join(worktree,".cache","f"),{recursive:true});
 const post=():Promise<void>=>writeFile(verifyRequestPath(worktree),JSON.stringify({version:1,nonce}));
 await post();
 let daemon=await daemonOfV1(worktree);
 const until=Date.now()+limitMilliseconds;
 while(Date.now()<until){
  if(signal.aborted)throw Error("Replica verify cancelled");
  const now=await daemonOfV1(worktree);
  if(now!==undefined&&now!==daemon){daemon=now;await post();}
  const value=await readFile(verifyReportPath(worktree),"utf8").then(text=>JSON.parse(text) as {nonce?:unknown;report?:VerifyReportV1;error?:string},()=>undefined);
  if(value?.nonce===nonce){if(value.report!==undefined)return value.report;throw Error(value.error??"Replica verify failed");}
  await new Promise(resolve=>setTimeout(resolve,pollMilliseconds));
 }
 await rm(verifyRequestPath(worktree),{force:true});
 throw Error("Replica verify timed out waiting for the daemon");
}

/** 🧯 Asks the running replica of this machine to repair its worktree on its next pass. */
export async function requestRepairV1(worktree:string):Promise<void>{
 await mkdir(join(worktree,".cache","f"),{recursive:true});
 await writeFile(repairRequest(worktree),"");
}

/** 🧲️ Folds the store and takes over every register this machine does not hold or holds older: the manifest row is replaced and the path is queued, so the follow adopts it when the disk content matches (size first, hash only for the same size) and nothing of it is published as new; returns how many paths were queued. */
export async function takeOverRegistersV1(replica:ReplicaV1,signal?:AbortSignal):Promise<number>{
 const {manifest,queue,book,settings}=replica;
 let count=0,complete=true;
 const folded=await foldStoreV1(settings.storeRoot,heldFoldV1(replica),signal,event=>{if(event.event==="rejoin-required"||event.event==="clock-skew")complete=false;}),turn=yieldingV1();
 for(const [path,entry] of folded.manifest.entries()){
  await turn();
  const known=manifest.get(path);
  if(known!==undefined&&!winsV1(entry.hlc,known.hlc))continue;
  manifest.set(path,plain(entry));
  const id=book.intern(path);
  if(!queue.hasId(id)){enqueueId(replica,id);count++;}
 }
 if(complete)for(const id of manifest.ids()){
  await turn();
  const path=book.name(id);
  if(folded.manifest.get(path)!==undefined)continue;
  manifest.clearId(id);queue.removeId(id);forget(replica,path);replica.changed.add(queueKey(id));replica.dirty=true;
  count++;
 }
 return count;
}

/** 🚑 Folds the store and takes over every register this machine does not hold or holds older (events an earlier daemon read past without keeping, the stage realm included), then queues every shared file or link of the manifest that is absent on disk although the local state holds it as applied, so the next follow materialises them, and consumes the request; returns how many were queued. A local deletion that was not published yet is undone by a requested repair; a repair after a `drift` keeps it (`Repair` of the schema) so that the next walk publishes the delete. */
export async function repairV1(replica:ReplicaV1,signal?:AbortSignal,trigger:keyof typeof schema.definitions.Repair.const="request"):Promise<number>{
 const {manifest,queue,book,settings}=replica;
 let count=await takeOverRegistersV1(replica,signal);
 const listings=new Map<string,Set<string>>(),ignoresCase=caseless.get(replica)===true,turn=yieldingV1(),restoreAbsent=schema.definitions.Repair.const[trigger].restoreAbsent;
 for(const id of manifest.ids()){
  signal?.throwIfAborted();
  await turn();
  const path=book.name(id);
  if(indexRealmV1(path)||queue.hasId(id)||manifest.entryAt(id).operation==="delete"||!sharedV1(path,false,replica.ignore)||linkless(replica,id))continue;
  try{
   await lstat(absolute(settings.worktree,path));
   if(ignoresCase&&!await spelledIn(listings,absolute(settings.worktree,path))){enqueueId(replica,id);count++;}
  }
  catch(error){if(!gone(error))throw error;if(!restoreAbsent)continue;forget(replica,path);enqueueId(replica,id);count++;}
 }
 count+=await disagreeing(replica,signal);
 await rm(repairRequest(settings.worktree),{force:true});
 return count;
}

/** 🪢 Brings the applied state back in line with the manifest without touching the disk: a manifest entry whose applied row is missing or carries another hlc is queued (the follow then applies or drops it), an applied row without a manifest entry is forgotten (the next walk publishes the file if it still exists). Returns how many paths it touched. */
async function disagreeing(replica:ReplicaV1,signal?:AbortSignal):Promise<number>{
 const {manifest,files,queue,book}=replica,turn=yieldingV1();
 let count=0;
 for(const id of manifest.ids()){
  signal?.throwIfAborted();
  await turn();
  if(queue.hasId(id)||indexRealmV1(book.name(id)))continue;
  if(!files.live(id)||!files.sameHlcAs(manifest,id)){enqueueId(replica,id);count++;}
 }
 for(const id of files.ids()){
  signal?.throwIfAborted();
  await turn();
  if(files.operationAt(id)==="delete"||manifest.live(id)||indexRealmV1(book.name(id)))continue;
  forget(replica,book.name(id));count++;
 }
 return count;
}

export function enqueueId(replica:ReplicaV1,id:number):void{
 replica.queue.addId(id);replica.changed.add(queueKey(id));replica.dirty=true;
}

function dequeue(replica:ReplicaV1,path:string):void{
 const id=replica.book.find(path);
 if(id===undefined)return;
 dequeueIdV1(replica,id);
}

/** 📤️ Takes the path with `id` out of the incoming queue and notes the change for the next state write (one row in the log of the turn, never a write of its own). */
export function dequeueIdV1(replica:ReplicaV1,id:number):void{
 replica.queue.removeId(id);replica.changed.add(queueKey(id));replica.dirty=true;
}

const journalRepair=(replica:ReplicaV1)=>(repair:Readonly<{segment:number;bytes:number;found:number}>):void=>{replica.say({event:"journal-repaired",count:repair.segment,bytes:repair.bytes,done:repair.found,reason:"segment-shorter-than-head"});};

const indexHosts=new WeakMap<ReplicaV1,IndexHostV1>();

const authorHeads=new WeakMap<ReplicaV1,FleetHeadV1|null>();
const applyPhases=new WeakMap<ReplicaV1,ApplyPhaseV1>();
/** 🧭️ The tracker of the awaits of the apply path of one replica (see `🐕️apply-stall`). */
export function applyPhaseOf(replica:ReplicaV1):ApplyPhaseV1{
 let phase=applyPhases.get(replica);
 if(phase===undefined){phase=createApplyPhaseV1(replica.settings.now);applyPhases.set(replica,phase);}
 return phase;
}
/** 🧭️ Runs one await of the apply path with its label listed as open while it runs, so the record of a stall names it. */
async function phased<T>(replica:ReplicaV1,label:string,work:()=>Promise<T>):Promise<T>{
 const leave=applyPhaseOf(replica).enter(label);
 try{return await work();}finally{leave();}
}

function recordOutboundHead(replica:ReplicaV1,head:FleetHeadV1):void{
 const origin=replica.settings.originId,previous=replica.cursors[origin],next={segment:head.segment,bytes:head.bytes};
 replica.cursors[origin]=next;
 if(previous===undefined||cursorAheadV1(next,previous))replica.beat();
}

function indexHost(replica:ReplicaV1):IndexHostV1{
 const known=indexHosts.get(replica);
 if(known!==undefined)return known;
 const {manifest,files,queue,book,settings}=replica;
 const host:IndexHostV1={
  worktree:settings.worktree,server:settings.originId===`${settings.groupId}-server`,archivist:`${settings.groupId}-server`,now:settings.now,
  base:()=>manifest.get(INDEX_BASE_V1),
  prepareStageInputs:async(oids,paths,signal)=>(await publishStageInputs(replica,oids,paths,signal)).ready,
  each:visit=>{const base=book.find(INDEX_BASE_V1);for(const id of book.stageIds())if(id!==base&&manifest.live(id))visit(book.name(id),manifest.entryAt(id));},
  held:visit=>{for(const id of book.stageIds())if(files.live(id))visit(book.name(id),plain(files.entryAt(id)));},
  pending:()=>{const found=new Map<string,FleetManifestEntryV1>();for(const id of book.stageIds())if(queue.hasId(id))found.set(book.name(id),manifest.entryAt(id));return found;},
  emit:async events=>{
   try{
    await ensureHome(replica);
    const stamped:FleetEventV1[]=events.map(event=>({version:1,hlc:mint(replica),operation:event.operation,path:event.path,...(event.target===undefined?{}:{target:event.target}),base:null}));
    const head=await appendEventsV1(settings.storeRoot,settings.originId,stamped,journalRepair(replica));
    recordOutboundHead(replica,head);
    for(const event of stamped){
     const entry:StateEntry=event.operation==="delete"?{hlc:event.hlc,operation:"delete",mtimeMs:0,unverified:true as const}:{hlc:event.hlc,operation:"link",target:event.target!,mtimeMs:0,unverified:true as const},id=book.intern(event.path);
     files.write(id,entry);manifest.set(event.path,plain(entry));replica.changed.add(filesKey(id));
    }
    replica.dirty=true;
    return stamped.map(event=>event.hlc);
   }catch(error){
    if(!sharing(error))throw error;
    noteOnce(replica,`blocked:journal:${code(error)}`,{event:"blocked",reason:code(error)});
    return undefined;
   }
  },
  settle:paths=>{
   for(const path of paths){
    const id=book.find(path);
    if(id===undefined||!manifest.live(id))continue;
    files.write(id,{...plain(manifest.entryAt(id)),mtimeMs:0,unverified:true as const});replica.changed.add(filesKey(id));dequeue(replica,path);
   }
   replica.dirty=true;
  },
  enqueue:paths=>{for(const path of paths)enqueueId(replica,book.intern(path));},
  say:event=>{replica.say(event);}
 };
 indexHosts.set(replica,host);
 return host;
}

function requeue(replica:ReplicaV1):void{
 const {files,manifest,queue}=replica;
 for(const id of manifest.ids())if(!queue.hasId(id)&&(!files.live(id)||!files.sameHlcAs(manifest,id)))enqueueId(replica,id);
}

const claimNotifiers=new WeakMap<ReplicaV1,ReplicaClaimNotifierV1>();
/** 🏷️ Says a `claimed` event for every published or applied path that another live agent claimed (a published change meets the claims of other machines, an applied change the claims of this machine); the claims are read through a notifier that refreshes at most every few seconds, and nothing here can stop or delay a publication.
 * @see ./🏷️claims/🟦️.ts */
function noteClaimsV1(replica:ReplicaV1,direction:"applied"|"published",paths:readonly string[]):void{
 if(paths.length===0)return;
 try{
  let notifier=claimNotifiers.get(replica);
  if(notifier===undefined){notifier=createReplicaClaimNotifierV1({worktree:replica.settings.worktree,storeRoot:replica.settings.storeRoot,originId:replica.settings.originId,now:replica.settings.now,say:event=>{replica.say(event);}});claimNotifiers.set(replica,notifier);}
  notifier.note(direction,paths);
 }catch{}
}

export function noteOnce(replica:ReplicaV1,key:string,event:Omit<ReplicaEventV1,"version">,incomingWorktree?:boolean,nativeCode?:TargetSharingCodeV1,operation?:TargetSharingOperationV1,target?:RenameEpermTargetV1):void{
 if(event.event==="refused"&&event.path!==undefined){replica.refusedPaths.record=noteRefusedPathV1(replica.refusedPaths.record,event.path,event.reason??"-",replica.settings.now());replica.refusedPaths.dirty=true;}
 const {announce,count}=replica.failures.note(key,event.reason==="disk-short"||event.reason==="publish-lag"?event.reason:event.message??event.reason??key,incomingWorktree,nativeCode,operation,target);
 if(replica.trust.failure(key)&&classifyFailureV1(key)==="wait")noteOnce(replica,`blocked-long:${key.slice("blocked:".length)}`,{event:"error",message:`The wait ${key} lasts past ${trustPolicyV1.waitBoundMilliseconds/1000} s and the manifest can no longer be trusted. / Das Warten ${key} dauert länger als ${trustPolicyV1.waitBoundMilliseconds/1000} s und dem Manifest kann nicht mehr vertraut werden.`});
 if(replica.noted.size>=noteCapacity)replica.noted.clear();
 replica.noted.add(key);
 if(announce)replica.say(count>1?{...event,count}:event);
}

export function resolved(replica:ReplicaV1,key:string):void{replica.noted.delete(key);replica.failures.clear(key);replica.trust.resolved(key);}

/** 🧵️ After a crash the own journal can be ahead of the persisted state (events appended, state not yet written): the events after the persisted own cursor are replayed into the state with an unknown modification time, so that the next scan rehashes those files and publishes a delete for each one that left the disk meanwhile. */
async function replayOwnTail(replica:ReplicaV1,store:<T>(step:string,work:()=>Promise<T>)=>Promise<T>,later:ReplicaCatchUpV1[]):Promise<void>{
 const {storeRoot,originId}=replica.settings,cursor=replica.cursors[originId];
 let read:Awaited<ReturnType<typeof readEventSpansV1>>;
 try{
  const head=await store("tail-head",()=>readHeadV1(storeRoot,originId));
  if(head===undefined||cursor!==undefined&&cursor.segment===head.segment&&cursor.bytes===head.bytes)return;
  read=await store("tail",()=>readEventSpansV1(storeRoot,originId,cursor));
 }catch(error){if(error instanceof StoreStalledV1)later.push(()=>replayOwnTail(replica,(_step,work)=>work(),later));return;}
 for(const event of read.events){
  const known=replica.files.get(event.path);
  if(known!==undefined&&known.hlc>=event.hlc)continue;
  if(indexRealmV1(event.path)){
   const stage:StateEntry=event.operation==="delete"?{hlc:event.hlc,operation:"delete",mtimeMs:0,unverified:true as const}:{hlc:event.hlc,operation:"link",target:event.target!,mtimeMs:0,unverified:true as const},id=replica.book.intern(event.path);
   replica.files.write(id,stage);replica.manifest.set(event.path,plain(stage));replica.changed.add(filesKey(id));
   continue;
  }
  const entry:StateEntry=event.operation==="delete"?{hlc:event.hlc,operation:"delete",mtimeMs:0,unverified:true as const}:event.operation==="link"?{hlc:event.hlc,operation:"link",target:event.target!,mtimeMs:0,unverified:true as const}:{hlc:event.hlc,operation:"put",sha256:event.sha256!,bytes:event.bytes!,executable:event.executable!,mtimeMs:0,unverified:true as const};
  setFile(replica,event.path,entry);replica.manifest.set(event.path,plain(entry));
 }
 replica.cursors[originId]=read.cursor;replica.dirty=true;
}

type HomeRecord=Readonly<{group?:string;key?:string}>;

async function readHome(storeRoot:string,originId:string):Promise<HomeRecord|undefined>{
 try{
  const value=JSON.parse(await readFile(join(storePathsV1(storeRoot).origins,originId,"home.json"),"utf8")) as unknown;
  requireReplicaShapeV1("Home",value,"Closed replica home required");
  return value as HomeRecord;
 }catch{return undefined;}
}

/** ⏱️ How long one store read of the open may take before the store counts as stalled (10 s): the open then goes on without it and leaves the step to `catchUpReplicaV1`. */
export const openStoreMillisecondsV1=10_000;

/** 📌️ A store step of the open that did not return in time and runs again once the store answers. */
export type ReplicaCatchUpV1=()=>Promise<void>;

const catchUps=new WeakMap<ReplicaV1,readonly ReplicaCatchUpV1[]>();

/** 🔁️ Runs the store steps that the open had to skip because the store stalled (the staging clean-up, the check of the home record, the replay of the own journal tail) in order, and forgets each one that finished; one that stalls again stays for the next call and the error ends the call. The daemon calls it in the first store turn after the open. */
export async function catchUpReplicaV1(replica:ReplicaV1):Promise<number>{
 let pending=catchUps.get(replica)??[],done=0;
 while(pending.length>0){
  await pending[0]!();
  pending=pending.slice(1);catchUps.set(replica,pending);done++;
 }
 return done;
}

/** 🚪️ Opens a replica: takes the single-daemon lock (stale locks of dead pids are taken over), clears torn staging files, streams machine, state, cursors and clock into the compact tables, recovers the clock from the own head and queues every store winner the tree does not hold yet. */
export async function openReplicaV1(options:ReplicaOptionsV1,sink:ReplicaSinkV1=()=>{},signal?:AbortSignal):Promise<ReplicaV1>{
 const settings=settle(options),paths=localPathsV1(settings.worktree),later:ReplicaCatchUpV1[]=[];
 let stalled:string|undefined,probed=false;
 const store=async<T>(step:string,work:()=>Promise<T>):Promise<T>=>{
  if(stalled!==undefined)throw new StoreStalledV1();
  const limit=options.openStoreMilliseconds??openStoreMillisecondsV1;
  try{
   if(!probed){probed=true;const reachable=await storeReachableV1(settings.storeRoot,limit),seen=storeAccessSeenV1(settings.storeRoot);if(!reachable&&seen!==undefined&&seen!=="missing")throw new StoreStalledV1();}
   return await withinDeadlineV1(work,limit,signal);
  }catch(error){
   if(error instanceof StoreStalledV1){stalled=step;sink({version:1,event:"store-unreachable",path:settings.storeRoot,stage:"open",reason:`open-stalled:${step}`,message:storeAccessSeenV1(settings.storeRoot)??"stalled"});}
   throw error;
  }
 };
 await mkdir(paths.tmp,{recursive:true});
 const release=options.lock===false?async()=>{}:await acquireLock(paths,settings.originId);
 try{
  signal?.throwIfAborted();
  await rm(paths.tmp,{recursive:true,force:true});await mkdir(paths.tmp,{recursive:true});
  if(options.lock!==false){
   const reclaim=async():Promise<void>=>{await reclaimStagingV1(settings.storeRoot,{originId:settings.originId});};
   try{await store("staging",reclaim);}catch(error){if(!(error instanceof StoreStalledV1))throw error;later.push(reclaim);}
  }
  signal?.throwIfAborted();
  let tables=tablesV1(),local:Local,corrupt:string|undefined;
  try{local=await loadLocal(paths,tables,"open");}
  catch(error){if(!(error instanceof StateCorruptV1))throw error;if(["last-good","snapshot","store"].includes(process.env.SEMIO_FLEET_BOOT_SOURCE??""))throw new StateKeptV1(error.message);corrupt=error.message;tables=tablesV1();local=await loadLocal(paths,tables,"ignore");}
  if(local.log.size!==local.log.good)await truncate(paths.wal,local.log.good);
  const compacted=corrupt===undefined?compactTablesV1(tables,options.bookCompaction):undefined;
  if(local.machine!==undefined&&local.machine.originId!==settings.originId)throw Error(`This worktree belongs to origin ${local.machine.originId}, not ${settings.originId}`);
  let key=local.machine?.key??randomBytes(16).toString("hex");
  let home:HomeRecord|undefined;
  try{home=await store("home",()=>readHome(settings.storeRoot,settings.originId));}catch(error){if(!(error instanceof StoreStalledV1))throw error;}
  const torn=local.machine===undefined&&await readFile(paths.machine,"utf8").then(()=>true,()=>false);
  if(home?.key!==undefined&&home.key!==key){if(torn||corrupt!==undefined)key=home.key;else throw new OriginTakenV1(settings.originId);}
  const machine:Machine={version:1,originId:settings.originId,groupId:settings.groupId,storeRoot:settings.storeRoot,key};
  await writeJson(paths,paths.machine,machine);
  let clock=local.clock;
  try{const head=await store("head",()=>readHeadV1(settings.storeRoot,settings.originId));if(head)clock=mergeClockV1(clock,head.hlc,Number.MAX_SAFE_INTEGER-futureMilliseconds);}catch{}
  const text=await readIgnoreText(paths);
  const replica:ReplicaV1={settings,paths,book:tables.book,files:tables.files,queue:tables.queue,manifest:tables.manifest,cursors:local.cursors,folds:tables.folds,noted:new Set(),refusedPaths:{record:await readRefusedPathsV1(settings.worktree)??NO_REFUSED_PATHS_V1,dirty:false},failures:createFailuresV1({now:settings.now}),trust:createTrustTrackerV1(settings.now),beat:()=>{},key,applying:0,changed:new Set(),held:new Map(),hot:new HotSetV1(),warm:new HotSetV1(5000),dirs:tables.dirs,latency:new LatencyV1(100,600_000,3_600_000,settings.now),startedMs:settings.now(),memo:local.memo,memoDirty:new Set(),say:event=>sink({version:1,...event}),release,clock,ignore:guarded(compileIgnoreV1(text)),ignoreHash:digest(text),dirty:false,persistedAt:settings.now(),homeWritten:false,generation:local.generation,logBytes:local.log.good,activity:0,viewDirt:{paths:new Set(),overflow:false},checkpointBytes:local.checkpointBytes,joined:local.machine!==undefined};
  replica.ignore=guarded(compileIgnoreV1(text),packLocalOf(replica));
  attachEditHealthV1(replica,options.editHealth);
  attachModuleHoldV1(replica,options.moduleHold);
  await loadKeptCorruptLinesV1(join(settings.worktree,".cache","f","quarantine"));
  if(corrupt!==undefined){
   replica.say({event:"state-rebuilt",reason:corrupt.includes("missing")?"missing":"corrupt",message:corrupt});
   await rebuildFromStore(replica,sink);
  }
  if(compacted!==undefined)replica.say({event:"compacted",stage:"book",count:compacted.before-compacted.after,total:compacted.before});
  restoreHistory(replica);restoreRing(replica);
  capable.set(replica,settings.symlinks??await linksWork(paths.tmp));
  caseless.set(replica,settings.caseInsensitive??await caseIgnored(paths.tmp));
  unicode.set(replica,await normalisationIgnored(paths.tmp));
  const hot=local.memo.get("hot");
  if(hot!==undefined)for(const path of Buffer.from(hot).toString("utf8").split("\0"))if(path!=="")replica.hot.note(path,settings.now());
  requeue(replica);
  await replayOwnTail(replica,store,later);
  if(stalled!==undefined){catchUps.set(replica,[...later,async()=>{const again=await readHome(settings.storeRoot,settings.originId);if(again?.key!==undefined&&again.key!==replica.key)throw new OriginTakenV1(settings.originId);}]);}
  if(local.machine!==undefined&&corrupt===undefined&&(local.source==="takeover"||local.mixed)){
   try{const count=await takeOverRegistersV1(replica);if(count>0)replica.say({event:"repaired",count,reason:"state-takeover"});}catch{}
  }
  if(local.source==="checkpoint"&&local.recovered===undefined&&corrupt===undefined)goodCheckpoints.add(replica);
  if(corrupt!==undefined||local.source==="takeover"){await rm(paths.wal,{force:true});await checkpointReplicaV1(replica);}
  else if(local.recovered!==undefined){
   replica.say({event:"repaired",count:0,reason:"state-previous-checkpoint",message:`${local.recovered}; resumed from the previous checkpoint`});
   await settleRecoveryV1(replica);
  }
  else if(local.mixed||compacted!==undefined)await checkpointReplicaV1(replica);
  else if(local.source==="empty")await checkpointReplicaV1(replica);
  else{
   const older=Math.max(await mtimeOf(paths.takeoverState),await mtimeOf(paths.takeoverLog));
   if(older>0&&settings.now()-older>compatWindowMilliseconds){await rm(paths.takeoverState,{force:true});await rm(paths.takeoverLog,{force:true});}
  }
  settleHeap();
  const ahead=Math.ceil((replica.clock.ms-settings.now()-futureMilliseconds)/1000);
  if(ahead>0)replica.say({event:"clock-refused",reason:"own-clock-ahead",seconds:ahead});
  return replica;
 }catch(error){await release();throw error;}
}

async function rebuildFromStore(replica:ReplicaV1,sink:ReplicaSinkV1):Promise<"rebuilt"|"empty"|"failed">{
 try{
  if(!await storeReachableV1(replica.settings.storeRoot))return "failed";
  const folded=await foldInto(replica.settings.storeRoot,replica.manifest,undefined,sink,replica.settings.now,heldFoldV1(replica));
  for(const key of Object.keys(replica.cursors))delete replica.cursors[key];
  Object.assign(replica.cursors,folded.cursors);
  if(folded.hlc!==""){try{replica.clock=mergeClockV1(replica.clock,folded.hlc,replica.settings.now());}catch{}}
  const ids=replica.manifest.ids();
  for(const id of ids)enqueueId(replica,id);
  return ids.length>0?"rebuilt":"empty";
 }catch{replica.manifest.clear();return "failed";}
}

const stormThreshold=1000;

async function stormChecked(replica:ReplicaV1,found:ReplicaFoundV1,signal?:AbortSignal):Promise<boolean>{
 const {files,queue}=replica,unknown:number[]=[];
 for(let index=0;index<found.length;index++){const id=found.ids[index]!;if(!files.live(id)&&!queue.hasId(id))unknown.push(id);}
 if(unknown.length<=stormThreshold)return true;
 try{await takeOverRegistersV1(replica,signal);}
 catch(error){if(signal?.aborted)throw error;noteOnce(replica,"state-missing",{event:"state-missing",reason:"store-fold-failed"});return false;}
 const held=unknown.filter(id=>queue.hasId(id)).length;
 if(held>stormThreshold){replica.say({event:"state-missing",reason:"republish-storm",count:held});replica.say({event:"repaired",count:held,reason:"republish-storm"});}
 return true;
}

async function stateReady(replica:ReplicaV1):Promise<boolean>{
 if(!replica.joined||replica.files.size>0||replica.queue.size>0)return true;
 const outcome=await rebuildFromStore(replica,event=>{replica.say(event);});
 if(outcome==="failed"){noteOnce(replica,"state-missing",{event:"state-missing",reason:"store-fold-failed"});return false;}
 replica.noted.delete("state-missing");replica.joined=false;
 if(outcome==="rebuilt")replica.say({event:"state-rebuilt",reason:"missing"});
 return true;
}

function sparse(dirs:Int32Array):Int32Array{
 let count=0;
 for(const value of dirs)if(value!==0)count++;
 const pairs=new Int32Array(count*2);
 let at=0;
 for(let index=0;index<dirs.length;index++)if(dirs[index]!==0){pairs[at++]=index;pairs[at++]=dirs[index]!;}
 return pairs;
}

function checkpointOf(replica:ReplicaV1,generation:number):CheckpointV1{
 const {book,files,queue,manifest,folds,memo}=replica,known=replica.dirs.columns(),columns=book.columns(),rows=Math.min(files.flags.length,book.count),ids=queue.heldSnapshot(),count=ids.length,held=files.columns(rows);
 const queued={flags:new Uint8Array(count),ms:new Float64Array(count),counter:new Uint32Array(count),origin:new Uint16Array(count),bytes:new Float64Array(count),sha:new Uint8Array(count*32)},targets:[number,string][]=[];
 ids.forEach((id,row)=>{
  queued.flags[row]=manifest.flags[id]!;queued.ms[row]=manifest.ms[id]!;queued.counter[row]=manifest.counter[id]!;queued.origin[row]=manifest.origin[id]!;queued.bytes[row]=manifest.bytes[id]!;
  queued.sha.set(manifest.sha.subarray(id*32,id*32+32),row*32);
  const target=manifest.targets.get(id);
  if(target!==undefined)targets.push([id,target]);
 });
 const places=folds.columns(),last=columns.pages.length-1,part=(name:string,...bytes:Uint8Array[]):Readonly<{name:string;bytes:readonly Uint8Array[]}>=>({name,bytes});
 return {generation,paths:book.count,files:files.size,queue:count,parts:[
  part("meta",bytesOfV1(Float64Array.of(files.shared,places.used,rows,0))),part("origins",encoder.encode(book.origins.join("\n"))),part("fold",files.fold),
  part("book.starts",bytesOfV1(columns.starts)),part("book.lengths",bytesOfV1(columns.lengths)),part("book.hashes",bytesOfV1(columns.hashes)),part("book.folded",bytesOfV1(columns.folded)),
  part("book.pages",...columns.pages.slice(0,Math.max(0,last)),...(last>=0?[columns.pages[last]!.subarray(0,columns.used)]:[])),
  part("files.flags",held.flags),part("files.ms",bytesOfV1(held.ms)),part("files.counter",bytesOfV1(held.counter)),part("files.origin",bytesOfV1(held.origin)),part("files.bytes",bytesOfV1(held.bytes)),part("files.sha",held.sha),part("files.mtime",bytesOfV1(held.mtime)),part("files.seen",bytesOfV1(held.seen)),part("files.targets",targetBlob(files.targets)),
  part("queue.ids",bytesOfV1(ids)),part("queue.flags",queued.flags),part("queue.ms",bytesOfV1(queued.ms)),part("queue.counter",bytesOfV1(queued.counter)),part("queue.origin",bytesOfV1(queued.origin)),part("queue.bytes",bytesOfV1(queued.bytes)),part("queue.sha",queued.sha),part("queue.targets",targetBlob(targets)),
  part("folds.slots",bytesOfV1(places.slots)),part("folds.dirs",bytesOfV1(sparse(places.dirs))),part("folds.parents",bytesOfV1(sparse(places.parents))),
  part("dirs.mtime",bytesOfV1(known.mtime)),part("dirs.present",known.present),part("dirs.members",bytesOfV1(known.members)),
  ...[...memo].map(([name,value])=>part(`memo:${name}`,value))
 ]};
}

const goodCheckpoints=new WeakSet<ReplicaV1>();

/** 💽️ Writes a checkpoint of the whole local state now (the delta log restarts empty), after the durability barrier of the applies whose rows it holds. The checkpoint is verified before it is promoted; while the checkpoint on the disk is known good (it loaded, or this process wrote and verified it) it becomes `state.ckp.prev` and the log that extends it becomes `state.wal.prev`, so one generation of fallback with its log tail always exists (`loadLocal`). With `refresh` the new checkpoint is also copied to `state.ckp.prev` (after a recovery, when nothing good was on the disk to keep). `persist` calls it when the log has outgrown its limit; tests and tools call it directly. */
export async function checkpointReplicaV1(replica:ReplicaV1,options:Readonly<{refresh?:boolean}>={}):Promise<void>{
 await durabilityOf(replica).settle();
 keepState(replica);
 const generation=replica.generation+1,{paths}=replica,keep=goodCheckpoints.has(replica);
 await mkdir(paths.tmp,{recursive:true});
 try{replica.checkpointBytes=await writeCheckpointV1(paths.checkpoint,join(paths.tmp,token()),checkpointOf(replica,generation),keep?{keep:paths.checkpointPrevious}:{});}
 catch(error){if(!existsSync(paths.checkpoint))goodCheckpoints.delete(replica);throw error;}
 goodCheckpoints.add(replica);
 replica.generation=generation;
 if(keep)await rename(paths.wal,paths.walPrevious).catch(error=>{if((error as {code?:string}).code!=="ENOENT")throw error;});
 if(options.refresh===true){
  const copy=join(paths.tmp,token());
  await copyFile(paths.checkpoint,copy);
  const handle=await open(copy,"r+");try{await handle.sync();}finally{await handle.close();}
  await rename(copy,paths.checkpointPrevious);
  await rm(paths.walPrevious,{force:true});
 }
 await writeFile(paths.wal,"");
 await syncDirectoryV1(paths.directory);
 replica.logBytes=0;replica.memoDirty.clear();
}

/** 🛟️ After a start from the previous checkpoint: sets the corrupt or half-promoted newest checkpoint aside as `state.ckp.corrupt` (kept for the post-mortem, one copy), writes a verified checkpoint of the recovered state and makes it the previous one as well, so the next failure again finds a good fallback. */
async function settleRecoveryV1(replica:ReplicaV1):Promise<void>{
 const {paths}=replica;
 await rename(paths.checkpoint,paths.checkpointCorrupt).catch(error=>{if((error as {code?:string}).code!=="ENOENT")throw error;});
 await rm(paths.wal,{force:true});
 await checkpointReplicaV1(replica,{refresh:true});
}

async function appendLog(replica:ReplicaV1,keys:readonly number[]):Promise<void>{
 await durabilityOf(replica).settle();
 const {book,files,queue,manifest,memo}=replica;
 const records=function*():Generator<WalRecordV1>{
  for(const key of keys){
   const id=Math.floor(key/2),isFiles=key%2===0;
   yield {kind:isFiles?"files":"queue",path:book.name(id),entry:isFiles?(files.live(id)?files.entryAt(id):null):(queue.heldId(id)?manifest.entryAt(id):null)};
  }
  for(const name of replica.memoDirty)yield {kind:"memo",name,value:memo.get(name)??null};
 };
 replica.logBytes+=await appendWalV1(replica.paths.wal,replica.generation,replica.logBytes===0,payloadsV1(records()));
 replica.memoDirty.clear();
}

export async function persist(replica:ReplicaV1,force:boolean):Promise<void>{
 const limit=Math.max(walLimitBytes,replica.checkpointBytes>>3),roll=replica.logBytes>limit||replica.changed.size>checkpointChanges;
 if(!replica.dirty&&!roll)return;
 const now=replica.settings.now();
 if(!force&&now-replica.persistedAt<replica.settings.persistMilliseconds)return;
 const keys=[...replica.changed];
 replica.dirty=false;replica.persistedAt=now;replica.changed.clear();
 try{
  keepState(replica);keepHistory(replica,force);keepRing(replica,force);
  if(roll)await checkpointReplicaV1(replica);
  else if(keys.length>0||replica.memoDirty.size>0){await appendLog(replica,keys);if(replica.logBytes>limit)await checkpointReplicaV1(replica);}
 }catch(error){
  replica.dirty=true;replica.logBytes=Number.MAX_SAFE_INTEGER;
  for(const key of keys)replica.changed.add(key);
  throw error;
 }
 if(roll)settleHeap();
}

function keepState(replica:ReplicaV1):void{
 for(const [name,value] of [["clock",{ms:replica.clock.ms,counter:replica.clock.counter}],["cursors",replica.cursors]] as const){
  const bytes=Buffer.from(JSON.stringify(value)),held=replica.memo.get(name);
  if(held===undefined||Buffer.compare(held,bytes)!==0){replica.memo.set(name,bytes);replica.memoDirty.add(name);}
 }
}

/** 🧠️ Keeps a named blob (at most 18 characters of `a-z0-9.-`) with the local state: it joins the delta log on the next persist and the next checkpoint, and is back after a restart; `undefined` forgets it. */
export function rememberV1(replica:ReplicaV1,name:string,value:Uint8Array|undefined):void{
 if(!/^[a-z0-9.-]{1,18}$/u.test(name))throw Error(`Closed replica memo name required: ${name}`);
 if(value===undefined)replica.memo.delete(name);else replica.memo.set(name,value);
 replica.memoDirty.add(name);replica.dirty=true;
}

/** 🧠️ Reads a blob kept with `rememberV1`. */
export function recallV1(replica:ReplicaV1,name:string):Uint8Array|undefined{return replica.memo.get(name);}

/** 🚫️ Writes the record of refused paths to `.cache/f/refused-paths.json` when a refusal was noted since the last write; a failed write keeps it pending and never throws. */
export async function flushRefusalsV1(replica:ReplicaV1):Promise<void>{
 if(!replica.refusedPaths.dirty)return;
 replica.refusedPaths.dirty=false;
 await writeRefusedPathsV1(replica.settings.worktree,replica.refusedPaths.record).catch(()=>{replica.refusedPaths.dirty=true;});
}

/** 🔚️ Persists the clock, the pending delta of the state (appended to the log; a checkpoint is written only when the log has outgrown its limit), the cursors and the record of refused paths, then releases the daemon lock. The known directories live only in checkpoints, so with `checkpoint` set (the daemon does at every orderly end, a code reload included) a checkpoint follows and the next start finds the directory table as it was, instead of an old one whose every moved directory the sweeps would list again. */
export async function closeReplicaV1(replica:ReplicaV1,options:Readonly<{checkpoint?:boolean}>={}):Promise<void>{
 try{
  await detachEditHealthV1(replica);
  await stagedPuts.get(replica)?.clear(true);
  const hot=replica.hot.snapshot(replica.settings.now());
  if(hot.length>0||replica.memo.has("hot"))rememberV1(replica,"hot",hot.length>0?encoder.encode(hot.join("\0")):undefined);
  keepHistory(replica,true);
  await persist(replica,true);
  if(options.checkpoint===true)await checkpointReplicaV1(replica).catch(()=>{});
  await flushRefusalsV1(replica);
 }finally{await replica.release();}
}

const ignoreStamps=new WeakMap<ReplicaV1,{signature:string;at:number}>(),ignoreRevalidateMilliseconds=2000;

async function refreshIgnore(replica:ReplicaV1):Promise<boolean>{
 const info=await stat(replica.paths.gitignore).catch(()=>undefined),signature=info===undefined?"":`${info.ino}:${info.size}:${info.mtimeMs}`,known=ignoreStamps.get(replica),now=Date.now();
 if(known!==undefined&&known.signature===signature&&now-known.at<ignoreRevalidateMilliseconds)return false;
 ignoreStamps.set(replica,{signature,at:now});
 const text=await readIgnoreText(replica.paths),hash=digest(text);
 if(hash===replica.ignoreHash)return false;
 if(text===""&&replica.files.get(".gitignore")?.operation==="put")return false;
 replica.ignore=guarded(compileIgnoreV1(text),packLocalOf(replica));replica.ignoreHash=hash;
 replica.say({event:"ignore-reloaded",count:text===""?0:text.split("\n").length});
 requeue(replica);
 return true;
}

function mint(replica:ReplicaV1):string{
 const wall=replica.settings.now();
 if(replica.clock.ms>wall+futureMilliseconds)throw new ClockAheadV1(Math.ceil((replica.clock.ms-wall)/1000));
 replica.clock=tickClockV1(replica.clock,wall);replica.dirty=true;
 return formatHlcV1(replica.clock,replica.settings.originId);
}

async function ensureHome(replica:ReplicaV1):Promise<void>{
 if(replica.homeWritten)return;
 const {origins,tmp}=storePathsV1(replica.settings.storeRoot),directory=join(origins,replica.settings.originId),file=join(directory,"home.json");
 for(let attempt=0;attempt<3;attempt++){
  const existing=await readHome(replica.settings.storeRoot,replica.settings.originId);
  if(existing?.key!==undefined&&existing.key!==replica.key)throw new OriginTakenV1(replica.settings.originId);
  if(existing?.key===replica.key){replica.homeWritten=true;return;}
  await ensureStoreDirectoryV1(replica.settings.storeRoot,directory);await ensureStoreDirectoryV1(replica.settings.storeRoot,tmp);
  const temporary=join(tmp,`${replica.settings.originId}-${process.pid}-${token()}`);
  await writeFile(temporary,JSON.stringify({version:1,group:replica.settings.groupId,key:replica.key}));
  try{
   if(existing===undefined)await link(temporary,file);else await rename(temporary,file);
   replica.homeWritten=true;return;
  }catch(error){if(code(error)!=="EEXIST")throw error;}
  finally{await rm(temporary,{force:true});}
 }
 throw new OriginTakenV1(replica.settings.originId);
}

type Job=Readonly<{entry:FleetScanEntryV1;current:StateEntry|undefined}>;
type Prepared=Readonly<{job:Job;sha256?:string;bytes?:number;executable?:boolean;touch:boolean;published?:boolean}>;
const stagedHere=new WeakMap<ReplicaV1,Set<string>>(),watching=new WeakMap<ReplicaV1,number>();
/** ♻️ Tells the replica that it resumed after a gap it did not watch (the loop stalled or the host slept, the file watcher was opened anew, the store or the sync came back): a file stamp older than now then proves no write after the last sync, so the write of earlier content that the history holds is a stale copy (twin of `mark_resumed` of the Rust engine). */
export function markResumedV1(replica:ReplicaV1):void{watching.set(replica,replica.settings.now());}
const watchingSinceV1=(replica:ReplicaV1):number=>watching.get(replica)??replica.startedMs;
/** 🏃️ Whether the replica has run continuously since the register row of `current` was seen (schema `RunContinuityCase`): the row was seen during this run and after the last snapshot jump. */
const appliedRuns=new WeakMap<ReplicaV1,Map<string,number>>();
const runContinuousV1=(replica:ReplicaV1,path:string):boolean=>{const at=appliedRuns.get(replica)?.get(path);return at!==undefined&&appliedRunContinuousV1(at,watchingSinceV1(replica),jumps.get(replica)??null);};
/** 📚️ Whether bytes that `prepare` just stored were in the store before this machine stored them for the first time: `storeBlobV1` creates the blob for new work, so asking `publishedBeforeV1` after `prepare` always says yes; the blobs this replica created itself stay "new work" until it restarts, so a retried round does not turn its own unpublished work into a stale copy. */
function publishedByOthersV1(replica:ReplicaV1,sha256:string,created:boolean):boolean{
 const own=stagedHere.get(replica)??new Set<string>();
 stagedHere.set(replica,own);
 if(created){if(own.size>=8192)own.clear();own.add(sha256);return false;}
 return !own.has(sha256);
}

export const throttled=(emit:(done:number,total:number)=>void):((done:number,total:number)=>void)=>{let last=0;return (done,total)=>{const now=Date.now();if(done>=total||now-last>=250){last=now;emit(done,total);}};};

/** 🔑️ The executable bit of a path as the git index of the fleet records it (`100755` in its register): the only source a machine that cannot represent the bit consults for a file it creates; a path without an entry is not executable, and a POSIX machine sets the bit later. */
const stagedExecutable=(replica:ReplicaV1,path:string):boolean=>{
 const staged=replica.files.get(`${INDEX_PREFIX_V1}${path}`);
 return staged?.operation==="link"&&staged.target!.startsWith("100755 ");
};

async function prepare(replica:ReplicaV1,job:Job,signal?:AbortSignal,foreground=true):Promise<Prepared|undefined>{
 const {entry,current}=job;
 if(entry.kind==="link")return {job,touch:false};
 const target=absolute(replica.settings.worktree,entry.path),{storeRoot,originId}=replica.settings;
 const progress=entry.bytes>=largeBlobBytesV1?throttled((done,total)=>replica.say({event:"progress",stage:"publish-blob",path:entry.path,done,total})):undefined,alive=foreground&&entry.bytes>=largeBlobBytesV1?()=>{replica.beat();}:undefined;
 const unstable=():undefined=>{noteOnce(replica,`unstable:${entry.path}`,{event:"unstable",path:entry.path});return undefined;};
 try{
  const recorded=current?.operation==="put"?current.executable!:undefined,decide=(sha256:string):boolean=>replica.settings.modeless?(recorded??stagedExecutable(replica,entry.path)):entry.executable||(recorded===true&&current!.sha256!==sha256);
  if(current?.operation==="put"&&current.bytes===entry.bytes){
   const hashing=progress===undefined?undefined:throttled((done,total)=>replica.say({event:"progress",stage:"publish-hash",path:entry.path,done,total}));
   const hash=hashing===undefined?await hashFileV1(target):await hashFileV1(target,{signal,progress:(done,total)=>{alive?.();hashing(done,total);}});
   if(!hash.stable)return unstable();
   if(current.sha256!==hash.sha256&&tornVerdictV1(current,{bytes:hash.bytes,sha256:hash.sha256,zero:await zeroFileV1(target)})==="restore"){await restoreTornV1(replica,entry.path,current,signal);return undefined;}
   const executable=decide(hash.sha256);
   if(current.sha256===hash.sha256&&current.executable===executable)return {job,sha256:hash.sha256,bytes:hash.bytes,executable,touch:true};
   const stored=await storeBlobV1(storeRoot,originId,target,{known:{sha256:hash.sha256,bytes:hash.bytes},signal,progress,alive});
   return stored.stable?{job,sha256:hash.sha256,bytes:hash.bytes,executable,touch:false,published:publishedByOthersV1(replica,hash.sha256,stored.created)}:unstable();
  }
  const stored=await storeBlobV1(storeRoot,originId,target,{signal,progress,alive});
  return stored.stable?{job,sha256:stored.sha256,bytes:stored.bytes,executable:decide(stored.sha256),touch:false,published:publishedByOthersV1(replica,stored.sha256,stored.created)}:unstable();
 }catch(error){
  if(gone(error)||code(error)==="EISDIR")return undefined;
  if(sharing(error)){noteOnce(replica,`blocked:${entry.path}:${code(error)}`,{event:"blocked",path:entry.path,reason:code(error)});return undefined;}
  throw error;
 }
}

interface LargePublishV1 {
 prepare(job:Job,signal?:AbortSignal):Promise<Prepared|undefined>;
 retireAfter(paths?:readonly string[]):(()=>void)|undefined;
 reset():void;
}

/** 🚛 Keeps one large file in preparation while the daemon continues ordered journal turns. */
function largePublishV1(replica:ReplicaV1,signal:AbortSignal,ready:(path:string)=>void):LargePublishV1{
 type Result={prepared:Prepared|undefined;source:string|undefined;blob:string|undefined}|{error:unknown};
 type Slot={path:string;controller:AbortController;result?:Result};
 let slot:Slot|undefined;
 const {retryMilliseconds,retainedRetries}=schema.definitions.LargePublish.const;
 const retries=new Map<string,number>();
 const defer=(path:string):undefined=>{
  retries.delete(path);
  if(retries.size>=retainedRetries)retries.delete(retries.keys().next().value!);
  retries.set(path,replica.settings.now()+retryMilliseconds);
 };
 const stamp=(named:BigIntStats)=>[named.dev,named.ino,named.mode,named.nlink,named.size,named.mtimeNs,named.ctimeNs].join(":");
 const physical=async(path:string):Promise<string|undefined>=>{
  const named=await lstat(path,{bigint:true}).catch(error=>{if(!gone(error))throw error;return undefined;});
  if(named?.isFile())return stamp(named);
 };
 const freshBlob=async(item:Prepared,observed:string|undefined):Promise<boolean>=>{
  if(item.touch||item.sha256===undefined)return true;
  const path=blobPathV1(replica.settings.storeRoot,item.sha256);
  try{
   const before=await lstat(path,{bigint:true});
   if(!before.isFile()||before.size!==BigInt(item.bytes!)||stamp(before)!==observed)return false;
   const now=new Date();await utimes(path,now,now);
   const after=await lstat(path,{bigint:true});
   return after.isFile()&&after.dev===before.dev&&after.ino===before.ino&&after.size===before.size;
  }catch(error){if(gone(error)||sharing(error))return false;throw error;}
 };
 const reset=():void=>{
  if(slot===undefined)return;
  slot.controller.abort();
  if(slot.result!==undefined)slot=undefined;
 };
 return {
  reset,
  retireAfter(paths){
   const selected=slot;
   if(selected?.result===undefined||paths!==undefined&&!paths.includes(selected.path))return;
   return ()=>{if(slot===selected)slot=undefined;};
  },
  async prepare(job,turn){
   const {entry}=job;
   if(entry.kind==="link"||entry.bytes<largeBlobBytesV1)return prepare(replica,job,turn);
   turn?.throwIfAborted();
   const path=absolute(replica.settings.worktree,entry.path);
   if(slot?.result!==undefined&&slot.path===entry.path){
    const {result}=slot;slot=undefined;
    if("error" in result)throw result.error;
    const item=result.prepared;
    if(!sharedV1(entry.path,false,replica.ignore))return undefined;
    if(item===undefined||result.source===undefined)return defer(entry.path);
    if(item.job.current?.hlc!==job.current?.hlc||item.job.entry.executable!==entry.executable)return undefined;
    if(replica.settings.modeless&&job.current?.operation!=="put"&&item.executable!==stagedExecutable(replica,entry.path))return undefined;
    if(replica.queue.has(entry.path)||await ancestryOf(replica.settings.worktree,entry.path,new Set())!=="ok")return undefined;
    if(!await freshBlob(item,result.blob)||await physical(path)!==result.source)return defer(entry.path);
    turn?.throwIfAborted();
    return {...item,job};
   }
   if(slot!==undefined)return undefined;
   const retryAt=retries.get(entry.path);
   if(retryAt!==undefined&&replica.settings.now()<retryAt)return undefined;
   if(retryAt!==undefined)retries.delete(entry.path);
   const selected:Slot={path:entry.path,controller:new AbortController()};slot=selected;
   const release=followAbort(selected.controller,signal),lifetime=selected.controller.signal;
   void (async()=>{
    try{
     const source=await physical(path);
     lifetime.throwIfAborted();
     const prepared=source===undefined?undefined:await prepare(replica,job,lifetime,false);
     lifetime.throwIfAborted();
     const blob=prepared?.sha256!==undefined&&!prepared.touch?await physical(blobPathV1(replica.settings.storeRoot,prepared.sha256)):undefined;
     if(!lifetime.aborted)selected.result={prepared,source,blob};
    }catch(error){
     if(!lifetime.aborted)selected.result={error};
    }finally{
     release();
     if(lifetime.aborted){if(slot===selected)slot=undefined;}
     else ready(entry.path);
    }
   })();
   return undefined;
  },
 };
}

const parentOf=(path:string):string=>{const cut=path.lastIndexOf("/");return cut<0?"":path.slice(0,cut);};

/** 🧭️ Tells whether a proper ancestor directory of a worktree-relative path is a symbolic link (or not a directory at all): such a path is reached through the link, it is not a file of this tree. Each component is inspected with `lstat`, never followed; `verified` remembers the ancestors that were real directories. */
export async function ancestryOf(root:string,path:string,verified:Set<string>):Promise<"ok"|"symlink-in-the-way"|"parent-is-a-file">{
 for(let cut=path.indexOf("/");cut>0;cut=path.indexOf("/",cut+1)){
  const directory=path.slice(0,cut);
  if(verified.has(directory))continue;
  let info:Stats;
  try{info=await lstat(absolute(root,directory));}catch(error){if(gone(error))return "ok";throw error;}
  if(info.isSymbolicLink())return "symlink-in-the-way";
  if(!info.isDirectory())return "parent-is-a-file";
  verified.add(directory);
 }
 return "ok";
}

async function relist(replica:ReplicaV1,directory:string,queue:Set<string>,shallow:Set<string>,vanished:string[]):Promise<void>{
 const root=replica.settings.worktree,target=directory===""?root:absolute(root,directory);
 let info:Stats;
 try{
  if(directory!==""&&await ancestryOf(root,directory,new Set())==="symlink-in-the-way"){replica.dirs.delete(directory);return;}
  info=await lstat(target);
 }catch(error){
  if(!gone(error))throw error;
  replica.dirs.delete(directory);
  if(directory!==""&&!replica.files.has(directory))vanished.push(directory);
  return;
 }
 if(!info.isDirectory()){queue.add(directory);if(!replica.files.has(directory))vanished.push(directory);return;}
 if(directory!==""&&!sharedV1(directory,true,replica.ignore)){replica.dirs.delete(directory);return;}
 replica.dirs.set(directory,info.mtimeMs);shallow.add(directory);
 for(const child of await readdir(target,{withFileTypes:true})){
  const name=child.name.normalize("NFC"),next=directory===""?name:`${directory}/${name}`;
  if(!child.isDirectory())queue.add(next);
  else if(!replica.dirs.has(next))queue.add(`${next}/`);
 }
}

/** 🧺 Reuses an exact sibling listing only while that physical directory still has the same identity and stamp. */
function targetedSpellingV1(root:string,repeated:ReadonlySet<string>):(path:string)=>Promise<boolean>{
 let cached:Readonly<{directory:string;info:BigIntStats;names:ReadonlySet<string>}>|undefined;
 const namesOf=(directory:string)=>readdir(directory).catch(()=>undefined);
 const same=(a:BigIntStats,b:BigIntStats)=>a.dev===b.dev&&a.ino===b.ino&&a.mode===b.mode&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;
 const directoryAt=async(directory:string)=>{
  const info=await lstat(directory,{bigint:true}).catch(()=>undefined);
  return info?.isDirectory()?info:undefined;
 };
 return async path=>{
  const directory=dirname(absolute(root,path)),name=basename(path);
  if(!repeated.has(parentOf(path)))return (await namesOf(directory))?.includes(name)??false;
  const before=await directoryAt(directory);
  if(before===undefined)return false;
  if(before.ino===0n)return (await namesOf(directory))?.includes(name)??false;
  if(cached?.directory===directory&&same(cached.info,before))return cached.names.has(name);
  const names=await namesOf(directory),after=await directoryAt(directory);
  if(names===undefined||after===undefined)return false;
  if(!same(before,after))return (await namesOf(directory))?.includes(name)??false;
  cached={directory,info:after,names:new Set(names)};
  return cached.names.has(name);
 };
}

/** ⏱️ How long one `observe` works before it hands the rest back (3 s): the paths that were asked for first (the touched paths, the hints) are observed first, the listings of directories after them, and what the budget did not reach comes back as `deferred` for the next round, so one round never holds the loop for minutes (a round of 200,000 stats took 20 min on a loaded volume). */
export const OBSERVE_BUDGET_MILLISECONDS_V1=3000;

/** 🥇️ How many bulk `.git/objects/` entries one publish round may take: user-edited paths always go first, so one edit waits behind at most one round of the bulk class. */
export const BULK_OBJECTS_PER_ROUND_V1=256;

/** ⏱️ How long one publish round works before it hands the rest of its entries back as retry: no turn of the daemon is unbounded, the first one after a start included. */
export const ROUND_BUDGET_MILLISECONDS_V1=20_000;

/** ⏱️ How long one apply of the incoming queue works before it leaves the rest queued for the next follow: a backlog of hundreds of thousands of entries never holds the daemon's first turn, so local edits publish meanwhile. */
export const APPLY_BUDGET_MILLISECONDS_V1=15_000;

/** ⏱️ How long one apply round may spend absorbing the queued loose objects that a kept pack of this machine already holds (`absorbQueuedLooseV1`): every one of them is a state row and no I/O, so the round decides the whole backlog in seconds instead of letting it wait behind the working-tree entries. */
export const ABSORB_BUDGET_MILLISECONDS_V1=10_000;

/** 🐘️ From this size an entry is large: a put of at least 32 MiB (an IDE index below `.git`, a model) is copied from the store for minutes, and the turn waits for the slowest entry of a pool, so such entries run after everything else of a round, one at a time, and only while the apply budget lasts (`splitLargeV1`). */
export const APPLY_LARGE_BYTES_V1=33_554_432;

/** 🐘️ Splits `ids` into the small ones (in order) and the large ones: those whose `bytes` reach `threshold`. */
export function splitLargeV1(ids:readonly number[],bytes:ArrayLike<number>,threshold:number):Readonly<{small:number[];large:number[]}>{
 const small:number[]=[],large:number[]=[];
 for(const id of ids)((bytes[id]??0)>=threshold?large:small).push(id);
 return {small,large};
}

/** 🧵️ How many entries one apply round works on at once (at least the replica's own `concurrency`, except that an explicit `concurrency` of 1 applies one entry at a time): a byte-identical put costs one stat, one local read and one state row, which a local volume with a scanner in front of it answers about one and a half times as fast at 24 as at 8, and a blob that has to come from the store is bound by the store whatever the number. */
export const APPLY_CONCURRENCY_V1=24;

/** 🥇️ How many queued entries one apply looks at: worktree paths first, bulk `.git/objects/` last, so a backlog of hundreds of thousands costs one bounded slice per follow instead of a pass over all of it. */
export const APPLY_TAKE_V1=4000;

/** 🧭️ How often the daemon publishes the awaits it has open right now (`phase.json` of its origin), so a turn that does not end is named long before the stall watchdog fires. */
export const PHASE_RECORD_MILLISECONDS_V1=15_000;

/** 🔁️ How long a dead event source waits between two attempts to subscribe to the file events again (without restarting the daemon). */
export const RESUBSCRIBE_MILLISECONDS_V1=60_000;

/** 🥇️ The publish class of a path: 0 for hot worktree paths, 1 for the bulk object store. */
export const publishClassV1=(path:string):0|1=>path.startsWith(".git/objects/")?1:0;

const indexRealmBytes=encoder.encode(".cache/f/index"),objectsBytes=encoder.encode(".git/objects/"),packBytes=encoder.encode(".git/objects/pack/"),gitBytes=encoder.encode(".git/");
const sourceNames=new Set(["Cargo.toml","Cargo.lock","package.json","tsconfig.json","pyproject.toml","go.mod","build.rs"]),sourceExtensions=new Set(["rs","ts","tsx","mts","cts","mjs","cjs","js","py","toml","json","c","h","cpp","go"]);
/** 🥇️ The strict apply class of a queued path (vectors `⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json`, twin `apply_class` of the Rust follow): 0 manifests and source of the working tree and the files of `.git/objects/pack/` (a kept pack that is applied here lets the replica absorb every loose object it holds without a store read, so it comes before the objects it witnesses), 1 other working-tree paths, 2 `.git` refs and other `.git` paths, 3 the bulk `.git/objects/`. A lower class is always applied before a higher one, newest first inside a class, so a backlog of any size never delays source files. */
export function applyClassV1(path:string):0|1|2|3{
 if(path.startsWith(".git/objects/pack/"))return 0;
 if(path.startsWith(".git/objects/"))return 3;
 if(path.startsWith(".git/"))return 2;
 const name=path.slice(path.lastIndexOf("/")+1),dot=name.lastIndexOf(".");
 return sourceNames.has(name)||dot>0&&sourceExtensions.has(name.slice(dot+1))?0:1;
}

/** 🆕️ Splits the creations of one apply round into the paths this replica never applied (or applied as a delete) and the edits of known paths: the first wave lands before the second starts, so a file that imports a new file is never written before it (the `mesh.mjs` case of 2026-12-15, vectors `⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json` `waves`). Order inside a wave is unchanged. */
export function createdBeforeEditsV1(ids:readonly number[],known:(id:number)=>Readonly<{operation:string}>|undefined):Readonly<{fresh:number[];edits:number[]}>{
 const fresh:number[]=[],edits:number[]=[];
 for(const id of ids){const row=known(id);(row===undefined||row.operation!=="put"?fresh:edits).push(id);}
 return {fresh,edits};
}

/** 🥇️ The ids one apply round takes: first the files of `.git/objects/pack/` (a kept pack that is applied lets the replica absorb the loose objects it holds without a store read), then strictly by `applyClassV1`, newest manifest time first inside every class (milliseconds, then hlc counter, then path ascending), at most `limit`. `git` answers the class of a path that starts with `.git/` without building its name. */
export function applyOrderV1(items:Int32Array,name:(id:number)=>string,ms:ArrayLike<number>,counter:ArrayLike<number>,limit:number,git?:(id:number)=>0|2|3|undefined):Int32Array<ArrayBuffer>{
 const classes:number[][]=[[],[],[],[]],packs:number[]=[];
 for(const id of items){
  const hint=git?.(id),path=hint===undefined?name(id):"";
  if(hint===0||hint===undefined&&path.startsWith(packPrefix))packs.push(id);
  else classes[hint??applyClassV1(path)]!.push(id);
 }
 const newest=(left:number,right:number):number=>ms[right]!-ms[left]!||counter[right]!-counter[left]!||(name(left)<name(right)?-1:name(left)>name(right)?1:0);
 const take:number[]=packs.sort(newest).slice(0,limit);
 for(const group of classes){
  if(take.length>=limit)break;
  if(group.length>1){const names=new Map<number,string>();for(const id of group)names.set(id,name(id));group.sort((left,right)=>ms[right]!-ms[left]!||counter[right]!-counter[left]!||(names.get(left)!<names.get(right)!?-1:names.get(left)!>names.get(right)!?1:0));}
  for(let index=0;index<group.length&&take.length<limit;index++)take.push(group[index]!);
 }
 return Int32Array.from(take);
}

const OBSERVE_BACKLOG_TAKE_V1=4000,observeBacklogs=new WeakMap<ReplicaV1,Set<string>>();

/** 📚️ The paths of the listings and expansions that an observation did not reach in its budget (everything it found itself below a directory, as opposed to the paths it was asked for): they wait here, behind every path that is asked for, and fill the budget that the asked-for paths leave. */
export const observeBacklogV1=(replica:ReplicaV1):Set<string>=>{let held=observeBacklogs.get(replica);if(held===undefined){held=new Set<string>();observeBacklogs.set(replica,held);}return held;};

async function observe(replica:ReplicaV1,paths:readonly string[],flat:readonly string[]=[],budgetMilliseconds:number=OBSERVE_BUDGET_MILLISECONDS_V1):Promise<Readonly<{entries:FleetScanEntryV1[];missing:string[];expanded:ReadonlySet<string>;vanished:readonly string[];deferred:readonly string[]}>>{
 const backlog=observeBacklogV1(replica),explicit=new Set(paths),extra:string[]=[];
 for(const next of backlog){if(extra.length>=OBSERVE_BACKLOG_TAKE_V1)break;extra.push(next);}
 for(const next of extra)backlog.delete(next);
 const deadline=performance.now()+budgetMilliseconds,deferred:string[]=[];
 let handled=0;
 const entries:FleetScanEntryV1[]=[],missing:string[]=[],root=replica.settings.worktree,queue=new Set([...paths,...extra]),expanded=new Set<string>(),shallow=new Set<string>(),vanished:string[]=[],reals=new Set<string>();
 for(const directory of flat)await relist(replica,directory,queue,shallow,vanished);
 const seenParents=new Set<string>(),repeated=new Set<string>(),spelled=targetedSpellingV1(root,repeated);
 for(const path of queue)if(!path.endsWith("/")&&!asciiOnly.test(path)){const parent=parentOf(path);if(seenParents.has(parent))repeated.add(parent);else seenParents.add(parent);}
 for(const marked of queue){
  if(++handled>16&&performance.now()>deadline){if(explicit.has(marked))deferred.push(marked);else backlog.add(marked);continue;}
  const expand=marked.endsWith("/"),path=expand?marked.slice(0,-1):marked;
  if(unsafePath(path))continue;
  if(await ancestryOf(root,path,reals)==="symlink-in-the-way"){
   if(expand)continue;
   missing.push(path);replica.dirs.delete(path);
   if(!replica.files.has(path))vanished.push(path);
   continue;
  }
  const target=absolute(root,path);
  let info:Stats;
  try{info=await lstat(target);}catch(error){
   if(code(error)==="ENAMETOOLONG"){if(!expand)noteOnce(replica,`skipped:${path}`,{event:"skipped",path,reason:"too-long"});continue;}
   if(!gone(error))throw error;
   if(expand)continue;
   missing.push(path);replica.dirs.delete(path);
   if(!replica.files.has(path))vanished.push(path);
   continue;
  }
  const directory=info.isDirectory();
  if(expand&&!directory)continue;
  if(!sharedV1(path,directory,replica.ignore)){
   const nestedGit=path.split("/").includes(".git")&&!path.startsWith(".git/")&&path!==".git";
   const reason=gitPrivateV1(path)||nestedGit||replica.ignore.ignores(path,directory)?undefined:refusePathV1(path);
   if(reason!==undefined)noteOnce(replica,`refused:${path}:${reason}`,{event:"refused",path,reason});
   continue;
  }
  if(directory){
   expanded.add(path);replica.dirs.set(path,info.mtimeMs);
   const names=await readdir(target);
   if(names.length>1)repeated.add(path);
   for(const child of names){const next=`${path}/${child.normalize("NFC")}`;queue.add(next);queue.add(`${next}/`);}
   continue;
  }
  if(!asciiOnly.test(path)&&!await spelled(path)){noteOnce(replica,`refused:${path}:not-nfc`,{event:"refused",path,reason:"not-nfc"});continue;}
  const other=replica.folds.find(path);
  if(other!==undefined&&other!==path){
   if(await listed(root,other))continue;
   missing.push(other);
  }
  if(info.isSymbolicLink()){
   const link=await readlink(target);
   const unsafe=linkRefusalV1(path,link);
   if(unsafe===undefined)entries.push({path,kind:"link",bytes:info.size,mtimeMs:info.mtimeMs,executable:false,target:link});
   else noteOnce(replica,`refused:${path}:${unsafe}`,{event:"refused",path,reason:unsafe});
  }else if(info.isFile())entries.push({path,kind:"file",bytes:info.size,mtimeMs:info.mtimeMs,executable:!replica.settings.modeless&&(info.mode&0o111)!==0});
 }
 const kept=new Map<string,number>();
 if(expanded.size>0)for(const entry of entries){
  const id=replica.book.find(entry.path);
  if(id===undefined||!replica.files.live(id)||replica.files.operationAt(id)==="delete")continue;
  for(let cut=entry.path.lastIndexOf("/");cut>0;cut=entry.path.lastIndexOf("/",cut-1)){const parent=entry.path.slice(0,cut);if(expanded.has(parent))kept.set(parent,(kept.get(parent)??0)+1);}
 }
 if([...expanded].some(directory=>replica.folds.below(directory)>(kept.get(directory)??0))){
  const within=replica.book.prefixes(expanded);
  let seen=0;
  for(const id of replica.files.ids()){
   if(++seen%20000===0)await new Promise<void>(done=>{setImmediate(done);});
   if(replica.files.operationAt(id)==="delete"||replica.queue.hasId(id))continue;
   if(!replica.book.below(id,within))continue;
   const name=replica.book.name(id);
   if(!queue.has(name))missing.push(name);
  }
 }
 if(shallow.size>0){
  const kept=new Map<string,number>();
  for(const entry of entries){
   const parent=parentOf(entry.path),id=shallow.has(parent)?replica.book.find(entry.path):undefined;
   if(id!==undefined&&replica.files.live(id)&&replica.files.operationAt(id)!=="delete")kept.set(parent,(kept.get(parent)??0)+1);
  }
  const lacking=new Set([...shallow].filter(directory=>replica.folds.inside(directory)>(kept.get(directory)??0)));
  if(lacking.size>0){
   const holders=replica.book.prefixes(lacking);
   let seen=0;
   for(const id of replica.files.ids()){
    if(++seen%20000===0)await new Promise<void>(done=>{setImmediate(done);});
    if(replica.files.operationAt(id)==="delete"||replica.queue.hasId(id)||!replica.book.below(id,holders,true))continue;
    const name=replica.book.name(id);
    if(!queue.has(name))missing.push(name);
   }
  }
 }
 if(vanished.length>0){
  const lost=replica.book.prefixes(vanished);
  let seen=0;
  for(const id of replica.files.ids()){
   if(++seen%20000===0)await new Promise<void>(done=>{setImmediate(done);});
   if(replica.files.operationAt(id)!=="delete"&&replica.book.below(id,lost))missing.push(replica.book.name(id));
  }
 }
 return {entries,missing,expanded,vanished,deferred};
}

const litterSwept=new WeakSet<ReplicaV1>();

const unchangedSince=(replica:ReplicaV1,id:number,entry:FleetScanEntryV1):boolean=>{
 const {files,queue}=replica;
 if(queue.hasId(id))return true;
 const operation=files.operationAt(id);
 if(entry.kind==="link")return operation==="link"&&files.targets.get(id)===entry.target;
 return operation==="put"&&files.bytes[id]===entry.bytes&&files.mtime[id]===entry.mtimeMs&&!files.racyAt(id)&&(replica.settings.modeless||files.executableAt(id)===entry.executable);
};

/** 🚶️ Walks the shared tree once and keeps only what a publish needs: the entries that differ from the recorded state, and one bit per known path that was seen. The tree is never held as a list, so a walk of 270k files costs memory in proportion to what changed. */
export async function walkLocalV1(replica:ReplicaV1,signal?:AbortSignal):Promise<WalkV1>{
 if(!litterSwept.has(replica)){litterSwept.add(replica);await sweepLitterV1(replica.settings.worktree,signal);}
 const seen=new Bits(),changed=new ReplicaFoundV1(replica.book),universe=replica.book.count,startedMs=replica.settings.now();
 let scanned=0;
 const pace=pacer(paceEntries),{refused}=await scanSharedV1(replica.settings.worktree,replica.ignore,signal,entry=>{
  scanned++;pace();
  const id=replica.book.find(entry.path);
  if(id!==undefined){seen.mark(id);if(unchangedSince(replica,id,entry))return;}
  changed.push(entry);
 },(path,mtimeMs)=>{replica.dirs.set(path,mtimeMs);});
 return {changed,seen,universe,scanned,startedMs,refused};
}

/** 🎭️ Publishes the stage, prioritising only incremental updates whose exact loose objects can be published first. */
async function publishStage(replica:ReplicaV1,signal?:AbortSignal,prepare?:(oids:readonly string[],paths:readonly string[])=>Promise<boolean>):Promise<boolean>{
 try{return !(await publishIndexV1(indexHost(replica),signal,prepare)).waiting;}
 catch(error){if(signal?.aborted)throw error;noteOnce(replica,`error:git:${messageOf(error)}`,{event:"error",stage:"git",message:messageOf(error)});return false;}
}

const packPrefix=".git/objects/pack/",objectsPrefix=".git/objects/",midxPath=`${packPrefix}multi-pack-index`,packCompanion=/^\.git\/objects\/pack\/(.+)\.(?:idx|rev|mtimes|bitmap|promisor)$/u;

/** 📦️ Publishes the exact loose prerequisites of an incremental author stage before its registers. */
async function publishStageInputs(replica:ReplicaV1,oids:readonly string[],stagedPaths:readonly string[],signal:AbortSignal|undefined):Promise<Readonly<{ready:boolean;work?:PublishResultV1}>>{
 const {worktree,concurrency}=replica.settings;
 const pathOf=(oid:string)=>objectsPrefix+oid.slice(0,2)+"/"+oid.slice(2);
 const published=(path:string)=>replica.manifest.get(path)?.operation==="put";
 const unknown=oids.filter(oid=>!published(pathOf(oid))),loose=new Set<string>();
 await pool(unknown,concurrency,async oid=>{
  try{if((await lstat(absolute(worktree,pathOf(oid)))).isFile())loose.add(oid);}
  catch(error){if(!gone(error))throw error;}
 },signal);
 const packed=unknown.filter(oid=>!loose.has(oid));
 const heldPack=(path:string):boolean=>{
  const winner=replica.manifest.get(path),held=replica.files.get(path);
  return winner?.operation==="put"&&held?.operation==="put"&&winner.sha256===held.sha256&&winner.bytes===held.bytes;
 };
 const exact=packed.length===0?undefined:await prepareStagePackedObjectsV1(worktree,packed,heldPack,signal);
 for(const oid of exact?.loose??[])loose.add(oid);
 const covered=new Set(exact?.covered),paths=unknown.filter(oid=>loose.has(oid)).map(pathOf);
 const work=await publishOnceV1(replica,signal,[...paths,...stagedPaths]);
 return {ready:unknown.every(oid=>covered.has(oid)||published(pathOf(oid))),work};
}

/** ⚡️ Attempts author-stage publication using only its incremental dependencies. */
async function publishPriorityStage(replica:ReplicaV1,signal?:AbortSignal):Promise<Readonly<{settled:boolean;attempted:boolean;work?:PublishResultV1}>>{
 if(replica.settings.modeless||!indexHost(replica).server)return {settled:false,attempted:false};
 let attempted=false,work:PublishResultV1|undefined;
 const settled=await publishStage(replica,signal,async(oids,stagedPaths)=>{
  attempted=true;
  const result=await publishStageInputs(replica,oids,stagedPaths,signal);
  work=result.work;
  return result.ready;
 });
 return {settled,attempted,...work===undefined?{}:{work}};
}

/** 📦️ The shared pack files (`*.pack`) that lie in `.git/objects/pack` but that this replica has not published as a put: their index, reverse index and multi-pack-index must not reach the fleet before them, and no object file that an earlier pack held may be deleted for the fleet while one is missing, or a machine that applies the deletes first is left without the objects (the repack incident of 2026-11-14). */
async function unpublishedPacks(replica:ReplicaV1):Promise<string[]>{
 const names=await readdir(absolute(replica.settings.worktree,packPrefix.slice(0,-1))).catch(()=>[] as string[]);
 return names.filter(name=>name.endsWith(".pack")).map(name=>`${packPrefix}${name}`).filter(path=>sharedV1(path,false,replica.ignore)&&replica.files.get(path)?.operation!=="put");
}

/** 🔏️ What a complete walk says about the manifest: each path the manifest holds and the tree lacks, and each file that differs, is judged by `driftVerdictV1` (live edits, git and cache churn and the missing member of a case pair are no drift); only real drift loses the trust, and the first paths of it are named in a `sweep-drift` error event; a walk without drift verifies the manifest. */
export function trustWalkV1(replica:ReplicaV1,startedMs:number,found:ReplicaFoundV1,missing:readonly string[]):void{
 const twin=manifestCaseTwinV1(replica),drifted:string[]=[];
 for(const path of missing)if(!replica.ignore.ignores(path,false)&&driftVerdictV1(path,null,replica.hot.has(path),twin(path))==="drift")drifted.push(path);
 for(let index=0;index<found.length;index++){
  const name=replica.book.name(found.ids[index]!);
  if(driftVerdictV1(name,startedMs-found.mtime[index]!,replica.hot.has(name),twin(name))==="drift")drifted.push(name);
 }
 if(drifted.length>0){noteDriftV1(replica,drifted);replica.trust.lost("sweep-drift");}else{drifts.delete(replica);replica.trust.verified("walk",startedMs);}
}

/** 🔏️ Whether a file the file sweep found different is drift: judged by `driftVerdictV1`, so it is not when the hot set knows it, it is younger than the drift grace, it lies outside the shared source or it has a case twin. */
export function sweptDriftV1(replica:ReplicaV1,name:string,startedMs:number,found:StatResultV1,twin:(path:string)=>boolean=manifestCaseTwinV1(replica)):boolean{
 const drift=driftVerdictV1(name,isStatsV1(found)?startedMs-found.mtimeMs:null,replica.hot.has(name),twin(name))==="drift";
 if(drift)noteDriftV1(replica,[name]);
 return drift;
}

/** 🔠️ Whether the manifest holds a second path that differs from `path` only by case (the guard's folded index of the live manifest paths is built when the first path asks). One twin serves a whole pass: a pass that makes a new twin per changed file rebuilds the index of every path of the register for each of them, which blocked the loop of a replica with a register of 337k paths and a few hundred changed files for 481 s (g1-server-1051). */
export function manifestCaseTwinV1(replica:ReplicaV1):(path:string)=>boolean{
 let count:Map<string,number>|undefined;
 return path=>{
  if(count===undefined){count=new Map();for(const id of replica.files.ids()){if(replica.files.operationAt(id)==="delete")continue;const key=foldPathV1(replica.book.name(id));count.set(key,(count.get(key)??0)+1);}}
  return (count.get(foldPathV1(path))??0)>1;
 };
}

const drifts=new WeakMap<ReplicaV1,Readonly<{sinceMs:number;paths:Set<string>}>>();

/** 🧭️ The finding of the drift the sweeps judged real: the first paths (at most 8) kept since the first one, in both languages, until a sweep finds none; `undefined` while there is none. It makes the loss of trust named in the health record, not only in the short list of recent errors. */
export function driftFindingsV1(replica:ReplicaV1):readonly HealthFindingV1[]{
 const seen=drifts.get(replica);
 if(seen===undefined||seen.paths.size===0)return [];
 const sample=[...seen.paths].slice(0,8),origin=replica.settings.originId;
 return [{version:1,kind:"sweep-drift",origin,reason:"drift",count:seen.paths.size,sinceMs:seen.sinceMs,sample,en:`${seen.paths.size} source paths differ between the manifest and the tree without a live edit: ${sample.join(", ")}. Publish, restore or retire them.`,de:`${seen.paths.size} Quellpfade weichen zwischen Manifest und Baum ab, ohne dass jemand daran arbeitet: ${sample.join(", ")}. Veröffentlichen, wiederherstellen oder ausmustern.`}];
}

/** 📣️ Names the first paths a sweep judged real drift, once per path, as a failure and an event, so the loss of trust is explainable from `replica-errors.json` and the health record. */
function noteDriftV1(replica:ReplicaV1,paths:readonly string[]):void{
 {const seen=drifts.get(replica)??{sinceMs:replica.settings.now(),paths:new Set<string>()};drifts.set(replica,seen);for(const path of paths)if(seen.paths.size<64)seen.paths.add(path);}
 for(const path of paths.slice(0,4))if(!replica.noted.has(`sweep-drift:${path}`))noteOnce(replica,`sweep-drift:${path}`,{event:"error",path,reason:"sweep-drift",message:`sweep-drift ${path}`});
}

const catchUpMillisecondsV1=1000;

/** 🧭️ A pass of the file tier: the known files newest recorded time first (`order`), the times as they were when the pass began (`times`), the position to go on from (`index`, behind the files an earlier run of the same pass covered) and when the pass began. */
export type FileScanV1=Readonly<{order:Int32Array;times:Float64Array;index:number;startedMs:number}>;

/** ▶️ Starts the pass of the file tier, or resumes the one a restart cut: the cursor kept under `scan-file` (a pass younger than `scanMaxAgeMilliseconds`) puts the pass behind the files it covered, so a restart that comes before the pass ends loses no progress. */
export function beginFileScanV1(replica:ReplicaV1,now:number):FileScanV1{
 const times=replica.files.mtime,order=recencyOrderV1(replica.files.ids(),id=>times[id]!),kept=decodeScanCursorV1(Buffer.from(recallV1(replica,"scan-file")??new Uint8Array(0)).toString("utf8")),index=scanResumeV1(order,id=>times[id]!,kept,now,scanMaxAgeMilliseconds);
 return {order,times:times.slice(),index,startedMs:index>0&&kept!==undefined?kept.startedMs:now};
}

/** 📌️ Keeps the position of a pass of the file tier (`index` files covered) for the next start; the end of the pass forgets it. */
export function keepFileScanV1(replica:ReplicaV1,scan:FileScanV1,index:number):void{
 if(index>=scan.order.length||index<=0){rememberV1(replica,"scan-file",undefined);return;}
 const last=scan.order[index-1]!;
 rememberV1(replica,"scan-file",encoder.encode(encodeScanCursorV1({version:1,startedMs:scan.startedMs,mtimeMs:scan.times[last]!,id:last})));
}

/** ▶️ Resumes the directory pass after `replica.dirs.begin()` where a restart cut it (the directory before the kept position must still be the kept one); returns when the pass began. */
export function beginDirectoryScanV1(replica:ReplicaV1,now:number):number{
 try{
  const value=JSON.parse(Buffer.from(recallV1(replica,"scan-dirs")??new Uint8Array(0)).toString("utf8")) as Record<string,unknown>;
  if(typeof value.startedMs==="number"&&now>=value.startedMs&&now-value.startedMs<=scanMaxAgeMilliseconds&&Number.isInteger(value.position)&&Number.isInteger(value.lastId)&&replica.dirs.resume(value.position as number,value.lastId as number))return value.startedMs;
 }catch{}
 return now;
}

/** 📌️ Keeps the position of the directory pass for the next start (`done`: the pass ended). */
export function keepDirectoryScanV1(replica:ReplicaV1,startedMs:number,done:boolean):void{
 rememberV1(replica,"scan-dirs",done?undefined:encoder.encode(JSON.stringify({startedMs,...replica.dirs.position()})));
}

/** 🕐️ How many daemon turns a full walk yields to the edits the watcher already reported: a local edit never waits for a walk of the whole tree, and the walk still runs after this many turns. */
export const fullDeferralsMaximumV1=3;

/** 🕐️ Decides one daemon turn: a due full walk runs unless edits the watcher reported wait and the walk already yielded fewer than `fullDeferralsMaximumV1` turns; returns the new count of yielded turns. */
export function walkYieldV1(due:boolean,touched:number,deferrals:number):Readonly<{run:boolean;deferrals:number}>{
 if(!due)return {run:false,deferrals};
 if(touched>0&&deferrals<fullDeferralsMaximumV1)return {run:false,deferrals:deferrals+1};
 return {run:true,deferrals:0};
}

/** 🧱️ The fence before an edit or a delete is published. Events of the other origins that are not read yet and are younger than `concurrentEditMillisecondsV1` are ordinary propagation and never hold an edit. When the oldest unread event is older, this replica has a lagging view (offline, stopped, or a backlog larger than one pass): the fence reads one segment of every lagging origin without applying it, names the paths those events touch, and lets an edit wait only when its own path is among them; every other edit publishes at once, whatever the backlog, because the apply never replaces a local edit that differs from the state it knows (it merges or keeps it and publishes it on top). While an edit waits the fence applies what it can for one second per round. `level` tells whether the replica is level with the origins afterwards. */
export type CatchUpV1=Readonly<{level:boolean;touched:ReadonlySet<string>;truncated:boolean}>;
export const catchUpProbeEventsV1=5000;
async function catchUpV1(replica:ReplicaV1,signal?:AbortSignal):Promise<CatchUpV1>{
 const {originId,storeRoot,concurrentEditMilliseconds,catchUpProbeEvents,catchUpMilliseconds}=replica.settings,origins=(await originsOf(replica)).filter(origin=>origin!==originId),heads=await followHeads(replica,origins,signal),started=replica.settings.now();
 const lagging=()=>origins.filter(origin=>{const head=heads.get(origin);return head!==undefined&&!replica.held.has(origin)&&behind(replica.cursors[origin],head);});
 const waiting=lagging(),touched=new Set<string>();
 if(waiting.length===0)return {level:true,touched,truncated:false};
 let stale=false,truncated=false;
 for(const origin of waiting){
  const read=await readEventSpansV1(storeRoot,origin,replica.cursors[origin],1,heads.get(origin),catchUpProbeEvents).catch(()=>undefined);
  if(read===undefined||read.events.length===0)continue;
  if(read.events.length>=catchUpProbeEvents)truncated=true;
  if(started-parseHlcV1(read.events[0]!.hlc).ms>concurrentEditMilliseconds)stale=true;
  for(const event of read.events)touched.add(event.path);
 }
 if(!stale)return {level:true,touched:new Set(),truncated:false};
 while(replica.settings.now()-started<catchUpMilliseconds){
  const slice=await ingestFollowSlice(replica,origins,heads,signal);
  if(!slice.more||replica.queue.has(".gitignore"))break;
 }
 const level=lagging().length===0;
 if(truncated&&!level)noteOnce(replica,"fence-open",{event:"fence-open",count:catchUpProbeEvents});
 return {level:level||truncated,touched,truncated};
}

/** 🧹️ Reconciles a stale leftover with the fleet: a file the fleet deleted that sits there again untouched since the delete and with exactly the bytes the path held before (a restored backup, an extracted archive, a replica that lost its state) is not an edit and never a put; its bytes go to `lost/<hlc of the delete>/<path>` and it leaves the tree, so a view that missed the delete converges instead of resurrecting the path for every machine. Other content, or a write after the delete, stays an ordinary put. True when the file was removed. */
/** 📚️ Whether the fleet has published exactly these bytes before (a blob of that hash is in the store). A file that is older than its base is a stale copy only then: the bytes of a copy that a machine kept or wrote back are an earlier content of the fleet, while bytes that nobody ever published are new work, however old the file is. The mtime of a file against the hlc of its base proves nothing when the base is a republish of old content with a new hlc (the server's republish storm of 2026-12-11 05:42 replaced the overlay lanes of the FEM agents, written the evening before, by the content they had replaced). */
export function publishedBeforeV1(replica:ReplicaV1,sha256:string):boolean{
 return existsSync(blobPathV1(replica.settings.storeRoot,sha256));
}

/** 🚧️ Whether a queued path keeps its local file out of the publish (twin of the first guard of `Replica::publish_paths` in the Rust engine): a put without a base on a path whose published head this machine has not applied yet was written without having seen the head, so it waits for the apply and is then an ordinary local edit on it (identical content is dropped, other content publishes with the applied head as its base). `.git/` and `.cache/f/` paths are exempt (git and the replica merge those themselves) and keep the stale-copy check: an untracked copy older than the queued head waits, any other publishes on top.
 * @see ../⚙️engine/🧪️tests/🧫️fixtures/🧬️lineage.json */
function queuedHoldsV1(replica:ReplicaV1,entry:Readonly<{path:string;mtimeMs:number}>):boolean{
 if(replica.files.get(entry.path)!==undefined)return true;
 const head=replica.manifest.get(entry.path);
 if(head===undefined||head.operation==="delete")return true;
 if(!entry.path.startsWith(".git/")&&!entry.path.startsWith(".cache/f/"))return true;
 return staleBaseVerdictV1(parseHlcV1(head.hlc).ms,entry.mtimeMs,STALE_BASE_POLICY_V1.slackSeconds,STALE_BASE_POLICY_V1.floorMilliseconds)==="stale";
}

/** 🕳️ Asks the journal about the puts of one slice that carry no register row (`blindOutcomesV1`): the ones whose bytes other writers already published, and every one of them once the round holds `journalLookupMinimum` of them (a replica that lost its register walks its whole tree). Nothing is asked for a slice of ordinary edits. */
async function blindLookupV1(replica:ReplicaV1,slice:readonly Job[],prepared:readonly (Prepared|undefined)[],signal?:AbortSignal):Promise<ReadonlyMap<string,BlindOutcomeV1>>{
 const blind:{path:string;sha256:string;base:string|null;executable:boolean|null;published:boolean}[]=[];
 for(const [index,item] of prepared.entries()){
  const {entry,current}=slice[index]!;
  if(item===undefined||item.touch||item.sha256===undefined||entry.kind==="link"||entry.path.startsWith(".git/")||sealed(entry.path))continue;
  const base=current?.operation==="put"&&current.unverified!==true?current.sha256!:null;
  if(base===null)blind.push({path:entry.path,sha256:item.sha256,base,executable:replica.settings.modeless?null:item.executable??null,published:item.published===true});
 }
 const asked=blind.length>=BLIND_PUT_POLICY_V1.journalLookupMinimum?blind:blind.filter(item=>item.published);
 return blindOutcomesV1(replica.settings.storeRoot,asked,signal);
}

/** 🕰️ For every local write that the stale-base rule would call stale by the hlc of its register row, the moment the base content began (`contentFirstSeenAtV1`): a republish of unchanged content gives the row a younger hlc but the content is as old as its first event, and an edit written after that moment is an edit whatever the stamp of the republish says. Asks the journal only when the rule is about to fire. */
async function contentFirstSeenLookupV1(replica:ReplicaV1,slice:readonly Job[],prepared:readonly (Prepared|undefined)[],signal?:AbortSignal):Promise<ReadonlyMap<string,string|null>>{
 const asked:{path:string;sha256:string}[]=[];
 for(const [index,item] of prepared.entries()){
  const {entry,current}=slice[index]!;
  if(item===undefined||item.touch||item.sha256===undefined||entry.kind==="link"||entry.path.startsWith(".git/")||sealed(entry.path))continue;
  if(current?.operation!=="put"||current.sha256===item.sha256)continue;
  if(current.unverified===true){if(entry.mtimeMs<parseHlcV1(current.hlc).ms)asked.push({path:entry.path,sha256:current.sha256!});continue;}
  if(staleBaseVerdictV1(parseHlcV1(current.hlc).ms,entry.mtimeMs,STALE_BASE_POLICY_V1.slackSeconds,STALE_BASE_POLICY_V1.floorMilliseconds)==="stale")asked.push({path:entry.path,sha256:current.sha256!});
 }
 return contentFirstSeenAtV1(replica.settings.storeRoot,asked,signal);
}

/** 🛡️ The head of every path of one slice that publishes without a base: the manifest head, or the newest row of the journal of the store when the manifest does not know the path yet (the invariant looks at the register and at the store); `deleted` is the content the delete removed when the head is a delete.
 * @see ../🎣️tiers/🧬️schema/🔣️.json `PutBaseCase` */
type StoreHeadV1=Readonly<{hlc:string;sha256:string|null;deleted:string|null;entry?:FleetManifestEntryV1}>;
async function headLookupV1(replica:ReplicaV1,slice:readonly Job[],prepared:readonly (Prepared|undefined)[],signal?:AbortSignal):Promise<ReadonlyMap<string,StoreHeadV1>>{
 const wanted:string[]=[],contents=new Map<string,string>();
 for(const [index,item] of prepared.entries()){
  const {entry,current}=slice[index]!,head=replica.manifest.get(entry.path);
  if(item===undefined||item.touch||item.sha256===undefined||entry.kind==="link"||entry.path.startsWith(".git/")||entry.path.startsWith(".cache/f/")||sealed(entry.path))continue;
  if(current?.operation==="put"&&current.unverified!==true)continue;
  if(head===undefined||head.operation==="delete"){wanted.push(entry.path);contents.set(entry.path,item.sha256);}
 }
 const heads=new Map<string,StoreHeadV1>();
 if(wanted.length===0)return heads;
 const journals=await pathJournalsV1(replica.settings.storeRoot,wanted,signal);
 for(const path of wanted){
  const rows=journals.get(path);if(rows===undefined||rows.length===0)continue;
  const newest=rows[rows.length-1]!;
  let full:FleetManifestEntryV1|undefined;
  if(newest[1]!==null&&replica.manifest.get(path)===undefined){
   const found=(await blindOutcomesV1(replica.settings.storeRoot,[{path,sha256:contents.get(path)!,base:null,executable:null}],signal)).get(path)?.head;
   if(found!==null&&found!==undefined)full={hlc:found.hlc,operation:"put",sha256:found.sha256,bytes:found.bytes,executable:found.executable};
  }
  heads.set(path,{hlc:newest[0],sha256:newest[1],deleted:newest[1]===null?newest[2]:null,...(full===undefined?{}:{entry:full})});
 }
 return heads;
}

/** 🗑️ Holds a file that goes over a delete head this replica never saw (or that is older than the delete): the bytes are kept under `lost/`, verified and recorded in the conflict ledger with the delete as winner, then the file is removed, so a put never silently resurrects a deleted path. */
export async function holdOverDeleteV1(replica:ReplicaV1,path:string,sha256:string,head:FleetManifestEntryV1,decided:Readonly<{mtimeMs:number;bytes:number}>):Promise<"held"|"changed"|"kept-failed">{
 const target=absolute(replica.settings.worktree,path);
 const here=await lstat(target).catch(()=>undefined);
 if(here===undefined||!here.isFile()||here.mtimeMs!==decided.mtimeMs||here.size!==decided.bytes)return "changed";
 const copy=lostCopyV1(replica.paths.lost,head.hlc,path);
 try{
  await recordConflictStoredV1({directory:replica.paths.directory,storeRoot:replica.settings.storeRoot,originId:replica.settings.originId,now:replica.settings.now},{path,loserOrigin:replica.settings.originId,loserSha256:sha256,loserBytes:decided.bytes,winnerOrigin:parseHlcV1(head.hlc).originId,winnerHlc:head.hlc,winnerOperation:"delete",winnerSha256:null,baseSha256:null,reason:"stale-file",losing:{file:target}});
  await keepLost(replica,path,target,here,head.hlc);
  if((await hashFileV1(copy)).sha256!==sha256)throw Error("the copy under lost/ differs from the file");
 }catch(error){
  noteOnce(replica,`blocked:${path}:held-copy`,{event:"blocked",path,reason:"held-copy",message:`${path}: the bytes could not be kept and recorded (${messageOf(error)}), nothing is replaced and nothing is published / ${path}: die Bytes konnten nicht gesichert und festgehalten werden (${messageOf(error)}), nichts wird ersetzt und nichts veröffentlicht`});
  return "kept-failed";
 }
 const again=await lstat(target).catch(()=>undefined);
 if(again===undefined||again.mtimeMs!==decided.mtimeMs||again.size!==decided.bytes)return "changed";
 await unlink(target).catch(()=>undefined);
 setFile(replica,path,{hlc:head.hlc,operation:"delete",mtimeMs:0,unverified:true as const});
 return "held";
}

/** 🌪️ The paths of one slice that are held as part of a burst (schema `KeptBurstCase`, `keptBurstV1`): every write after the apply that brings known older content, judged by the modification times: kept edits over a newer head (value `null`) and plain edits over an applied head (value: the head the file is set back to). A burst is held as one conflict for its author unless every file in it is a re-apply of the writer's own last published content (`KeptClashPolicy.reapplyMode`); a single file or files further apart still win as undos.
 * @see ../🎣️tiers/🧬️schema/🔣️.json `KeptBurstCase` */
async function burstLookupV1(replica:ReplicaV1,slice:readonly Job[],prepared:readonly (Prepared|undefined)[],signal?:AbortSignal):Promise<ReadonlyMap<string,FleetManifestEntryV1|null>>{
 const pre:{path:string;mtimeMs:number;sha256:string;applied:string;plain:FleetManifestEntryV1|null}[]=[];
 for(const [index,item] of prepared.entries()){
  const {entry,current}=slice[index]!,head=replica.manifest.get(entry.path);
  if(item===undefined||item.touch||item.sha256===undefined||entry.kind==="link"||entry.path.startsWith(".git/")||entry.path.startsWith(".cache/f/")||sealed(entry.path))continue;
  if(current?.operation!=="put"||head?.operation!=="put"||shortSha(item.sha256)===shortSha(head.sha256))continue;
  if(current.unverified===true){
   if(current.hlc!==head.hlc||parseHlcV1(head.hlc).originId===replica.settings.originId)continue;
   const mark=keptBaseV1(replica,entry.path,entry.mtimeMs);
   if(mark===undefined||mark.base===null||shortSha(mark.base)===shortSha(item.sha256))continue;
   pre.push({path:entry.path,mtimeMs:entry.mtimeMs,sha256:item.sha256,applied:mark.base,plain:null});
  }else{
   if(current.hlc!==head.hlc||shortSha(current.sha256)!==shortSha(head.sha256))continue;
   pre.push({path:entry.path,mtimeMs:entry.mtimeMs,sha256:item.sha256,applied:head.sha256!,plain:head});
  }
 }
 if(pre.length===0)return new Map();
 const journals=await pathJournalsV1(replica.settings.storeRoot,pre.map(row=>row.path),signal);
 const found=pre.filter(row=>{
  const rows=journals.get(row.path)??[],chain:string[]=[];
  for(const [,sha] of rows)if(sha!==null&&!chain.includes(sha))chain.push(sha);
  const one=chain.indexOf(row.sha256.slice(0,16)),two=chain.indexOf(row.applied.slice(0,16));
  const byJournal=one>=0&&(two<0||one<two);
  return byJournal||contentStandingV1(replica,row.path,row.sha256,row.applied,replacedByHeadV1(replica,row.path,row.sha256))==="behind";
 });
 const flags=keptBurstV1(found.map(row=>row.mtimeMs),found.map(row=>keptReapplyV1((journals.get(row.path)??[]).map(([hlc,sha])=>({hlc,sha256:sha})),replica.settings.originId,row.sha256.slice(0,16))),undefined,undefined,found.map(row=>row.plain!==null&&parseHlcV1(row.plain.hlc).originId===replica.settings.originId));
 return new Map(found.flatMap((row,at)=>flags[at]===true?[[row.path,row.plain] as const]:[]));
}

/** 🧱️ Holds a local file that was saved before the head of another origin began and that this replica never applied (`keptEditVerdictV1`): the bytes are copied to `lost/` and the copy is verified against the hash of the decision, only then the head replaces the file (queued like `staleBaseActOn`). A file that changed again after the decision (stamp or size) is not replaced and is judged again by the next round (`changed`); a copy that cannot be kept replaces nothing (`kept-failed`, reported as blocked). The conflict is reported in English and German with the path, both versions and where the bytes are.
 * @see ../🎣️tiers/🧬️schema/🔣️.json `KeptEditCase` */
export async function holdKeptEditV1(replica:ReplicaV1,path:string,sha256:string,head:FleetManifestEntryV1,decided:Readonly<{mtimeMs:number;bytes:number}>,kind:"before-head"|"replay"|"clash"="before-head"):Promise<"replaced"|"changed"|"kept-failed">{
 const target=absolute(replica.settings.worktree,path),same=(info:Stats|undefined):boolean=>info!==undefined&&info.isFile()&&info.mtimeMs===decided.mtimeMs&&info.size===decided.bytes;
 const here=await lstat(target).catch(()=>undefined);
 if(!same(here))return "changed";
 const copy=lostCopyV1(replica.paths.lost,head.hlc,path);
 try{
  await keepLost(replica,path,target,here!,head.hlc);
  if((await hashFileV1(copy)).sha256!==sha256)throw Error("the copy under lost/ differs from the file");
 }catch(error){
  noteOnce(replica,`blocked:${path}:held-copy`,{event:"blocked",path,reason:"held-copy",message:`${path}: the bytes could not be kept under lost/ (${messageOf(error)}), nothing is replaced and nothing is published / ${path}: die Bytes konnten nicht unter lost/ gesichert werden (${messageOf(error)}), nichts wird ersetzt und nichts veröffentlicht`});
  return "kept-failed";
 }
 if(!same(await lstat(target).catch(()=>undefined)))return "changed";
 const restores=echoRestores.get(replica)??new Set<string>();
 echoRestores.set(replica,restores);restores.add(path);
 const id=replica.book.find(path);
 if(id!==undefined)enqueueId(replica,id);
 const mine=shortSha(sha256)!.slice(0,12),theirs=shortSha(head.sha256)!.slice(0,12),where=lostEventPathV1(head.hlc,path);
 if(kind==="clash")return "replaced";
 noteOnce(replica,`held-back:${path}:${mine}:${decided.mtimeMs}`,{event:"held-back",path,reason:kind==="replay"?"publish-base-replay":"publish-base-before-head",hlc:head.hlc,loser:sha256,winner:head.sha256,lost:where,message:kind==="replay"?`${path}: ${mine} replays a version of the committed history over the head ${theirs} of another origin; it is not published, the bytes are kept under ${where} and the head replaces the file (conflict) / ${path}: ${mine} spielt einen Stand der festgeschriebenen Geschichte über den Stand ${theirs} eines anderen Ursprungs ein; er wird nicht veröffentlicht, die Bytes liegen unter ${where} und der Stand ersetzt die Datei (Konflikt)`:`${path}: ${mine} was saved before the head ${theirs} of another origin began and is no edit on it; it is not published, the bytes are kept under ${where} and the head replaces the file (conflict) / ${path}: ${mine} wurde gespeichert, bevor der Stand ${theirs} eines anderen Ursprungs begann, und ist keine Änderung darauf; sie wird nicht veröffentlicht, die Bytes liegen unter ${where} und der Stand ersetzt die Datei (Konflikt)`});
 return "replaced";
}

type ReplayV1=Readonly<{verdict:"replay"|"retry";head:FleetManifestEntryV1|null;later?:true;undecided?:true}>;
type ReplayCandidateV1=Readonly<{path:string;sha256:string;file:string;head:FleetManifestEntryV1|undefined}>;

/** ⏳️ The paths of a replica the committed history could not decide about, with the time of their next question (`HistoryRetryPolicy`). */
const historyRetries=new WeakMap<ReplicaV1,Map<string,HistoryRetryV1>>();

/** 📣️ States the files that wait for an unreadable history as one finding once their questions failed often enough, and ends it when none is left; a file that is gone waits for nothing. */
async function reportHistoryV1(replica:ReplicaV1,retries:Map<string,HistoryRetryV1>):Promise<void>{
 const stuck:string[]=[];
 for(const [path,row] of retries)if(historyReportedV1(row)){if(await lstat(absolute(replica.settings.worktree,path)).catch(()=>undefined)===undefined)retries.delete(path);else stuck.push(path);}
 if(stuck.length===0){if(replica.noted.has("history-unreadable"))resolved(replica,"history-unreadable");return;}
 const first=stuck.sort()[0]!,{attempts}=retries.get(first)!;
 noteOnce(replica,"history-unreadable",{event:"blocked",reason:"history-unreadable",count:stuck.length,message:`${stuck.length} files are not published because the committed history of git cannot be read here (first ${first}, asked ${attempts} times): git objects are missing or git is too slow; the question is repeated with growing pauses / ${stuck.length} Dateien werden nicht veröffentlicht, weil die festgeschriebene Geschichte von git hier nicht lesbar ist (zuerst ${first}, ${attempts}-mal gefragt): git-Objekte fehlen oder git ist zu langsam; die Frage wird in wachsenden Abständen wiederholt`});
}

/** 🪞️ Whether the newest journal event of a path, a put or a delete, is this origin's own. */
function newestIsOwnV1(replica:ReplicaV1,rows:readonly (readonly [string,string|null,string|null])[]):boolean{
 let newest:string|undefined;
 for(const [hlc] of rows)if(newest===undefined||hlc>newest)newest=hlc;
 return newest!==undefined&&parseHlcV1(newest).originId===replica.settings.originId;
}

/** 🧱️ The newest journal put of a path when it is another origin's and holds other content than `sha256`: the head a put without a base would overwrite. */
function foreignHeadV1<Head extends Readonly<{hlc:string;sha256:string}>>(replica:ReplicaV1,sha256:string,head:Head|null|undefined):Head|undefined{
 return head!==null&&head!==undefined&&shortSha(head.sha256)!==shortSha(sha256)&&parseHlcV1(head.hlc).originId!==replica.settings.originId?head:undefined;
}

/** 🧬️ Asks committed git history (`committedPathsV1` for the paths no manifest head names: a path no commit ever touched cannot replay a committed version and publishes, and where that history cannot be read a path without a journal head of another origin publishes too, since there is nothing to overwrite; then `committedBlobsV1`, one batch per round, a time limit, cancellable, optional locks off) about the puts of one slice that have no base and replace a different head of another origin (`replayVerdictV1`): a path whose manifest knows no head is asked first by git and only when git holds the bytes by the journal (`blindOutcomesV1`), which holds the path when it cannot be read. A git error or timeout answers `retry`; a round checks at most `replayMaximumPaths` such puts and holds the rest for later rounds (reported once with the count), never publishing them unchecked; a replica without `.git` and bytes git does not know publish as today. */
async function replayLookupV1(replica:ReplicaV1,slice:readonly Job[],prepared:readonly (Prepared|undefined)[],signal?:AbortSignal):Promise<ReadonlyMap<string,ReplayV1>>{
 const candidates:ReplayCandidateV1[]=[];
 for(const [index,item] of prepared.entries()){
  const {entry,current}=slice[index]!;
  if(item===undefined||item.touch||item.sha256===undefined||entry.kind==="link"||entry.path.startsWith(".git/")||sealed(entry.path))continue;
  if(current?.operation==="put"&&current.unverified!==true)continue;
  const head=replica.manifest.get(entry.path);
  if(current?.operation==="put"&&current.unverified===true&&head?.operation==="put"&&current.hlc===head.hlc&&keptBaseV1(replica,entry.path,entry.mtimeMs)?.base!==undefined&&keptBaseV1(replica,entry.path,entry.mtimeMs)?.base!==null)continue;
  if(head?.operation==="put"){
   if(shortSha(head.sha256)===shortSha(item.sha256)||parseHlcV1(head.hlc).originId===replica.settings.originId)continue;
   candidates.push({path:entry.path,sha256:item.sha256,file:absolute(replica.settings.worktree,entry.path),head});
  }else if(head?.operation!=="delete")candidates.push({path:entry.path,sha256:item.sha256,file:absolute(replica.settings.worktree,entry.path),head:undefined});
 }
 const retries=historyRetries.get(replica)??new Map<string,HistoryRetryV1>(),now=replica.settings.now();
 if(candidates.length===0&&retries.size===0)return new Map();
 historyRetries.set(replica,retries);
 const waiting=candidates.filter(candidate=>!historyDueV1(retries.get(candidate.path),now)),held=new Set(waiting.map(candidate=>candidate.path));
 const answers=await askHistoryV1(replica,candidates.filter(candidate=>!held.has(candidate.path)),signal);
 if(signal?.aborted!==true)for(const {entry} of slice){
  if(held.has(entry.path))continue;
  const answer=answers.get(entry.path);
  if(answer?.undecided===true)retries.set(entry.path,historyFailedV1(retries.get(entry.path),now));
  else if(answer?.later!==true)retries.delete(entry.path);
 }
 for(const path of held)answers.set(path,{verdict:"retry",head:null,later:true});
 await reportHistoryV1(replica,retries);
 return answers;
}

/** 🧬️ The questions of one `replayLookupV1` round to git and the journal; `undecided` marks a hold that only the committed history can end. */
async function askHistoryV1(replica:ReplicaV1,candidates:ReplayCandidateV1[],signal?:AbortSignal):Promise<Map<string,ReplayV1>>{
 const answers=new Map<string,ReplayV1>();
 if(candidates.length===0)return answers;
 const headless=candidates.filter(candidate=>candidate.head===undefined);
 const touched=await committedPathsV1(replica.settings.worktree,headless.map(candidate=>candidate.path),{signal,timeoutMilliseconds:BLIND_PUT_POLICY_V1.replayTimeoutMilliseconds});
 if(touched==="no-git")return answers;
 const unsure=touched==="error"||!touched.complete;
 const blind=unsure&&headless.length>0?await blindOutcomesV1(replica.settings.storeRoot,headless.map(candidate=>({path:candidate.path,sha256:candidate.sha256,base:null,executable:null})),signal):undefined;
 const journals=unsure?await pathJournalsV1(replica.settings.storeRoot,headless.map(candidate=>candidate.path),signal):undefined;
 for(let index=candidates.length-1;index>=0;index--){
  const candidate=candidates[index]!;
  if(candidate.head!==undefined)continue;
  const untouched=touched!=="error"&&!touched.paths.has(candidate.path);
  if(!unsure){if(untouched)candidates.splice(index,1);continue;}
  const found=blind?.get(candidate.path);
  if(found?.verdict!=="hold"&&foreignHeadV1(replica,candidate.sha256,found?.head)!==undefined)continue;
  candidates.splice(index,1);
  const rows=journals?.get(candidate.path)??[];
  if(found?.verdict==="hold"||!newestIsOwnV1(replica,rows)&&!(untouched&&rows.length===0))answers.set(candidate.path,{verdict:"retry",head:null,...found?.verdict==="hold"?{}:{undecided:true}});
 }
 if(candidates.length===0)return answers;
 if(candidates.length>BLIND_PUT_POLICY_V1.replayMaximumPaths){
  const rest=candidates.splice(BLIND_PUT_POLICY_V1.replayMaximumPaths);
  for(const candidate of rest)answers.set(candidate.path,{verdict:"retry",head:null,later:true});
  noteOnce(replica,"blocked:replay-check-limit",{event:"blocked",reason:"replay-check-limit",count:rest.length,message:`${rest.length} puts without a base wait for a later round: a round checks at most ${BLIND_PUT_POLICY_V1.replayMaximumPaths} against the committed history, nothing is published unchecked / ${rest.length} Puts ohne Basis warten auf eine spätere Runde: eine Runde prüft höchstens ${BLIND_PUT_POLICY_V1.replayMaximumPaths} gegen die festgeschriebene Geschichte, nichts wird ungeprüft veröffentlicht`});
 }
 const ids=new Map<string,string>();
 for(const candidate of candidates){const id=await gitBlobIdOfFileV1(candidate.file,signal);if(id!==null)ids.set(candidate.path,id);}
 const committed=await committedBlobsV1(replica.settings.worktree,candidates.map(candidate=>candidate.path),{signal,timeoutMilliseconds:BLIND_PUT_POLICY_V1.replayTimeoutMilliseconds});
 for(const candidate of candidates){
  const known=committed.get(candidate.path),id=ids.get(candidate.path);
  const git=known===undefined||known==="error"||id===undefined&&known!=="no-git"?"error":known==="no-git"?"no-git":known.has(id!)?"known":"unknown";
  let head=candidate.head,state:"foreign"|"other"|"unreadable"=head===undefined?"other":"foreign";
  if(head===undefined&&(git==="known"||git==="error")){
   const found=(await blindOutcomesV1(replica.settings.storeRoot,[{path:candidate.path,sha256:candidate.sha256,base:null,executable:null}],signal)).get(candidate.path);
   const foreign=foreignHeadV1(replica,candidate.sha256,found?.head);
   if(found?.verdict==="hold")state="unreadable";
   else if(foreign!==undefined){head={hlc:foreign.hlc,operation:"put",sha256:foreign.sha256,bytes:foreign.bytes,executable:foreign.executable};state="foreign";}
   else if(git==="error"&&!newestIsOwnV1(replica,(await pathJournalsV1(replica.settings.storeRoot,[candidate.path],signal)).get(candidate.path)??[]))state="unreadable";
  }
  const verdict=replayVerdictV1(null,state,git);
  if(verdict!=="publish")answers.set(candidate.path,{verdict,head:head??null,...verdict==="retry"&&git==="error"?{undecided:true}:{}});
 }
 return answers;
}

/** 🔀️ The line merge (`mergeTextV1`) of the content the replica last applied at a path, the local file and the head, for every put whose base is known and older than the head: `clean` with the merged bytes, `conflict`, or `unavailable` when a side is not at hand, too large or not the content it names. Reads only; the verdict (`publishBaseVerdictV1`) decides what happens. */
type MergeProbeV1=Readonly<{state:"clean"|"conflict"|"unavailable";merged?:Uint8Array}>;
async function mergeProbeV1(replica:ReplicaV1,slice:readonly Job[],prepared:readonly (Prepared|undefined)[]):Promise<ReadonlyMap<string,MergeProbeV1>>{
 const probes=new Map<string,MergeProbeV1>();
 for(const [index,item] of prepared.entries()){
  const {entry,current}=slice[index]!,head=replica.manifest.get(entry.path);
  if(item===undefined||item.touch||item.sha256===undefined||entry.kind==="link"||entry.path.startsWith(".git/")||sealed(entry.path))continue;
  if(head?.operation!=="put"||current?.operation!=="put"||shortSha(item.sha256)===shortSha(head.sha256))continue;
  const kept=current.unverified===true?keptBaseV1(replica,entry.path,entry.mtimeMs):undefined,baseSha=current.unverified===true?kept?.base??null:current.sha256??null;
  if(baseSha===null||shortSha(baseSha)===shortSha(head.sha256))continue;
  if(entry.bytes>mergeBytesLimitV1||(head.bytes??0)>mergeBytesLimitV1){probes.set(entry.path,{state:"unavailable"});continue;}
  try{
   const [base,ours,theirs]=await Promise.all([readFile(blobPathV1(replica.settings.storeRoot,baseSha)),readFile(absolute(replica.settings.worktree,entry.path)),readFile(blobPathV1(replica.settings.storeRoot,head.sha256!))]);
   if(base.length>mergeBytesLimitV1||createHash("sha256").update(base).digest("hex")!==baseSha||createHash("sha256").update(theirs).digest("hex")!==head.sha256){probes.set(entry.path,{state:"unavailable"});continue;}
   const outcome=mergeTextV1(base,ours,theirs);
   probes.set(entry.path,outcome.clean?{state:"clean",merged:outcome.merged}:{state:outcome.reason==="conflict"?"conflict":"unavailable"});
  }catch{probes.set(entry.path,{state:"unavailable"});}
 }
 return probes;
}

/** 🔀️ Writes the clean merge of a put whose base is older than the head over the local file (the local bytes stay under `lost/`), takes the head as the register row of the path and lets the next round publish the merge as an ordinary edit on the head; a write that fails keeps the local bytes and the head as a held conflict (`staleBaseActOn`). */
async function mergeActOnV1(replica:ReplicaV1,path:string,merged:Uint8Array,head:FleetManifestEntryV1,sha256:string,base:string,decided:Readonly<{mtimeMs:number;bytes:number}>):Promise<"merged"|"changed"|"kept">{
 const target=absolute(replica.settings.worktree,path),temporary=join(replica.paths.tmp,token());
 try{
  const here=await lstat(target);
  if(!here.isFile())throw Error("not a file");
  if(here.mtimeMs!==decided.mtimeMs||here.size!==decided.bytes)return "changed";
  await keepLost(replica,path,target,here,base);
  await writeFile(temporary,merged,{mode:replica.settings.modeless||!head.executable?0o644:0o755});await syncPath(temporary,false);
  await rename(temporary,target);
  const info=await lstat(target);
  setFile(replica,path,{...plain(head),mtimeMs:info.mtimeMs,seenMs:replica.settings.now()});
  replica.hot.note(path,replica.settings.now());
  replica.say({event:"merged",path,hlc:head.hlc});
  return "merged";
 }catch{
  await rm(temporary,{force:true}).catch(()=>undefined);
  await staleBaseActOn(replica,path,sha256,head.hlc,head.sha256??"");
  return "kept";
 }
}

async function staleLeftover(replica:ReplicaV1,entry:Readonly<{path:string;kind:string;mtimeMs:number}>):Promise<boolean>{
 const folded=replica.manifest.get(entry.path),held=replica.files.get(entry.path),current=folded?.operation==="delete"?folded:held?.operation==="delete"?held:undefined;
 if(current===undefined||entry.kind!=="file"||entry.mtimeMs>parseHlcV1(current.hlc).ms)return false;
 const id=replica.book.find(entry.path),past=id===undefined?undefined:histories.get(replica)?.get(id);
 if(past===undefined||past.length===0)return false;
 const target=absolute(replica.settings.worktree,entry.path);
 try{
  const here=await lstat(target);if(!here.isFile())return false;
  const local=shortSha((await hashFileV1(target)).sha256);
  if(!past.some(item=>item.sha256===local||item.base===local))return false;
  await keepLost(replica,entry.path,target,here,current.hlc);await unlink(target);
 }catch(error){if(gone(error))return true;throw error;}
 return true;
}

/** 🧭️ Who ordered the receive-only restart (`by` of the marker): a `join` keeps the local-only files of a machine that joins with its own work, every other order (healer, lift, guard) replaces them. */
function rebaselineByV1(replica:ReplicaV1):string|null{
 try{const value=(JSON.parse(readFileSync(join(replica.settings.worktree,REBASELINE_POLICY_V1.file),"utf8")) as {by?:unknown}).by;return typeof value==="string"?value:null;}catch{return null;}
}

/** 🧭️ Whether the boot stage ordered a receive-only restart of this replica (`mode` `rebaseline` of a directed restart): the marker file of `REBASELINE_POLICY_V1` exists until the replica lifted it. */
const rebaselineActiveV1=(replica:ReplicaV1):boolean=>existsSync(join(replica.settings.worktree,REBASELINE_POLICY_V1.file));

/** 🧭️ Whether the replica applied everything the mesh published: no origin lags behind its head (the origins the publish gate holds aside) and nothing waits in the apply queue; only then the mesh head of a path is the head the local tree is compared with. */
async function rebaselineCaughtUpV1(replica:ReplicaV1,signal?:AbortSignal):Promise<boolean>{
 const origins=(await originsOf(replica)).filter(origin=>origin!==replica.settings.originId),heads=await followHeads(replica,origins,signal);
 return replica.queue.size===0&&origins.every(origin=>{const head=heads.get(origin);return head===undefined||replica.held.has(origin)||!behind(replica.cursors[origin],head);});
}

/** 🧭️ Keeps a local file of a path without a put head under `lost/<hlc>/` and removes it: a stale tree resurrecting a path the mesh deleted or never saw. */
async function rebaselineDiscardV1(replica:ReplicaV1,path:string,hlc:string):Promise<void>{
 const target=absolute(replica.settings.worktree,path);
 try{const here=await lstat(target);if(here.isFile()){await keepLost(replica,path,target,here,hlc);await unlink(target);}}catch(error){if(!gone(error))throw error;}
 noteOnce(replica,`rebaseline:${path}:${hlc}`,{event:"stale-base-write",path,reason:"stale-base-write",hlc,loser:"",message:"rebaseline: the file is not in the mesh head (a deleted or never published path of the stale tree)"});
}

const ownRecords=new WeakMap<ReplicaV1,{atMs:number;record:{hlc:string;retired:boolean}|null}>(),resyncedHlcs=new WeakMap<ReplicaV1,string|null>();

/** 🧭️ The hlc of the own retirement record the replica last resynced for (`REBASELINE_POLICY_V1.resyncedFile`), `null` for none. */
function resyncedHlcV1(replica:ReplicaV1):string|null{
 const known=resyncedHlcs.get(replica);
 if(known!==undefined)return known;
 let hlc:string|null=null;
 try{const value=JSON.parse(readFileSync(join(replica.settings.worktree,REBASELINE_POLICY_V1.resyncedFile),"utf8")) as {hlc?:unknown};hlc=typeof value.hlc==="string"?value.hlc:null;}catch{}
 if(hlc!==null)resyncedHlcs.set(replica,hlc);
 return hlc;
}

/** 🧭️ The own retirement record, read from the store: a record in force is never served from the memory (a lift is seen by the very next round), a lifted one or none for `ownRecordFreshMilliseconds`; an unreadable record keeps what was read before. */
async function ownRecordV1(replica:ReplicaV1):Promise<{hlc:string;retired:boolean}|null>{
 const known=ownRecords.get(replica),now=replica.settings.now();
 if(known!==undefined&&known.record?.retired!==true&&now-known.atMs<REBASELINE_POLICY_V1.ownRecordFreshMilliseconds)return known.record;
 try{
  const read=await readRetirementV1(replica.settings.storeRoot,replica.settings.originId),record=read===undefined?null:{hlc:read.hlc,retired:read.retired};
  ownRecords.set(replica,{atMs:now,record});
  return record;
 }catch{return known?.record??null;}
}

/** 🔁️ The resync after a lift: when the own retirement record is lifted (with probation or by `retire --undo`) and the replica has not resynced for it yet (`liftResyncVerdictV1`), the rebaseline marker is written with the hlc of the record before anything is published, so the first publish after a lift is the receive-only pass: caught up with the mesh, differing files under `lost/`, the head restored, missing files back, only paths the mesh never saw published (an empty queue never proves that the tree equals the mesh). Every publish round asks first, so no prepared publish, no hint round and no round of a retired origin that was lifted meanwhile passes it. */
async function liftResyncV1(replica:ReplicaV1):Promise<void>{
 if(rebaselineActiveV1(replica))return;
 const record=await ownRecordV1(replica);
 if(record===null||record.retired||liftResyncVerdictV1(record,resyncedHlcV1(replica))!=="resync")return;
 markRebaselineV1(replica,{by:"lift",hlc:record.hlc});
 noteOnce(replica,`blocked:lift-resync:${record.hlc}`,{event:"blocked",reason:"rebaseline"});
}

/** 🧭️ Writes the rebaseline marker of `worktree` atomically, stamped `atMs`, with what asked for it (`hlc` of a lifted retirement record, or `reason` of a guard): from then on the replica of that worktree runs receive-only until it caught up and compared every head with the tree; files written before `atMs` that differ from the head are kept under `lost/` and set back to the head. */
export function markRebaselineAtV1(worktree:string,atMs:number,why:Readonly<{by:string;hlc?:string;reason?:string}>):void{
 const marker=join(worktree,REBASELINE_POLICY_V1.file),temp=`${marker}.${process.pid}.tmp`;
 mkdirSync(dirname(marker),{recursive:true});
 writeFileSync(temp,JSON.stringify({version:1,sequence:0,atMs,...why}));
 renameSync(temp,marker);
}

/** 🧭️ Writes the rebaseline marker of an open replica, stamped with its clock (`markRebaselineAtV1`). */
export function markRebaselineV1(replica:ReplicaV1,why:Readonly<{by:string;hlc?:string;reason?:string}>):void{markRebaselineAtV1(replica.settings.worktree,replica.settings.now(),why);}

const lagFigures=new WeakMap<ReplicaV1,{atMs:number;verdict:"ok"|"lagging";ground:PublishGroundReasonV1}>(),lagMarked=new WeakSet<ReplicaV1>(),headCompared=new WeakSet<ReplicaV1>();

/** 🧮️ The register-lag verdict of the replica (`registerLagVerdictV1`), read at most every `checkEveryMilliseconds`: the live entries of the fleet head it folded against the live entries of its applied register and its apply queue. */
async function registerLagV1(replica:ReplicaV1,signal?:AbortSignal):Promise<"ok"|"lagging">{
 const known=lagFigures.get(replica),now=replica.settings.now();
 if(known!==undefined&&now-known.atMs<(known.ground==="ok"?REGISTER_LAG_POLICY_V1.checkEveryMilliseconds:PUBLISH_GROUND_POLICY_V1.retryEveryMilliseconds))return known.verdict;
 const {manifest,book,files,queue}=replica,turn=yieldingV1();
 let live=0;
 for(const id of manifest.ids()){signal?.throwIfAborted();await turn();if(manifest.live(id)&&manifest.operationAt(id)!=="delete"&&!indexRealmV1(book.name(id)))live++;}
 const verdict=registerLagVerdictV1(live,files.shared,queue.size);
 lagFigures.set(replica,{atMs:now,verdict,ground:publishGroundVerdictV1(true,"journal",live,0,0,files.shared)});
 return verdict;
}

/** 🚪️ Why the replica publishes nothing, `ok` when it may (`publishGroundVerdictV1`): the figures of `registerLagV1`; the TypeScript replica runs no native binary and folds the journals itself, so only the register can disagree with the manifest. */
export const publishGroundV1=(replica:ReplicaV1):PublishGroundReasonV1=>lagFigures.get(replica)?.ground??"ok";

/** 🧭️ Ends the receive-only restart: the marker is removed, the replica publishes as any other from the next round. A marker written for a lift records its hlc as resynced first, so the resync runs once per lift and survives a restart of the daemon. */
async function rebaselineLiftV1(replica:ReplicaV1,count:number):Promise<void>{
 const marker=join(replica.settings.worktree,REBASELINE_POLICY_V1.file);
 lagFigures.delete(replica);headCompared.delete(replica);
 try{
  const value=JSON.parse(readFileSync(marker,"utf8")) as {hlc?:unknown};
  if(typeof value.hlc==="string"){
   const done=join(replica.settings.worktree,REBASELINE_POLICY_V1.resyncedFile),temp=`${done}.${process.pid}.tmp`;
   mkdirSync(dirname(done),{recursive:true});writeFileSync(temp,JSON.stringify({version:1,hlc:value.hlc}));renameSync(temp,done);
   resyncedHlcs.set(replica,value.hlc);
  }
 }catch{}
 await rm(marker,{force:true});
 replica.say({event:"progress",stage:"rebaseline",origin:"",done:count,total:count});
}

const publishRounds=new WeakMap<ReplicaV1,number>(),revertBudgets=new WeakMap<ReplicaV1,Map<string,number>>();

/** 🔢️ How many publish rounds of this replica published or deleted something: part of the apply-stall token, so publishing work is never counted as a stall. */
export const publishRoundsV1=(replica:ReplicaV1):number=>publishRounds.get(replica)??0;

/** 🌱️ Whether the path is new to this replica (`newPathPutVerdictV1` for a held sender): the manifest and the local register know no head and no tombstone of it. */
function newPathOf(replica:ReplicaV1,path:string):boolean{
 const entries=[replica.manifest.get(path),replica.files.get(path)];
 return newPathPutVerdictV1(true,entries.some(entry=>entry!==undefined&&entry.operation!=="delete"),entries.some(entry=>entry?.operation==="delete")).publish;
}

/** 🌱️ One round of what a retired origin still publishes: the first put of every path the replica knows no head or tombstone of, nothing else (no modification, no delete, no Git index). A first put cannot overwrite anything and so cannot be stale, while the tree of a retired origin may be older than the fleet in every path it has a head of. The receivers admit exactly these puts of a retired origin (`retiredPutVerdictV1`, reason `new-path`).
 * @see ./🧬️schema/🔣️.json */
export async function publishNewPathsV1(replica:ReplicaV1,signal?:AbortSignal):Promise<PublishResultV1>{
 const walked=await walkLocalV1(replica,signal);
 return publishOnceV1(replica,signal,undefined,walked,undefined,undefined,undefined,false,true);
}

/** 🏛️ What `reassertAuthorityV1` did: the puts written, the requests set aside per verdict and the requests to keep for a later turn (the replica could not publish now). */
export type AuthorityResultV1=Readonly<{republished:number;skipped:Readonly<Record<string,number>>;retry:readonly AuthorityRequestV1[]}>;

/** 🏛️ Answers the requests of the healer (`reassert-authority`): for every request whose file is still exactly the content this authority keeps (`authorityVerdictV1`) it appends a proper put of that content written on the stale content, which every receiver applies (a base that is the head of a receiver is causal proof), and moves the register to the new event; nothing else changes. The file is never written. Twin of `reassert_authority` in `./🏛️authority/🦀️.rs`.
 * @see ./🏛️authority/🧬️schema/🔣️.json */
export async function reassertAuthorityV1(replica:ReplicaV1,requests:readonly AuthorityRequestV1[],signal?:AbortSignal):Promise<AuthorityResultV1>{
 const skipped:Record<string,number>={},retry:AuthorityRequestV1[]=[];
 let republished=0;
 if(requests.length===0)return {republished,skipped,retry};
 if(publishGroundV1(replica)!=="ok"||rebaselineActiveV1(replica)||!await stateReady(replica))return {republished,skipped,retry:[...requests]};
 const {worktree,storeRoot,originId}=replica.settings,kinds=await fleetReadsKindV1(storeRoot,originId),events:FleetEventV1[]=[],updates:[string,StateEntry][]=[],pending:AuthorityRequestV1[]=[];
 for(const request of requests){
  signal?.throwIfAborted();
  const target=absolute(worktree,request.path),head=replica.manifest.get(request.path),known=replica.files.get(request.path);
  let file:string|null="other",bytes=0;
  if(!authorityExcludedV1(request.path)){
   try{
    const info=await lstat(target);
    if(info.isFile()){const hash=await hashFileV1(target);if(!hash.stable){retry.push(request);continue;}file=hash.sha256;bytes=hash.bytes;}
   }catch(error){if(gone(error))file=null;else if(code(error)!=="ENOTDIR")throw error;else file=null;}
  }
  const verdict=authorityVerdictV1({path:request.path,sha256:request.sha256,base:request.base,file,head:head?.operation==="put"&&!sealed(request.path)?head.sha256??null:null});
  if(verdict!=="republish"||head===undefined||known===undefined){const reason=verdict==="republish"?"unregistered":verdict;skipped[reason]=(skipped[reason]??0)+1;continue;}
  const stored=await storeBlobV1(storeRoot,originId,target,{known:{sha256:request.sha256,bytes},signal});
  if(!stored.stable){retry.push(request);continue;}
  try{replica.clock=mergeClockV1(replica.clock,request.hlc,replica.settings.now());}catch{}
  const hlc=mint(replica),executable=plain(head).executable===true;
  events.push({version:1,hlc,operation:"put",path:request.path,sha256:request.sha256,bytes,executable,...(kinds?{kind:"file" as const}:{}),base:request.base});
  updates.push([request.path,{hlc,operation:"put",sha256:request.sha256,bytes,executable,mtimeMs:known.mtimeMs,seenMs:known.seenMs}]);
  pending.push(request);
 }
 if(events.length===0)return {republished,skipped,retry};
 try{
  await ensureHome(replica);
  const outbound=await appendEventsV1(storeRoot,originId,events,journalRepair(replica));
  recordOutboundHead(replica,outbound);
  for(const event of events)track(replica,event);
  for(const [path,state] of updates){setFile(replica,path,state);replica.manifest.set(path,plain(state));}
  republished=events.length;
  activityV1("persist");
  await persist(replica,false);
 }catch(error){
  if(!sharing(error))throw error;
  retry.push(...pending);
  noteOnce(replica,`blocked:journal:${code(error)}`,{event:"blocked",reason:code(error)});
 }
 return {republished,skipped,retry};
}

/** 📤️ One publish round: walks the shared tree (or only the given touched paths), compares by size and mtime and then by hash, writes blobs before events, appends batched events with `base` = the previous sha256, and updates state and clock; deletions are paths in state that are gone from disk. A `walked` result from `walkLocalV1` replaces the walk. A round that published or deleted something counts as progress for the apply-stall watchdog. With `onlyNewPaths` the round publishes only the first put of paths without head and tombstone (`publishNewPathsV1`). */
export async function publishOnceV1(replica:ReplicaV1,signal?:AbortSignal,paths?:readonly string[],walked?:WalkV1,flat?:readonly string[],cold?:boolean,large?:LargePublishV1,durableHint=false,onlyNewPaths=false):Promise<PublishResultV1>{
 const result=await publishRoundV1(replica,signal,paths,walked,flat,cold,large,durableHint,onlyNewPaths);
 if(result.published+result.deleted>0)publishRounds.set(replica,publishRoundsV1(replica)+1);
 if(paths!==undefined)await watchUnpublishedV1(replica,paths,result);
 return result;
}

const unpublishedWaiting=new WeakMap<ReplicaV1,Map<string,Readonly<{first:number;stamp:number}>>>(),unpublishedLogged=new WeakMap<ReplicaV1,Map<string,Readonly<{sha256:string;at:number}>>>();

/** 👀️ The self-check of the publish path (twin of `watch_unpublished` of the Rust engine): looks at the paths of one publish turn that stayed unpublished (`result.retry`, the apply queue, every path of a turn that scanned nothing), forgets the others, and logs the file that waited the bound and still differs from the winner of the manifest, once per digest and repeat interval, as a line of `.cache/f/unpublished-edits.jsonl` that the blocker reporter folds; a failing log never fails the publish.
 * @see ./🎣️tiers/🧬️schema/🔣️.json `UnpublishedEditPolicy` */
export async function watchUnpublishedV1(replica:ReplicaV1,paths:readonly string[],result:PublishResultV1):Promise<void>{
 const policy=UNPUBLISHED_EDIT_POLICY_V1,waiting=unpublishedWaiting.get(replica)??new Map<string,Readonly<{first:number;stamp:number}>>(),logged=unpublishedLogged.get(replica)??new Map<string,Readonly<{sha256:string;at:number}>>();
 unpublishedWaiting.set(replica,waiting);unpublishedLogged.set(replica,logged);
 const now=replica.settings.now(),blocked=result.scanned===0&&paths.length>0,retry=new Set(result.retry);
 for(const path of blocked?paths.slice(0,policy.maximumWatched):paths){
  const reason=retry.has(path)||blocked?"held-back":replica.queue.has(path)?"waiting-apply":"";
  let info:Stats|undefined;
  if(reason!==""&&!path.startsWith(".git/")&&!path.startsWith(".cache/"))try{info=await lstat(absolute(replica.settings.worktree,path));}catch{}
  if(info===undefined||!info.isFile()){waiting.delete(path);continue;}
  const stamp=Math.floor(info.mtimeMs),known=waiting.get(path),first=known!==undefined&&known.stamp===stamp?known.first:now;
  if(known===undefined&&waiting.size>=policy.maximumWatched)continue;
  waiting.set(path,{first,stamp});
  if(now-first<policy.boundMilliseconds)continue;
  try{
   const hashed=await hashFileV1(absolute(replica.settings.worktree,path)),entry=replica.manifest.get(path),winner=entry?.operation==="put"?entry.sha256??null:null,winnerMs=entry===undefined?null:parseHlcV1(entry.hlc).ms;
   const verdict=unpublishedEditVerdictV1(hashed.sha256,winner,winnerMs,stamp,first,now,policy.boundMilliseconds);
   if(verdict==="none"){waiting.delete(path);continue;}
   const seen=logged.get(path);
   if(verdict!=="report"||(seen!==undefined&&seen.sha256===hashed.sha256&&now-seen.at<policy.repeatMilliseconds))continue;
   logged.set(path,{sha256:hashed.sha256,at:now});
   const file=join(replica.settings.worktree,...policy.logPath.split("/"));
   await mkdir(dirname(file),{recursive:true});
   await appendFile(file,`${JSON.stringify({version:1,path,reason,local:{sha256:hashed.sha256,mtimeMs:stamp},winner:entry===undefined?null:{sha256:winner,origin:parseHlcV1(entry.hlc).originId,hlc:entry.hlc},sinceMs:first,atMs:now})}\n`);
  }catch{}
 }
 if(logged.size>policy.maximumWatched)logged.clear();
}

async function publishRoundV1(replica:ReplicaV1,signal?:AbortSignal,paths?:readonly string[],walked?:WalkV1,flat?:readonly string[],cold?:boolean,large?:LargePublishV1,durableHint=false,onlyNewPaths=false):Promise<PublishResultV1>{
 await liftResyncV1(replica);
 const held=():PublishResultV1=>({scanned:0,published:0,deleted:0,touched:0,bytes:0,retry:paths??[]});
 if(!rebaselineActiveV1(replica)&&await registerLagV1(replica,signal)==="lagging"){
  noteOnce(replica,"state-missing:register-lag",{event:"state-missing",reason:"register-lag",count:replica.files.shared,message:"the applied register lags behind the fleet head: nothing is published until a receive-only resync compared every head with the tree / das angewendete Register liegt hinter dem Netz-Stand: nichts wird veröffentlicht, bis ein Abgleich im Empfangsmodus jeden Stand mit dem Baum verglichen hat"});
  if(lagMarked.has(replica))return held();
  lagMarked.add(replica);markRebaselineV1(replica,{by:"guard",reason:"register-lag"});
 }
 await registerLagV1(replica,signal);
 const ground=publishGroundV1(replica);
 if(ground!=="ok"&&!(ground==="register"&&rebaselineActiveV1(replica))){noteOnce(replica,`blocked:publish-ground:${ground}`,{event:"blocked",reason:"publish-ground"});return held();}
 const rebasing=rebaselineActiveV1(replica);
 const joining=rebasing&&rebaselineByV1(replica)==="join";
 if(rebasing&&rebaselineVerdictV1(true,await rebaselineCaughtUpV1(replica,signal),"none",false)==="hold"){
  noteOnce(replica,"blocked:rebaseline",{event:"blocked",reason:"rebaseline"});
  return held();
 }
 if(rebasing&&!headCompared.has(replica)){
  const differing=await disagreeing(replica,signal);
  if(differing>0||replica.queue.size>0){noteOnce(replica,`blocked:rebaseline-compare:${differing}`,{event:"blocked",reason:"rebaseline"});return held();}
  headCompared.add(replica);
 }
 if(!onlyNewPaths&&replica.settings.modeless&&(paths===undefined||paths.includes(".git/index")))await publishStage(replica,signal);
 const {worktree,concurrency,storeRoot,originId}=replica.settings;
 const kinds=await phased(replica,"publish:kinds",()=>fleetReadsKindV1(storeRoot,originId));
 await phased(replica,"publish:ignore",()=>refreshIgnore(replica));
 if(!await phased(replica,"publish:state",()=>stateReady(replica)))return {scanned:0,published:0,deleted:0,touched:0,bytes:0,retry:durableHint&&paths!==undefined?paths:[]};
 await phased(replica,"publish:modules",()=>moduleWarmV1(replica));
 const retireLarge=large?.retireAfter(paths);
 const stagePriority=!onlyNewPaths&&(paths===undefined||paths.includes(".git/index"))?await publishPriorityStage(replica,signal):undefined,stageWork=stagePriority?.work;
 const combined=(result:PublishResultV1):PublishResultV1=>stageWork===undefined?result:{
  scanned:result.scanned+stageWork.scanned,published:result.published+stageWork.published,deleted:result.deleted+stageWork.deleted,
  touched:result.touched+stageWork.touched,bytes:result.bytes+stageWork.bytes,retry:[...new Set([...stageWork.retry,...result.retry])]
 };
 let found:ReplicaFoundV1,candidates:string[],scanned:number,requestedDirectories:Set<string>|undefined,deferredPaths:readonly string[]=[];
 if(paths===undefined){
  activityV1("walk");
  const walk=walked??await walkLocalV1(replica,signal);
  activityV1("publish");
  for(const refusal of walk.refused)noteOnce(replica,`refused:${refusal.path}:${refusal.reason}`,{event:"refused",path:refusal.path,reason:refusal.reason});
  found=walk.changed;scanned=walk.scanned;candidates=[];
  for(const id of replica.files.ids())if(id<walk.universe&&!walk.seen.has(id)&&replica.files.operationAt(id)!=="delete"&&!replica.queue.hasId(id)&&!indexRealmV1(replica.book.name(id))&&!linkless(replica,id))candidates.push(replica.book.name(id));
  if(candidates.length>CANDIDATES_PER_ROUND_V1){
   const start=candidateOffsets.get(replica)??0,from=start%candidates.length;
   candidateOffsets.set(replica,from+CANDIDATES_PER_ROUND_V1);
   candidates=[...candidates.slice(from,from+CANDIDATES_PER_ROUND_V1),...candidates.slice(0,Math.max(0,from+CANDIDATES_PER_ROUND_V1-candidates.length))];
  }
  replica.say({event:"scan",count:scanned,total:candidates.length});
  trustWalkV1(replica,walk.startedMs,found,candidates);
 }else{
  const seen=await phased(replica,"publish:observe",()=>observe(replica,[...paths.filter(path=>publishClassV1(path)===0),...paths.filter(path=>publishClassV1(path)===1)],flat,replica.settings.observeMilliseconds));
  deferredPaths=seen.deferred;
  if(durableHint){
   const vanished=new Set(seen.vanished);
   requestedDirectories=new Set(paths.filter(path=>seen.expanded.has(path)||vanished.has(path)));
  }
  found=new ReplicaFoundV1(replica.book);for(const entry of seen.entries)found.push(entry);scanned=found.length;candidates=[...new Set(seen.missing)].filter(path=>{const state=replica.files.get(path);return state!==undefined&&state.operation!=="delete"&&!replica.queue.has(path)&&!(state.operation==="link"&&capable.get(replica)===false);});
 }
 if(onlyNewPaths)candidates=[];
 if(paths===undefined&&!await stormChecked(replica,found,signal))return combined({scanned,published:0,deleted:0,touched:0,bytes:0,retry:[]});
 const deletions:string[]=[],declared=onlyNewPaths?[]:await readDeleteIntentsV1(storeRoot,originId,replica.settings.now()).catch(()=>[]),intents=declared.filter(intent=>(intent.kind??"delete")==="delete"),reverts=declared.filter(intent=>intent.kind==="revert"),covered=(path:string):boolean=>intents.some(intent=>path===intent.prefix||path.startsWith(`${intent.prefix}/`)),reverting=(path:string):boolean=>{
  if(reverts.length===0)return false;
  const used=revertBudgets.get(replica)??new Map<string,number>();revertBudgets.set(replica,used);
  return coverRevertsV1(reverts,originId,replica.settings.now(),[path],used).covered.length>0;
 };
 let fresh:Map<string,string>|undefined;
 if(intents.length>0)for(const id of replica.manifest.ids()){
  const path=replica.book.name(id);
  if(replica.manifest.operationAt(id)!=="put"||!replica.manifest.live(id)||!covered(path))continue;
  const twin=caseTwinV1(path,fresh??=foldedIndexV1((function*(){for(const other of replica.manifest.ids())if(replica.manifest.operationAt(other)!=="delete"&&replica.manifest.live(other)&&!covered(replica.book.name(other)))yield replica.book.name(other);})()));
  if(twin!==undefined){
   if(await listedExact(worktree,path))try{await renameCaseV1(worktree,twin);}catch{continue;}
   setFile(replica,path,{...plain(replica.manifest.get(path)!),mtimeMs:0,unverified:true as const});
   replica.queue.parkId(id);
   deletions.push(path);
   continue;
  }
  if(replica.files.get(path)!==undefined||await listed(worktree,path)||!await caseVariantListed(worktree,path))continue;
  const entry=replica.manifest.get(path)!;
  setFile(replica,path,{...plain(entry),mtimeMs:0,unverified:true as const});
  replica.queue.parkId(id);
  candidates.push(path);
 }
 let forgotten=0;
 await pool(candidates,concurrency,async path=>{
  if(!sharedV1(path,false,replica.ignore)){forget(replica,path);forgotten++;return;}
  const held=replica.manifest.get(path)?.operation;
  if(held!=="put"&&held!=="link"){forget(replica,path);return;}
  try{
   const info=await phased(replica,"publish:lstat",()=>lstat(absolute(worktree,path)));
   if(info.isDirectory()||!await listed(worktree,path))deletions.push(path);else forget(replica,path);
  }catch(error){if(gone(error))deletions.push(path);else throw error;}
 },signal);
 if(forgotten>=REGISTER_LAG_POLICY_V1.minimumForgotten){
  lagFigures.delete(replica);
  noteOnce(replica,`state-missing:register-forgot:${Math.floor(replica.settings.now()/60000)}`,{event:"state-missing",reason:"register-forgot",count:forgotten,message:`${forgotten} registered paths are no longer shared by the ignore rules of this tree and were dropped from the register / ${forgotten} registrierte Pfade werden von den Ignorier-Regeln dieses Baums nicht mehr geteilt und wurden aus dem Register entfernt`});
 }
 deletions.sort();
 {
  const retireAllowed=readPackAuthorisationV1(worktree).retire;
  for(let index=deletions.length-1;index>=0;index--){
   const path=deletions[index]!;
   if(!path.startsWith(objectsPrefix))continue;
   const parts=packPartsV1(path);
   if(parts===undefined||!retireAllowed.has(parts.stem))deletions.splice(index,1);
  }
 }
 let touched=0,published=0,bytes=0,deleted=0,cursor=0,rounds=0,rebased=0;
 const retry:string[]=[...deferredPaths],noted:string[]=[];
 for(let index=deletions.length-1;index>=0;index--)if(await moduleDeleteHeldV1(replica,deletions[index]!)){retry.push(deletions[index]!);deletions.splice(index,1);}
 const deleting=new Set(deletions);
 let fenced:Promise<CatchUpV1>|undefined;
 const fence=():Promise<CatchUpV1>=>fenced??=catchUpV1(replica,signal),guarded=(path:string,_current:StateEntry|undefined):boolean=>!path.startsWith(".git/");
 const order=Array.from({length:found.length},(_,index)=>index).sort((left,right)=>publishClassV1(replica.book.name(found.ids[left]!))-publishClassV1(replica.book.name(found.ids[right]!))||left-right);
 let bulkTaken=0;
 const roundStarted=performance.now();
 let settled=false;
 const settleDeletions=async():Promise<void>=>{
  if(settled)return;
  settled=true;
 if(rebasing&&deletions.length>0)for(const path of deletions.splice(0)){
  const id=replica.manifest.get(path)?.operation==="put"&&!sealed(path)&&!path.startsWith(".git/")?replica.book.find(path):undefined;
  if(id===undefined)continue;
  forget(replica,path);enqueueId(replica,id);rebased++;
 }
 if(deletions.some(path=>path.startsWith(objectsPrefix))&&((await unpublishedPacks(replica)).length>0||retry.some(path=>path.startsWith(objectsPrefix)))){
  const kept=deletions.filter(path=>path.startsWith(objectsPrefix));
  deletions.splice(0,deletions.length,...deletions.filter(path=>!path.startsWith(objectsPrefix)));
  retry.push(...kept);
  noteOnce(replica,"blocked:objects:pack-unpublished",{event:"blocked",reason:"pack-unpublished",count:kept.length});
 }
 if(deletions.some(path=>guarded(path,replica.files.get(path)))){
  const caught=await phased(replica,"publish:fence",()=>fence());
  for(let index=deletions.length-1;index>=0;index--){
   const path=deletions[index]!;
   if(!guarded(path,replica.files.get(path)))continue;
   if(!caught.level&&caught.touched.has(path)){retry.push(path);deletions.splice(index,1);noteOnce(replica,`blocked:${path}:store-ahead`,{event:"blocked",path,reason:"store-ahead"});}
   else if(replica.queue.has(path))deletions.splice(index,1);
  }
 }
 const audit=await admitOwnDeletesV1(replica,deletions);
 if(deletions.length>0){
  try{await ensureHome(replica);await recordDeleteBatchV1(replica,deletions,audit);}
  catch(error){
   if(!sharing(error))throw error;
   retry.push(...deletions);deletions.length=0;
   noteOnce(replica,`blocked:journal:${code(error)}`,{event:"blocked",reason:code(error)});
  }
 }
 };
 while(cursor<order.length){
  signal?.throwIfAborted();
  if(cursor>0&&performance.now()-roundStarted>replica.settings.roundMilliseconds){for(;cursor<order.length;cursor++)retry.push(found.at(order[cursor]!).path);break;}
  const slice:Job[]=[];
  while(cursor<order.length&&slice.length<chunkSize){
   const entry=found.at(order[cursor++]!);
   if(onlyNewPaths&&!newPathOf(replica,entry.path))continue;
   if(replica.queue.has(entry.path)&&queuedHoldsV1(replica,entry)){retry.push(entry.path);continue;}
   if(entry.kind!=="link"&&looseObjectIdV1(entry.path)!==undefined&&await looseHeldV1(replica,entry.path,signal)){touched++;continue;}
   if(replica.files.get(entry.path)===undefined&&replica.manifest.get(entry.path)?.operation!=="put"){
    const twin=caseTwinV1(entry.path,liveFoldedV1(replica));
    if(twin!==undefined&&!deleting.has(twin)){const finding=caseCollisionFindingV1(entry.path,twin);noteOnce(replica,`blocked:${entry.path}:case-collision`,{event:"blocked",path:entry.path,reason:"case-collision",message:`${finding.en} / ${finding.de}`});continue;}
   }
   if(publishClassV1(entry.path)===1&&++bulkTaken>BULK_OBJECTS_PER_ROUND_V1){retry.push(entry.path);continue;}
   const current=replica.files.get(entry.path);
   if(entry.kind==="link"){if(current?.operation==="link"&&current.target===entry.target)continue;}
   else if(current?.operation==="put"&&current.bytes===entry.bytes&&current.mtimeMs===entry.mtimeMs&&!racy(current)&&(replica.settings.modeless||current.executable===entry.executable))continue;
   if(heldBack(replica,entry)){retry.push(entry.path);continue;}
   if(await moduleHeldV1(replica,entry)){retry.push(entry.path);continue;}
   slice.push({entry,current});
  }
  if(slice.length>0&&slice.some(job=>guarded(job.entry.path,job.current))){
   const caught=await phased(replica,"publish:fence",()=>fence());
   for(let index=slice.length-1;index>=0;index--){
    const {entry,current}=slice[index]!;
    if(!guarded(entry.path,current))continue;
    if(!caught.level&&(caught.touched.has(entry.path)||current?.operation!=="put"&&!newPathOf(replica,entry.path))){retry.push(entry.path);slice.splice(index,1);noteOnce(replica,`blocked:${entry.path}:store-ahead`,{event:"blocked",path:entry.path,reason:"store-ahead"});}
    else if(replica.queue.has(entry.path)&&queuedHoldsV1(replica,entry)){retry.push(entry.path);slice.splice(index,1);}
    else if(await staleLeftover(replica,entry))slice.splice(index,1);
   }
  }
  if(slice.length===0)continue;
  const prepared:(Prepared|undefined)[]=new Array(slice.length).fill(undefined);
  const seenMs=replica.settings.now();
  activityV1("hash");
  await phased(replica,"publish:prepare",()=>pool(slice,concurrency,async (job,index)=>{prepared[index]=await(large===undefined?prepare(replica,job,signal):large.prepare(job,signal));},signal));
  activityV1("publish");
  const overrides:{path:string;head:FleetManifestEntryV1;sha256:string;hlc:string;bytes:number;base:string|null}[]=[];
  const deleteHolds:[string,string,FleetManifestEntryV1,Readonly<{mtimeMs:number;bytes:number}>][]=[];
  const events:FleetEventV1[]=[],updates:[string,StateEntry,boolean][]=[],chmods:string[]=[],echoActs:[string,"hold"|"restore",string][]=[],staleActs:[string,string,string,string][]=[],mergeActs:[string,Uint8Array,FleetManifestEntryV1,string,string,Readonly<{mtimeMs:number;bytes:number}>][]=[],holdActs:[string,string,FleetManifestEntryV1,Readonly<{mtimeMs:number;bytes:number}>,"before-head"|"replay"|"clash"][]=[],discards:[string,string][]=[];
  const packsHere=new Set(slice.filter((job,index)=>prepared[index]!==undefined&&!prepared[index]!.touch&&job.entry.path.startsWith(packPrefix)&&job.entry.path.endsWith(".pack")).map(job=>job.entry.path)),openPacks=slice.some(job=>job.entry.path===midxPath)?(await unpublishedPacks(replica)).filter(path=>!packsHere.has(path)):[];
  const blinds=await phased(replica,"publish:blind",()=>blindLookupV1(replica,slice,prepared,signal));
  const merges=await phased(replica,"publish:merge",()=>mergeProbeV1(replica,slice,prepared));
  const bursts=await burstLookupV1(replica,slice,prepared,signal);
  const storeHeads=await headLookupV1(replica,slice,prepared,signal);
  let burstNoted=false;
  const runs=await phased(replica,"publish:runs",()=>contentFirstSeenLookupV1(replica,slice,prepared,signal));
  const replays=await phased(replica,"publish:replay",()=>replayLookupV1(replica,slice,prepared,signal));
  const sound=new Set<string>();
  for(const [index,item] of prepared.entries()){const path=slice[index]!.entry.path;if(item?.sha256!==undefined&&!item.touch&&replica.manifest.get(path)?.operation==="put"&&item.bytes!==undefined&&item.bytes<=LOOSE_INFLATE_LIMIT_V1&&looseObjectIdV1(path)!==undefined&&await looseSoundV1(replica.settings.worktree,path))sound.add(path);}
  prepared.forEach((item,index)=>{
   const job=slice[index]!,{entry,current}=job;
   if(item===undefined){retry.push(entry.path);return;}
   if(item.touch){updates.push([entry.path,{...plain(current!),mtimeMs:entry.mtimeMs,bytes:item.bytes!,seenMs},false]);touched++;return;}
   if(rebasing&&entry.kind!=="link"&&item.sha256!==undefined&&!sealed(entry.path)&&!entry.path.startsWith(".git/")){
    const head=replica.manifest.get(entry.path),kind=head?.operation==="put"?"put":head?.operation==="delete"?"delete":"none";
    if(rebaselineVerdictV1(true,true,kind,kind==="put"&&shortSha(head!.sha256)===shortSha(item.sha256))==="restore"&&!(joining&&kind==="none")&&!editedAfterRebaselineV1(replica,entry.mtimeMs,current,head?.hlc??"")){
     rebased++;
     if(kind==="put"){updates.push([entry.path,{...plain(head!),mtimeMs:entry.mtimeMs,seenMs},false]);touched++;staleActs.push([entry.path,item.sha256,head!.hlc,head!.sha256??""]);}
     else discards.push([entry.path,head?.hlc??mint(replica)]);
     return;
    }
   }
   const revert=entry.kind!=="link"&&item.sha256!==undefined&&current?.operation==="put"&&item.sha256!==current.sha256&&reverting(entry.path);
   let onTopBase:string|undefined;
   let stampOverride=false;
   const trackedApplied=entry.kind!=="link"&&item.sha256!==undefined&&current?.operation==="put"&&current.unverified===true&&((mark,head)=>mark!==undefined&&mark.base!==null&&shortSha(mark.base)!==shortSha(item.sha256)&&head?.operation==="put"&&head.hlc===current.hlc&&parseHlcV1(head.hlc).originId!==replica.settings.originId)(keptBaseV1(replica,entry.path,entry.mtimeMs),replica.manifest.get(entry.path));
   const plainBurst=bursts.get(entry.path);
   if(plainBurst!==undefined&&plainBurst!==null&&item.sha256!==undefined){
    if(!burstNoted){
     burstNoted=true;
     const names=[...bursts.keys()].sort(),shown=names.slice(0,3).join(", "),window=KEPT_CLASH_POLICY_V1.burstWindowSeconds;
     noteOnce(replica,`held-back:burst:${entry.mtimeMs}`,{event:"held-back",path:entry.path,reason:"publish-base-burst",hlc:plainBurst.hlc,loser:item.sha256,winner:plainBurst.sha256,message:`${names.length} files (${shown}) were put back to known older content within ${window} s after the apply (a checkout or restore): they are not published, the bytes of each are kept under lost/ with one ledger record per file and the head replaces them (conflict) / ${names.length} Dateien (${shown}) wurden innerhalb von ${window} s nach dem Anwenden auf bekannten älteren Inhalt zurückgesetzt (ein Checkout oder eine Wiederherstellung): sie werden nicht veröffentlicht, die Bytes jeder Datei liegen unter lost/ mit einem Ledger-Eintrag je Datei und der Stand ersetzt sie (Konflikt)`});
    }
    updates.push([entry.path,{...plain(plainBurst),mtimeMs:entry.mtimeMs,seenMs},false]);touched++;
    holdActs.push([entry.path,item.sha256,plainBurst,{mtimeMs:entry.mtimeMs,bytes:entry.bytes},"clash"]);
    return;
   }
   if(entry.kind!=="link"&&item.sha256!==undefined&&!entry.path.startsWith(".git/")&&!sealed(entry.path)){
    const head=replica.manifest.get(entry.path),blind=blinds.get(entry.path),sameHead=head?.operation==="put"&&shortSha(head.sha256)===shortSha(item.sha256);
    if(blind?.verdict==="hold"){retry.push(entry.path);noteOnce(replica,`blocked:${entry.path}:journal-unread`,{event:"blocked",path:entry.path,reason:"journal-unread",message:"the journal of the store cannot be read, nothing of this path is published / das Journal des Stores ist nicht lesbar, von diesem Pfad wird nichts veröffentlicht"});return;}
    const replay=replays.get(entry.path);
    if(replay?.verdict==="retry"&&replay.later===true){retry.push(entry.path);return;}
    if(replay?.verdict==="retry"){retry.push(entry.path);noteOnce(replica,`blocked:${entry.path}:replay-check`,{event:"blocked",path:entry.path,reason:"replay-check",message:`${entry.path}: the committed history or the journal could not be read in time, nothing is published and the check is repeated / ${entry.path}: die festgeschriebene Geschichte oder das Journal war nicht rechtzeitig lesbar, nichts wird veröffentlicht und die Prüfung wiederholt`});return;}
    if(replay?.verdict==="replay"&&replay.head!==null&&!revert&&!(sameHead&&head!==undefined)){
     updates.push([entry.path,{...plain(replay.head),mtimeMs:entry.mtimeMs,seenMs},replay.head!==head]);touched++;
     holdActs.push([entry.path,item.sha256,replay.head,{mtimeMs:entry.mtimeMs,bytes:entry.bytes},"replay"]);
     return;
    }
    const adopted=sameHead&&(replica.settings.modeless||head.executable===item.executable)?head:blind?.verdict==="adopt"&&blind.head!==null&&(head?.operation!=="put"||sameHead)?{hlc:blind.head.hlc,operation:"put" as const,sha256:blind.head.sha256,bytes:blind.head.bytes,executable:blind.head.executable}:undefined;
    if(adopted!==undefined){
     updates.push([entry.path,{...plain(adopted),mtimeMs:entry.mtimeMs,bytes:item.bytes!,seenMs},adopted!==head]);touched++;dequeue(replica,entry.path);
     return;
    }
    if(!revert&&!trackedApplied&&blind?.verdict==="stale"&&blind.head!==null){
     const row=head?.operation==="put"?head:{hlc:blind.head.hlc,operation:"put" as const,sha256:blind.head.sha256,bytes:blind.head.bytes,executable:blind.head.executable};
     updates.push([entry.path,{...plain(row),mtimeMs:current?.mtimeMs??entry.mtimeMs,seenMs:current?.seenMs??seenMs},row!==head]);touched++;
     staleActs.push([entry.path,item.sha256,row.hlc,row.sha256??""]);return;
    }
   }
   if(!revert&&entry.kind!=="link"&&item.sha256!==undefined){
    const echo=echoVerdictOf(replica,entry.path,item.sha256,entry.mtimeMs,seenMs);
    if(echo!=="publish"){retry.push(entry.path);echoActs.push([entry.path,echo,item.sha256]);return;}
   }
   if(!revert&&entry.kind!=="link"&&item.sha256!==undefined&&!entry.path.startsWith(".git/")&&!entry.path.startsWith(".cache/f/")){
    const head=replica.manifest.get(entry.path),register=current===undefined?null:{mtimeMs:current.mtimeMs,seenMs:current.seenMs??null};
    const appliedWins=current?.operation==="put"&&current.unverified!==true&&shortSha(current.sha256)!==shortSha(item.sha256)&&runContinuousV1(replica,entry.path);
    const unprovenWould=head?.operation==="put"&&unprovenRevertIsStaleV1(head.sha256??null,item.sha256,item.published===true,register,entry.mtimeMs,entry.mtimeMs<watchingSinceV1(replica))&&replacedByHeadV1(replica,entry.path,item.sha256);
    if(appliedWins&&!trackedApplied&&unprovenWould)stampOverride=true;
    if(!trackedApplied&&!appliedWins&&unprovenWould){
     updates.push([entry.path,{...plain(head),mtimeMs:current?.mtimeMs??entry.mtimeMs,seenMs:current?.seenMs??seenMs},false]);touched++;
     staleActs.push([entry.path,item.sha256,head.hlc,head.sha256??""]);return;
    }
   }
   if(entry.kind!=="link"&&item.sha256!==undefined&&!entry.path.startsWith(".git/")&&!sealed(entry.path)){
    const head=replica.manifest.get(entry.path),blind=blinds.get(entry.path),sameHead=head?.operation==="put"&&shortSha(head.sha256)===shortSha(item.sha256);
    const live=head?.operation==="put"&&replica.manifest.live(replica.book.find(entry.path)??-1)?head:undefined;
    if(!revert&&live!==undefined&&!sameHead){
     const id=replica.book.find(entry.path)!,applied=current?.operation==="put"&&current.unverified!==true,baseSha=applied?current!.sha256!:null,probe=merges.get(entry.path)??{state:"unavailable" as const};
     const olderOf=blind?.older===true||replacedByHeadV1(replica,entry.path,item.sha256);
     const appliedWinsHere=applied&&shortSha(current!.sha256)!==shortSha(item.sha256)&&runContinuousV1(replica,entry.path),rawBefore=fileBeforeApplyV1(parseHlcV1(live.hlc).originId,replica.settings.originId,parseHlcV1(live.hlc).ms,applied?current!.mtimeMs:null,entry.mtimeMs);
     if(appliedWinsHere&&rawBefore&&["old-file","hold"].includes(publishBaseVerdictV1(shortSha(live.sha256)!,baseSha===null?null:shortSha(baseSha),shortSha(item.sha256)!,olderOf?[shortSha(item.sha256)!]:[],applied&&shortSha(current!.sha256)===shortSha(live.sha256),true,probe.state)))stampOverride=true;
     const keptRow=current?.operation==="put"&&current.unverified===true&&current.hlc===live.hlc&&shortSha(current.sha256)===shortSha(live.sha256);const mark=keptRow?keptBaseV1(replica,entry.path,entry.mtimeMs):undefined,tracked=keptRow&&mark!==undefined&&mark.base!==null&&parseHlcV1(live.hlc).originId!==replica.settings.originId,raw=publishBaseVerdictV1(shortSha(live.sha256)!,baseSha===null?null:shortSha(baseSha),shortSha(item.sha256)!,olderOf?[shortSha(item.sha256)!]:[],applied&&shortSha(current!.sha256)===shortSha(live.sha256),appliedWinsHere?false:rawBefore,probe.state),verdict=tracked?"publish" as const:(raw==="hold"||raw==="merge")&&(keptRow||parseHlcV1(live.hlc).originId===replica.settings.originId)?"publish" as const:raw;
     if(tracked&&shortSha(item.sha256)!==shortSha(mark!.base!)){
      const headMs=parseHlcV1(live.hlc).ms,start=runs.get(entry.path),moment=Math.min(headMs,start?parseHlcV1(start).ms:Infinity),older=entry.mtimeMs>=STALE_BASE_POLICY_V1.floorMilliseconds&&entry.mtimeMs+STALE_BASE_POLICY_V1.slackSeconds*1000<moment;
      const standing=contentStandingV1(replica,entry.path,item.sha256,mark!.base,replacedByHeadV1(replica,entry.path,item.sha256)),clash=keptClashVerdictV1(probe.state,"differs",standing,bursts.has(entry.path),older,KEPT_CLASH_POLICY_V1.olderLocalEdit);
      if(clash==="merge"&&probe.merged!==undefined){retry.push(entry.path);mergeActs.push([entry.path,probe.merged,live,item.sha256,live.hlc,{mtimeMs:entry.mtimeMs,bytes:entry.bytes}]);return;}
      if(clash==="on-top"&&standing==="behind")onTopBase=live.sha256;
      if(clash==="burst"){
       if(!burstNoted){
        burstNoted=true;
        const names=[...bursts.keys()].sort(),shown=names.slice(0,3).join(", "),window=KEPT_CLASH_POLICY_V1.burstWindowSeconds;
        noteOnce(replica,`held-back:burst:${entry.mtimeMs}`,{event:"held-back",path:entry.path,reason:"publish-base-burst",hlc:live.hlc,loser:item.sha256,winner:live.sha256,message:`${names.length} files (${shown}) were put back to known older content within ${window} s after the apply (a checkout or restore): they are not published, the bytes of each are kept under lost/ with one ledger record per file and the head replaces them (conflict) / ${names.length} Dateien (${shown}) wurden innerhalb von ${window} s nach dem Anwenden auf bekannten älteren Inhalt zurückgesetzt (ein Checkout oder eine Wiederherstellung): sie werden nicht veröffentlicht, die Bytes jeder Datei liegen unter lost/ mit einem Ledger-Eintrag je Datei und der Stand ersetzt sie (Konflikt)`});
       }
       updates.push([entry.path,{...plain(live),mtimeMs:entry.mtimeMs,seenMs},false]);touched++;
       holdActs.push([entry.path,item.sha256,live,{mtimeMs:entry.mtimeMs,bytes:entry.bytes},"clash"]);
       return;
      }
      if(clash==="replay"){
       updates.push([entry.path,{...plain(live),mtimeMs:entry.mtimeMs,seenMs},false]);touched++;
       holdActs.push([entry.path,item.sha256,live,{mtimeMs:entry.mtimeMs,bytes:entry.bytes},"replay"]);
       return;
      }
      const mine=shortSha(item.sha256)!.slice(0,12),theirs=shortSha(live.sha256)!.slice(0,12),where=lostEventPathV1(live.hlc,entry.path),outcome=clash==="head-stays"?`the head stays, the local bytes are kept under ${where}`:`the local edit is published on top of the head, the head is kept under ${where}`,outcomeDe=clash==="head-stays"?`der Stand bleibt, die lokalen Bytes liegen unter ${where}`:`die lokale Änderung wird auf dem Stand veröffentlicht, der Stand liegt unter ${where}`;
      noteOnce(replica,`held-back:${entry.path}:${mine}:${entry.mtimeMs}:clash`,{event:"held-back",path:entry.path,reason:"publish-base-clash",hlc:live.hlc,loser:item.sha256,winner:live.sha256,lost:where,message:`${entry.path}: the local version ${mine} (written on an older base) and the head ${theirs} of another origin clash and cannot be merged; ${outcome} (conflict) / ${entry.path}: die lokale Fassung ${mine} (auf einer älteren Basis geschrieben) und der Stand ${theirs} eines anderen Ursprungs widersprechen sich und lassen sich nicht zusammenführen; ${outcomeDe} (Konflikt)`});
      if(clash==="head-stays"){
       updates.push([entry.path,{...plain(live),mtimeMs:entry.mtimeMs,seenMs},false]);touched++;
       holdActs.push([entry.path,item.sha256,live,{mtimeMs:entry.mtimeMs,bytes:entry.bytes},"clash"]);
       return;
      }
     }
     if(keptRow&&keptBaseV1(replica,entry.path,entry.mtimeMs)?.base===null&&parseHlcV1(live.hlc).originId!==replica.settings.originId&&keptEditVerdictV1(parseHlcV1(live.hlc).originId,replica.settings.originId,parseHlcV1(live.hlc).ms,runs.get(entry.path)?parseHlcV1(runs.get(entry.path)!).ms:null,entry.mtimeMs,false,STALE_BASE_POLICY_V1.slackSeconds,STALE_BASE_POLICY_V1.floorMilliseconds)==="hold"){
      updates.push([entry.path,{...plain(live),mtimeMs:entry.mtimeMs,seenMs},false]);touched++;
      holdActs.push([entry.path,item.sha256,live,{mtimeMs:entry.mtimeMs,bytes:entry.bytes},"before-head"]);
      return;
     }
     if(verdict==="merge"&&probe.merged!==undefined){retry.push(entry.path);mergeActs.push([entry.path,probe.merged,live,item.sha256,live.hlc,{mtimeMs:entry.mtimeMs,bytes:entry.bytes}]);return;}
     if(verdict!=="publish"&&!ownSuccessorV1(replica,entry.path,item.sha256,item.published===true)){
      const mine=shortSha(item.sha256)!.slice(0,12),theirs=shortSha(live.sha256)!.slice(0,12);
      noteOnce(replica,`held-back:${entry.path}:${mine}`,{event:"held-back",path:entry.path,reason:`publish-base-${verdict}`,hlc:live.hlc,loser:item.sha256,winner:live.sha256,message:verdict==="old-file"?`${entry.path}: ${mine} is an earlier version of the head ${theirs}, not an edit; it is not published, the bytes are kept under lost/ and the head is applied / ${entry.path}: ${mine} ist ein früherer Stand des aktuellen Stands ${theirs}, keine Änderung; er wird nicht veröffentlicht, die Bytes liegen unter lost/ und der aktuelle Stand wird angewendet`:`${entry.path}: ${mine} was written on an unknown or older base and clashes with the head ${theirs}; it is not published, the bytes are kept under lost/ and the head stays (conflict) / ${entry.path}: ${mine} wurde auf einer unbekannten oder älteren Basis geschrieben und widerspricht dem aktuellen Stand ${theirs}; er wird nicht veröffentlicht, die Bytes liegen unter lost/ und der Stand bleibt (Konflikt)`});
      updates.push([entry.path,{...plain(live),mtimeMs:current?.mtimeMs??entry.mtimeMs,seenMs:current?.seenMs??seenMs},false]);touched++;
      staleActs.push([entry.path,item.sha256,live.hlc,live.sha256??""]);return;
     }
    }
   }
   if(!revert&&entry.kind!=="link"&&item.sha256!==undefined&&current?.operation==="put"&&item.sha256!==current.sha256&&jumpPublishVerdictV1(jumps.get(replica)??null,entry.mtimeMs)==="leftover"&&item.published===true){
    updates.push([entry.path,{...plain(current),mtimeMs:entry.mtimeMs,bytes:item.bytes!,seenMs},false]);touched++;
    staleActs.push([entry.path,item.sha256,current.hlc,current.sha256??""]);return;
   }
   const staleByStamp=current?.operation==="put"&&current.unverified!==true&&!keptEditV1(replica,entry.path,entry.mtimeMs)&&staleBaseVerdictV1(Math.min(parseHlcV1(current.hlc).ms,runs.has(entry.path)&&runs.get(entry.path)!==null?parseHlcV1(runs.get(entry.path)!).ms:Infinity),entry.mtimeMs,STALE_BASE_POLICY_V1.slackSeconds,STALE_BASE_POLICY_V1.floorMilliseconds)==="stale";
   if(!revert&&entry.kind!=="link"&&item.sha256!==undefined&&current?.operation==="put"&&item.sha256!==current.sha256&&staleByStamp&&runContinuousV1(replica,entry.path))stampOverride=true;
   if(!revert&&entry.kind!=="link"&&item.sha256!==undefined&&current?.operation==="put"&&item.sha256!==current.sha256&&(echoRecords.get(replica)?.get(entry.path)?.appliedSha256===item.sha256||staleByStamp&&!runContinuousV1(replica,entry.path))&&!ownSuccessorV1(replica,entry.path,item.sha256,item.published===true)){
    updates.push([entry.path,{...plain(current),mtimeMs:entry.mtimeMs,bytes:item.bytes!,seenMs},false]);touched++;
    staleActs.push([entry.path,item.sha256,current.hlc,current.sha256??""]);return;
   }
   if(entry.kind!=="link"&&item.sha256!==undefined&&looseObjectIdV1(entry.path)!==undefined){
    const held=replica.manifest.get(entry.path);
    if(held?.operation==="put"&&held.sha256===item.sha256&&held.bytes===item.bytes){updates.push([entry.path,{hlc:held.hlc,operation:"put",sha256:item.sha256,bytes:item.bytes!,executable:item.executable!,mtimeMs:entry.mtimeMs,seenMs},false]);touched++;return;}
    if(held?.operation==="put"&&item.bytes!==undefined&&item.bytes<=LOOSE_INFLATE_LIMIT_V1&&sound.has(entry.path)){updates.push([entry.path,{hlc:held.hlc,operation:"put",sha256:item.sha256,bytes:item.bytes,executable:item.executable!,mtimeMs:entry.mtimeMs,seenMs},false]);dequeue(replica,entry.path);touched++;return;}
   }
   const companion=packCompanion.exec(entry.path),owner=companion===null?undefined:`${packPrefix}${companion[1]}.pack`;
   if(owner!==undefined&&!packsHere.has(owner)&&replica.files.get(owner)?.operation!=="put"||entry.path===midxPath&&openPacks.length>0){retry.push(entry.path);noteOnce(replica,`blocked:${entry.path}:pack-unpublished`,{event:"blocked",path:entry.path,reason:"pack-unpublished"});return;}
   if(conflictedV1(replica.settings.worktree,entry.path)){noteOnce(replica,`conflict-held:${entry.path}`,{event:"blocked",path:entry.path,reason:"conflict-open"});return;}
   const unverified=current?.operation==="put"&&current.unverified===true;let base=onTopBase??(current?.operation==="put"&&!unverified?current.sha256!:null);
   if(!revert&&entry.kind!=="link"&&item.sha256!==undefined&&base!==null&&!sealed(entry.path)&&!entry.path.startsWith(".git/")&&!entry.path.startsWith(".cache/f/")){
    const id=replica.book.find(entry.path),head=replica.manifest.get(entry.path);
    if(id!==undefined&&head?.operation==="put"&&replica.manifest.live(id)&&staleWriterVerdictV1(replacedContents(replica,id,ringOf(replica,entry.path,head.sha256??null).ring),shortSha(head.sha256)!,shortSha(item.sha256)!,shortSha(base),(seenMs-parseHlcV1(head.hlc).ms)/1000,STALE_WRITER_POLICY_V1.graceSeconds)==="hold"){
     updates.push([entry.path,{...plain(head),mtimeMs:current?.mtimeMs??entry.mtimeMs,seenMs:current?.seenMs??seenMs},false]);touched++;
     staleActs.push([entry.path,item.sha256,head.hlc,head.sha256??""]);return;
    }
   }
   if(item.sha256!==undefined&&entry.kind!=="link"&&!entry.path.startsWith(".git/")&&!entry.path.startsWith(".cache/f/")&&!sealed(entry.path)){
    const manifestHead=replica.manifest.get(entry.path),stored=storeHeads.get(entry.path);
    const over:{hlc:string;sha256:string|null;deleted:string|null}|undefined=manifestHead!==undefined&&manifestHead.operation!=="link"?{hlc:manifestHead.hlc,sha256:manifestHead.operation==="put"?manifestHead.sha256??null:null,deleted:stored?.deleted??null}:stored;
    if(over!==undefined){
     const kind=over.sha256===null?"delete" as const:"put" as const;
     const keptMark=keptBaseV1(replica,entry.path,entry.mtimeMs),kept=keptMark?.base!=null&&current?.operation==="put"&&current.unverified===true&&current.hlc===over.hlc,keptOverDelete=keptEditV1(replica,entry.path,entry.mtimeMs)||keptMark!==undefined,appliedRemoved=keptMark?.base??null;
     const afterDelete=entry.mtimeMs<STALE_BASE_POLICY_V1.floorMilliseconds||entry.mtimeMs>=parseHlcV1(over.hlc).ms;
     const sawDelete=appliedRemoved!==null||(!keptOverDelete&&afterDelete&&current?.operation==="delete"&&current.hlc===over.hlc);
     const verdict=putBaseVerdictV1(kind,base!==null,over.sha256!==null&&shortSha(over.sha256)===shortSha(item.sha256),parseHlcV1(over.hlc).originId===replica.settings.originId,kept,sawDelete);
     const fullHead=manifestHead?.operation==="put"?manifestHead.sha256:stored?.entry?.sha256;
     if(verdict==="head"&&fullHead!==undefined&&fullHead!==null)base=fullHead;
     else if(verdict==="head"&&over.sha256!==null&&over.sha256.length===64)base=over.sha256;
     else if(verdict==="head"){retry.push(entry.path);return;}
     else if(verdict==="deleted"&&(appliedRemoved!==null||over.deleted!==null))base=appliedRemoved??over.deleted;
     else if(verdict==="deleted"&&appliedRemoved===null&&over.deleted===null){}
     else if(verdict==="hold"||verdict==="deleted"){
      const mine=shortSha(item.sha256)!.slice(0,12),theirs=over.sha256===null?"a delete":shortSha(over.sha256)!.slice(0,12);
      noteOnce(replica,`held-back:${entry.path}:${mine}:blind`,{event:"held-back",path:entry.path,reason:"publish-blind-put",hlc:over.hlc,loser:item.sha256,winner:over.sha256??"",message:`${entry.path}: a put without a base over ${theirs} of another origin is refused, the bytes ${mine} are kept under lost/ and recorded and the head replaces the file (conflict) / ${entry.path}: ein Put ohne Basis über ${theirs} eines anderen Ursprungs wird abgelehnt, die Bytes ${mine} liegen unter lost/ und sind festgehalten und der Stand ersetzt die Datei (Konflikt)`});
      if(over.sha256===null){touched++;deleteHolds.push([entry.path,item.sha256,{hlc:over.hlc,operation:"delete"} as FleetManifestEntryV1,{mtimeMs:entry.mtimeMs,bytes:entry.bytes}]);return;}
      const heldHead=manifestHead?.operation==="put"?manifestHead:stored?.entry;
      if(heldHead===undefined){retry.push(entry.path);return;}
      updates.push([entry.path,{...plain(heldHead),mtimeMs:entry.mtimeMs,seenMs},false]);touched++;
      holdActs.push([entry.path,item.sha256,heldHead,{mtimeMs:entry.mtimeMs,bytes:entry.bytes},"clash"]);
      return;
     }
    }
   }
   const hlc=mint(replica);
   if(paths!==undefined&&cold!==true)replica.latency.publish(seenMs-entry.mtimeMs);
   noted.push(entry.path);
   if(entry.kind==="link"){
    events.push({version:1,hlc,operation:"link",path:entry.path,target:entry.target!,base});
    updates.push([entry.path,{hlc,operation:"link",target:entry.target!,mtimeMs:entry.mtimeMs},true]);
   }else{
    if(!replica.settings.modeless&&item.executable===true&&!entry.executable)chmods.push(entry.path);
    if(current?.operation==="put"&&current.sha256!==item.sha256&&!sealed(entry.path)&&!entry.path.startsWith(".git/")){ringOf(replica,entry.path,current.sha256!);ringOf(replica,entry.path,item.sha256!);}
    if(stampOverride){const replaced=replica.manifest.get(entry.path);if(replaced?.operation==="put"&&replaced.sha256!==undefined)overrides.push({path:entry.path,head:replaced,sha256:item.sha256!,hlc,bytes:item.bytes!,base});}
    events.push({version:1,hlc,operation:"put",path:entry.path,sha256:item.sha256!,bytes:item.bytes!,executable:item.executable!,...(kinds?{kind:"file" as const}:{}),...(restoresDeletedV1(replica,entry.path,current,item.sha256!,kinds)?{reassert:true as const}:{}),base});
    updates.push([entry.path,{hlc,operation:"put",sha256:item.sha256!,bytes:item.bytes!,executable:item.executable!,mtimeMs:entry.mtimeMs,seenMs},true]);
    bytes+=item.bytes!;
   }
  });
  await phased(replica,"publish:acts",async()=>{
  for(const [path,sha,head,decided] of deleteHolds){const outcome=await holdOverDeleteV1(replica,path,sha,head,decided);if(outcome!=="held")retry.push(path);}
  deleteHolds.length=0;
  for(const row of overrides){
   try{await recordConflictStoredV1({directory:replica.paths.directory,storeRoot:replica.settings.storeRoot,originId:replica.settings.originId,now:replica.settings.now},{path:row.path,loserOrigin:parseHlcV1(row.head.hlc).originId,loserSha256:row.head.sha256!,loserBytes:row.head.bytes??0,winnerOrigin:replica.settings.originId,winnerHlc:row.hlc,winnerOperation:"put",winnerSha256:row.sha256,baseSha256:row.base,reason:"clash",losing:{file:blobPathV1(replica.settings.storeRoot,row.head.sha256!)}});}
   catch(error){
    const at=events.findIndex(event=>event.hlc===row.hlc);if(at>=0)events.splice(at,1);
    const kept=updates.findIndex(update=>update[0]===row.path&&update[1].hlc===row.hlc);if(kept>=0)updates.splice(kept,1);
    retry.push(row.path);noteOnce(replica,`blocked:${row.path}:ledger`,{event:"blocked",path:row.path,reason:"conflict-ledger",message:`${row.path}: the replaced head could not be recorded (${messageOf(error)}), nothing is published and the path is retried / ${row.path}: der abgelöste Stand konnte nicht festgehalten werden (${messageOf(error)}), nichts wird veröffentlicht und der Pfad wird wiederholt`});
   }
  }
  overrides.length=0;
  for(const [path,verdict,sha] of echoActs)await echoActOn(replica,path,verdict,sha);
  echoActs.length=0;
  for(const [path,sha,base,headSha] of staleActs)await staleBaseActOn(replica,path,sha,base,headSha);
  staleActs.length=0;
  for(const [path,sha,head,decided,kind] of holdActs){
   const outcome=await holdKeptEditV1(replica,path,sha,head,decided,kind);
   if(outcome!=="replaced")retry.push(path);
  }
  holdActs.length=0;
  for(const [path,merged,head,sha,base,decided] of mergeActs)if(await mergeActOnV1(replica,path,merged,head,sha,base,decided)==="changed")retry.push(path);
  mergeActs.length=0;
  for(const [path,hlc] of discards)await rebaselineDiscardV1(replica,path,hlc);
  discards.length=0;
  });
  if(events.length>0){
   const merged:FleetEventV1[]=[];
   try{
    await phased(replica,"publish:home",()=>ensureHome(replica));
    if(cursor>=order.length&&await fleetReadsSetsV1(storeRoot,originId)){
     await settleDeletions();
     for(const path of deletions){const current=replica.files.get(path)!,hlc=mint(replica);merged.push({version:1,hlc,operation:"delete",path,...(kinds?deleteKindV1(current):{}),base:current.operation==="put"?current.sha256!:null});}
     events.push(...merged);
    }
    if(await fleetReadsSetsV1(storeRoot,originId))events.splice(0,events.length,...markSetsV1(events));
    const head=await phased(replica,"publish:append",()=>appendEventsV1(storeRoot,originId,events,journalRepair(replica)));
    recordOutboundHead(replica,head);
    for(const event of events)track(replica,event);
    published+=events.length-merged.length;
    for(const event of merged){setFile(replica,event.path,{hlc:event.hlc,operation:"delete",mtimeMs:0,unverified:true as const});replica.manifest.set(event.path,{hlc:event.hlc,operation:"delete"});noted.push(event.path);}
    deleted+=merged.length;
    if(merged.length>0){deletions.length=0;for(const dir of new Set(merged.map(event=>dirname(absolute(worktree,event.path)))))await prune(replica,dir);}
   }catch(error){
    if(!sharing(error))throw error;
    if(merged.length>0){retry.push(...merged.map(event=>event.path));deletions.length=0;}
    for(const [path,,fresh] of updates)if(fresh)retry.push(path);
    updates.splice(0,updates.length,...updates.filter(update=>!update[2]));
    noteOnce(replica,`blocked:journal:${code(error)}`,{event:"blocked",reason:code(error)});
   }
  }
  for(const [path,state,fresh] of updates){
   setFile(replica,path,state);if(fresh)replica.manifest.set(path,plain(state));
  }
  for(const path of chmods)await chmod(absolute(replica.settings.worktree,path),0o755).catch(error=>{if(!gone(error))throw error;});
  activityV1("persist");
  await phased(replica,"publish:persist",()=>persist(replica,false));
  if(++rounds%8===0){activityV1("settle");settleHeap();}
  activityV1("publish");
  replica.say({event:"progress",stage:"publish",done:cursor,total:order.length});
 }
 await settleDeletions();
 for(let start=0;start<deletions.length;start+=chunkSize*2){
  signal?.throwIfAborted();
  const slice=deletions.slice(start,start+chunkSize*2),events:FleetEventV1[]=[];
  for(const path of slice){
   const current=replica.files.get(path)!,hlc=mint(replica);
   events.push({version:1,hlc,operation:"delete",path,...(kinds?deleteKindV1(current):{}),base:current.operation==="put"?current.sha256!:null});
  }
  let head:FleetHeadV1;
  try{await phased(replica,"publish:home",()=>ensureHome(replica));if(await fleetReadsSetsV1(storeRoot,originId))events.splice(0,events.length,...markSetsV1(events));head=await phased(replica,"publish:append",()=>appendEventsV1(storeRoot,originId,events,journalRepair(replica)));}
  catch(error){
   if(!sharing(error))throw error;
   retry.push(...slice);noteOnce(replica,`blocked:journal:${code(error)}`,{event:"blocked",reason:code(error)});
   continue;
  }
  recordOutboundHead(replica,head);
  for(const event of events)track(replica,event);
  for(const event of events){setFile(replica,event.path,{hlc:event.hlc,operation:"delete",mtimeMs:0,unverified:true as const});replica.manifest.set(event.path,{hlc:event.hlc,operation:"delete"});noted.push(event.path);}
  deleted+=events.length;
  for(const dir of new Set(events.map(event=>dirname(absolute(worktree,event.path)))))await prune(replica,dir);
 }
 replica.hot.noteMany(noted,noted.length,replica.settings.now());
 noteClaimsV1(replica,"published",noted);
 noteEditHealthV1(replica,noted);
 noteViewDirtV1(replica,noted);
 if(published>0||deleted>0)replica.activity++;
 if(published>0)replica.say({event:"published",count:published,bytes});
 if(deleted>0)replica.say({event:"published",stage:"delete",count:deleted});
 if(stagePriority!==undefined&&(stagePriority.settled||!stagePriority.attempted||published>0))await publishStage(replica,signal);
 await phased(replica,"publish:persist",()=>persist(replica,false));
 if(durableHint&&paths!==undefined){
  for(const path of paths)if(replica.queue.has(path))retry.push(path);
  if(requestedDirectories?.size&&replica.queue.size){
   for(const name of replica.queue.keys()){
    for(let parent=parentOf(name);parent!=="";parent=parentOf(parent)){
     if(requestedDirectories.delete(parent))retry.push(parent);
    }
    if(requestedDirectories.size===0)break;
   }
  }
 }
 retireLarge?.();
 if(rebasing&&paths===undefined&&!onlyNewPaths&&retry.length===0&&replica.queue.size===0)await rebaselineLiftV1(replica,rebased);
 return combined({scanned,published,deleted,touched,bytes,retry});
}

const retirements=new WeakMap<ReplicaV1,Set<number>>(),realDirectories=new WeakMap<ReplicaV1,Set<string>>();
const manifestLive=(replica:ReplicaV1,id:number):boolean=>replica.manifest.live(id)&&replica.manifest.operationAt(id)!=="delete";
const holds=(replica:ReplicaV1,id:number):boolean=>replica.files.live(id)&&replica.files.operationAt(id)!=="delete";
export const verifiedDirectories=(replica:ReplicaV1):Set<string>=>{let held=realDirectories.get(replica);if(held===undefined){held=new Set();realDirectories.set(replica,held);}return held;};

/** 🪦️ The live manifest entries this machine has retired under the structural conflict rule: their local register is a delete with the very hlc of the live entry, which the persisted state already carries, so the set is rebuilt from the registers and entries that no longer agree are dropped. */
function retiredIds(replica:ReplicaV1):Set<number>{
 let held=retirements.get(replica);
 if(held===undefined){
  held=new Set();
  for(const id of replica.files.ids())if(replica.files.operationAt(id)==="delete"&&manifestLive(replica,id)&&replica.files.sameHlcAs(replica.manifest,id)){held.add(id);if(replica.queue.hasId(id))replica.queue.parkId(id);}
  retirements.set(replica,held);
 }
 for(const id of [...held])if(!manifestLive(replica,id)||replica.files.operationAt(id)!=="delete"||!replica.files.sameHlcAs(replica.manifest,id))held.delete(id);
 return held;
}

/** ⚖️ Retires a manifest entry that lost the structural conflict rule: the local copy, if there is one, goes to `.cache/f/lost/<winner hlc>/<path>` with an `overwritten` event, the register becomes a delete with the hlc of the retired entry (so the path is neither queued nor published), and a `superseded` event names the winner. */
async function retire(replica:ReplicaV1,id:number,winnerId:number):Promise<void>{
 const {book,manifest}=replica,path=book.name(id),winner=book.name(winnerId),target=absolute(replica.settings.worktree,path);
 if(holds(replica,id)){
  const here=await lstat(target).catch(()=>undefined);
  if(here!==undefined&&!here.isDirectory()){
   await keepLost(replica,path,target,here,manifest.hlcAt(winnerId));
   if(await retrying(()=>unlink(target))===undefined)await prune(replica,dirname(target));
  }
 }
 setFile(replica,path,{hlc:manifest.hlcAt(id),operation:"delete",mtimeMs:0,unverified:true as const});
 retiredIds(replica).add(id);replica.queue.parkId(id);replica.changed.add(queueKey(id));replica.dirty=true;replica.noted.delete(`blocked:${path}`);
 const key=clashKeyV1(path),other=clashKeyV1(winner);
 replica.say({event:"superseded",path,hlc:manifest.hlcAt(id),winner,reason:key===other?"case-collision":other.startsWith(`${key}/`)?"directory-replaces-file":"file-replaces-directory"});
}

const insideSliceIds=8192;

/** 🔎️ Finds, among the live local entries that are no delete in `ids`, those that lie below one of the directories with the folded names `wanted`, and files them under that name in `found` (a name nothing lies below gets an empty list, so that it is not scanned again). The folded name of the entry is the only string made per entry. */
function scanInsideV1(replica:ReplicaV1,ids:Int32Array,wanted:ReadonlySet<string>,found:Map<string,number[]>):void{
 const {book,files}=replica;
 for(const key of wanted)if(!found.has(key))found.set(key,[]);
 for(const id of ids){
  if(files.operationAt(id)==="delete")continue;
  const key=clashKeyV1(book.name(id));
  for(let cut=key.lastIndexOf("/");cut>0;cut=key.lastIndexOf("/",cut-1)){const parent=key.slice(0,cut);if(wanted.has(parent))found.get(parent)!.push(id);}
 }
}

/** 🔤️ Puts every list of `found` in the order of the folded names of its entries, the order in which the rule has always met them. */
function sortInsideV1(replica:ReplicaV1,found:Map<string,number[]>):void{
 const {book}=replica;
 for(const [key,list] of found){
  if(list.length<2)continue;
  const named=list.map(id=>({id,key:clashKeyV1(book.name(id))}));
  named.sort((left,right)=>left.key<right.key?-1:left.key>right.key?1:0);
  found.set(key,named.map(item=>item.id));
 }
}

const settledClashes=new WeakMap<ReplicaV1,Readonly<{items:Int32Array<ArrayBuffer>;files:number;manifest:number;folds:number}>>();

/** 🕸️ Applies the structural conflict rule (`retiredV1`) to the queue and to this machine's tree: the rivals of an entry are the live manifest entries that clash with it, found through the queued and retired entries (indexed by fold key), the local registers (`folds`) and the ancestors in the manifest. A queued entry that loses is retired without being materialised; a queued winner retires the local copies of its older rivals first, so that the later writes never meet them; a retired entry whose winner is gone is queued again. Returns the ids that still have to be materialised. */
async function settleClashes(replica:ReplicaV1,items:Int32Array<ArrayBuffer>):Promise<Int32Array<ArrayBuffer>>{
 const {book,manifest,files,folds}=replica,retired=retiredIds(replica);
 if(items.length===0&&retired.size===0)return items;
 const before={items,files:files.writes,manifest:manifest.writes,folds:folds.writes},cached=settledClashes.get(replica),noRetirements=retired.size===0;
 const sameCatalog=(proof:typeof before)=>proof.files===files.writes&&proof.manifest===manifest.writes&&proof.folds===folds.writes;
 if(noRetirements&&cached!==undefined&&sameCatalog(cached)&&cached.items.length===items.length&&items.every((id,at)=>id===cached.items[at]))return items;
 const keys=new Map<number,string>(),byKey=new Map<string,number[]>(),below=new Map<string,number[]>(),rivals=new Map<number,number[]>(),beaten=new Map<number,number|undefined>(),turn=yieldingV1();
 const push=(map:Map<string,number[]>,key:string,id:number):void=>{const list=map.get(key);if(list===undefined)map.set(key,[id]);else list.push(id);};
 const enrol=(id:number):void=>{
  const key=clashKeyV1(book.name(id));
  keys.set(id,key);push(byKey,key,id);
  for(let cut=key.lastIndexOf("/");cut>0;cut=key.lastIndexOf("/",cut-1))push(below,key.slice(0,cut),id);
 };
 for(const id of items){if(manifestLive(replica,id))enrol(id);await turn();}
 for(const id of retired){if(!keys.has(id))enrol(id);await turn();}
 const inside=new Map<string,number[]>(),wanted=new Set([...keys.values()].filter(key=>files.foldedBelow(key)>0));
 if(wanted.size>0){
  const ids=files.ids();
  for(let from=0;from<ids.length;from+=insideSliceIds){scanInsideV1(replica,ids.subarray(from,from+insideSliceIds),wanted,inside);await turn();}
  sortInsideV1(replica,inside);
 }
 const rivalsOf=(id:number):number[]=>{
  const known=rivals.get(id);
  if(known!==undefined)return known;
  const path=book.name(id),key=keys.get(id)??clashKeyV1(path),found=new Set<number>();
  const take=(other:number|undefined):void=>{if(other!==undefined&&other!==id&&manifestLive(replica,other)&&clashV1(path,book.name(other)))found.add(other);};
  for(const other of byKey.get(key)??[])take(other);
  const local=folds.find(path);
  if(local!==undefined)take(book.find(local));
  for(let cut=path.lastIndexOf("/");cut>0;cut=path.lastIndexOf("/",cut-1)){
   const prefix=path.slice(0,cut),near=folds.find(prefix);
   take(book.find(prefix));
   if(near!==undefined)take(book.find(near));
  }
  for(let cut=key.lastIndexOf("/");cut>0;cut=key.lastIndexOf("/",cut-1))for(const other of byKey.get(key.slice(0,cut))??[])take(other);
  for(const other of below.get(key)??[])take(other);
  if(files.foldedBelow(key)>0){
   if(!inside.has(key)){scanInsideV1(replica,files.ids(),new Set([key]),inside);sortInsideV1(replica,inside);}
   for(const other of inside.get(key)??[])take(other);
  }
  const list=[...found];
  rivals.set(id,list);
  return list;
 };
 const ranked=(id:number)=>({path:book.name(id),hlc:manifest.hlcAt(id)});
 const winnerOf=(id:number):number|undefined=>{
  if(beaten.has(id))return beaten.get(id);
  const mine=ranked(id);
  let winner:number|undefined;
  for(const other of rivalsOf(id))if(outranksV1(ranked(other),mine)&&winnerOf(other)===undefined){winner=other;break;}
  beaten.set(id,winner);
  return winner;
 };
 const remaining:number[]=[],former=[...retired];
 for(const id of items){
  await turn();
  if(retired.has(id))continue;
  if(!manifestLive(replica,id)){remaining.push(id);continue;}
  const winner=winnerOf(id);
  if(winner!==undefined){await retire(replica,id,winner);continue;}
  remaining.push(id);
  for(const other of rivalsOf(id))if(holds(replica,other)&&!retired.has(other)&&outranksV1(ranked(id),ranked(other)))await retire(replica,other,id);
 }
 for(const id of former){
  await turn();
  if(!retired.has(id)||winnerOf(id)!==undefined)continue;
  retired.delete(id);files.clearId(id);replica.changed.add(filesKey(id));replica.dirty=true;
  enqueueId(replica,id);remaining.push(id);
 }
 if(noRetirements&&retired.size===0&&remaining.length===items.length&&sameCatalog(before)){settledClashes.set(replica,before);return items;}
 settledClashes.delete(replica);
 return Int32Array.from(remaining);
}

type Applied=Readonly<{applied:number;dropped:number;kept:readonly string[];full:boolean}>;

type QueueCooldown=Readonly<{hlc:string;operation:FleetManifestEntryV1["operation"];until:number;attempts:number}>;
const cooling=new WeakMap<ReplicaV1,Map<string,QueueCooldown>>();

const orphanIndexMilliseconds=600_000,packBackoffFirstMilliseconds=500,packBackoffCapMilliseconds=30_000,packWaits=new WeakMap<ReplicaV1,{until:number;step:number;size:number}>();

/** 🧱️ Tells whether every object file the fleet holds is here: nothing under `.git/objects` is still queued as a put and every pack index of the manifest has its `.pack` (put in the manifest and applied here). Deletions under `.git/objects` wait for this, so a repack that replaces packs never leaves a machine with the old packs gone and the new one not arrived. A pack index whose pack the manifest does not hold as a put (never published, or deleted) and that is older than ten minutes is an orphan and holds nothing back: otherwise one lost pack event would keep every deletion under `.git/objects` queued for ever, and with it the queue of every origin and every checkpoint. */
function packsComplete(replica:ReplicaV1):boolean{
 const {manifest,files,queue,book}=replica;
 for(const id of queue.snapshot())if(manifest.operationAt(id)!=="delete"&&book.name(id).startsWith(objectsPrefix))return false;
 for(const id of book.packIndexIds()){
  if(manifest.operationAt(id)!=="put")continue;
  const path=book.name(id);
  const pack=book.find(`${path.slice(0,-4)}.pack`);
  if(pack!==undefined&&manifest.operationAt(pack)==="put"){if(files.live(pack))continue;return false;}
  if(replica.settings.now()-parseHlcV1(manifest.entryAt(id).hlc).ms>=orphanIndexMilliseconds)continue;
  return false;
 }
 return true;
}

const smallSharedBytes=1_048_576;

/** 🩹 Compares the disk with the registers for every shared `.git` path (`HEAD`, `packed-refs`, `refs/**`, `objects/**`) and queues what the fleet holds but the disk lacks or holds differently: a missing file of any of them, a pack file (`objects/pack/**`) of another size, a `HEAD`, `packed-refs` or ref file of another content when the disk still equals what this machine applied (a local change that is not published yet is left alone). Loose objects are checked for existence only: another git may compress the same object differently. Returns how many paths it queued; the next follow materialises them from the store. */
type GitMetadataRead=<T>(read:()=>Promise<T>)=>Promise<T>;
export async function healGitV1(replica:ReplicaV1,signal?:AbortSignal,metadata?:GitMetadataRead):Promise<number>{
 let count=0;
 for(const id of replica.manifest.ids()){
  const path=gitHealPathV1(replica,id);
  if(path!==undefined&&await healGitPathV1(replica,id,path,signal,metadata))count++;
 }
 return count;
}

/** 🗺️ Selects the same shared Git metadata and object puts as immediate repair. */
function gitHealPathV1(replica:ReplicaV1,id:number):string|undefined{
 if(replica.manifest.operationAt(id)!=="put"||replica.queue.hasId(id))return;
 const path=replica.book.name(id);
 if((path===".git/HEAD"||path===".git/packed-refs"||path.startsWith(".git/refs/")||path.startsWith(objectsPrefix))&&sharedV1(path,false,replica.ignore))return path;
}

/** 🔎️ Repairs one eligible leaf under its current replica turn. */
async function healGitPathV1(replica:ReplicaV1,id:number,path:string,signal?:AbortSignal,metadata:GitMetadataRead=read=>read()):Promise<boolean>{
 const {manifest,files,settings}=replica;
 signal?.throwIfAborted();
 const target=absolute(settings.worktree,path),info=await metadata(()=>lstat(target).catch(()=>undefined));
 signal?.throwIfAborted();
 const entry=manifest.entryAt(id);
 let bad=info===undefined&&!await absorbLooseV1(replica,path,signal);
 if(info!==undefined&&info.isFile()){
  if(path.startsWith(packPrefix))bad=info.size!==entry.bytes;
  else if(!path.startsWith(objectsPrefix)&&info.size<=smallSharedBytes&&files.live(id)&&entry.sha256!==undefined){
   const hash=(await hashFileV1(target)).sha256;
   signal?.throwIfAborted();
   bad=hash!==entry.sha256&&hash===files.entryAt(id).sha256;
  }
 }
 if(!bad)return false;
 forget(replica,path);enqueueId(replica,id);
 return true;
}

type GitHealSweepV1={next:number;end:number;queued:number};
const gitHealSliceRows=2048;

/** 🧹️ Continues a healthy sweep in ID order without a full table snapshot or work left outside the turn. */
async function healGitSliceV1(replica:ReplicaV1,sweep:GitHealSweepV1,signal:AbortSignal,metadata?:GitMetadataRead):Promise<boolean>{
 const first=sweep.next,end=Math.min(sweep.end,first+gitHealSliceRows),started=performance.now();
 while(sweep.next<end){
  signal.throwIfAborted();
  const id=sweep.next,path=gitHealPathV1(replica,id);
  if(path!==undefined&&await healGitPathV1(replica,id,path,signal,metadata))sweep.queued++;
  sweep.next++;
  if((path!==undefined||((sweep.next-first)&63)===0)&&performance.now()-started>=sweepSliceMilliseconds)break;
 }
 return sweep.next===sweep.end;
}

const applyGuards=new WeakMap<ReplicaV1,ReturnType<typeof createApplyGuardV1>>();

/** 💽️ The disk guard of a replica's apply rounds, created once: the ordinary apply and the set gate ask it whether the volume has room. */
export function applyGuardOfV1(replica:ReplicaV1):ReturnType<typeof createApplyGuardV1>{
 let guard=applyGuards.get(replica);
 if(guard===undefined){guard=createApplyGuardV1({directory:replica.settings.worktree,now:replica.settings.now,...replica.settings.space===undefined?{}:{read:replica.settings.space}});applyGuards.set(replica,guard);}
 return guard;
}
const inboundHolds=new WeakMap<ReplicaV1,Readonly<{pending:()=>boolean;sliceMilliseconds:number}>>();

/** ⏱️ Lets the inbound work of this replica give way: while `pending` says local changes wait for publication, new files from the store are written for at most `sliceMilliseconds` per turn (default `Publish.inboundSliceMilliseconds`), the rest stays queued.
 * @see ./🧬️schema/🔣️.json */
export function holdInboundForPublishV1(replica:ReplicaV1,pending:()=>boolean,sliceMilliseconds:number=schema.definitions.Publish.const.inboundSliceMilliseconds):void{inboundHolds.set(replica,{pending,sliceMilliseconds});}

/** ⏱️ The inbound slice of a turn that starts with `queued` entries waiting: `sliceMilliseconds` normally, `Publish.backlogSliceMilliseconds` while at least `Publish.backlogEntries` wait (on a machine whose people and agents edit all day the pending-edit flag is never off, so the slice of two seconds per turn would never drain a backlog of hundreds of thousands; local edits then wait one such slice longer at most).
 * @see ./🧬️schema/🔣️.json `Publish` */
export const inboundSliceV1=(queued:number,sliceMilliseconds:number):number=>queued>=schema.definitions.Publish.const.backlogEntries?Math.max(sliceMilliseconds,schema.definitions.Publish.const.backlogSliceMilliseconds):sliceMilliseconds;

/** 🚦️ Whether the inbound work of a turn that ran `elapsedMilliseconds` gives way: local changes wait and the slice is used up. */
export const inboundYieldsV1=(elapsedMilliseconds:number,sliceMilliseconds:number,pending:boolean):boolean=>pending&&elapsedMilliseconds>=sliceMilliseconds;

/** 🐢️ Whether local changes pending since `pendingSince` (undefined: none) are a publish lag at `now`. */
export const publishLagV1=(pendingSince:number|undefined,now:number,lagMilliseconds:number=schema.definitions.Publish.const.lagMilliseconds):boolean=>pendingSince!==undefined&&now-pendingSince>=lagMilliseconds;

export async function applyQueue(replica:ReplicaV1,signal:AbortSignal|undefined,stage?:string):Promise<Applied>{
 replica.applying++;
 try{
  signal?.throwIfAborted();
  await stagedPuts.get(replica)?.sweep(replica.settings.now(),(path,put)=>stagedPutCurrent(replica,path,put));
  return await applyQueueWork(replica,signal,stage);
 }finally{
  replica.applying--;
  if(signal?.aborted)await stagedPuts.get(replica)?.clear();
 }
}

/** 🧩️ Applies author stage registers through their existing Git object and index custody checks. */
async function applyStage(replica:ReplicaV1,signal:AbortSignal|undefined,hydrateStageObjects?:()=>Promise<void>):Promise<void>{
 const head=authorHeads.get(replica);
 if(head===null||head!==undefined&&behind(replica.cursors[indexHost(replica).archivist],head))return;
 try{await applyIndexV1(indexHost(replica),signal,hydrateStageObjects);}
 catch(error){if(signal?.aborted)throw error;noteOnce(replica,`error:git:${messageOf(error)}`,{event:"error",stage:"git",message:messageOf(error)});}
}

/** 🧬️ Applies the queue in this order: the files of the daemon's own module first (a backlog of ten thousand entries must never hold back the code that repairs the backlog), then the Git stage inputs, then the rest of the worktree. */
/** 🔀️ The Git stage apply that runs behind the turn that started it: on a repository of hundreds of thousands of files it takes minutes, and no local edit may wait for it. */
const candidateOffsets=new WeakMap<ReplicaV1,number>();

/** 🔁️ How many vanished-file candidates one publish round checks with `lstat` (a rotating window): a walk that did not see hundreds of thousands of known files does not hold the round for all of them. */
export const CANDIDATES_PER_ROUND_V1=2000;

const stageApplies=new WeakMap<ReplicaV1,Promise<void>>(),stageDetached=new WeakSet<ReplicaV1>();

async function applyQueueWork(replica:ReplicaV1,signal:AbortSignal|undefined,stage?:string):Promise<Applied>{
 const concurrency=replica.settings.concurrency===1?1:Math.max(replica.settings.concurrency,APPLY_CONCURRENCY_V1),waiting=packWaits.get(replica),paused=waiting!==undefined&&replica.settings.now()<waiting.until&&replica.queue.size===waiting.size;
 let items=replica.queue.snapshot().filter(id=>!(replica.book.hasPrefix(id,indexRealmBytes)&&indexRealmV1(replica.book.name(id)))&&!(paused&&replica.manifest.operationAt(id)==="delete"&&replica.book.hasPrefix(id,objectsBytes)));
 if(paused&&items.length===0){await applyStage(replica,signal);return {applied:0,dropped:0,kept:[],full:false};}
 if(stage===undefined&&items.length>APPLY_TAKE_V1){
  items=applyOrderV1(items,id=>replica.book.name(id),replica.manifest.ms,replica.manifest.counter,APPLY_TAKE_V1,id=>replica.book.hasPrefix(id,packBytes)?0:replica.book.hasPrefix(id,objectsBytes)?3:replica.book.hasPrefix(id,gitBytes)?2:undefined);
 }
 const taken=items.length;
 if(stage===undefined)await phased(replica,"apply:absorb",()=>absorbQueuedLooseV1(replica,ABSORB_BUDGET_MILLISECONDS_V1,signal));
 verifiedDirectories(replica).clear();
 const kept:string[]=[],appliedPaths:string[]=[];
 await phased(replica,"apply:resolutions",()=>tendResolutionsV1(replica)).catch(error=>{if(signal?.aborted)throw error;noteOnce(replica,`error:resolve:${messageOf(error)}`,{event:"error",stage:"resolve",message:messageOf(error)});});
 try{items=Int32Array.from(await phased(replica,"apply:sets",()=>gateSetsV1(replica,[...items],signal,inboundHolds.get(replica)?.pending()===true?(inboundHolds.get(replica)?.sliceMilliseconds??0)>0?"one":"all":"none")));}
 catch(error){if(signal?.aborted)throw error;noteOnce(replica,`error:sets:${messageOf(error)}`,{event:"error",stage:"sets",message:messageOf(error)});}
 try{items=await phased(replica,"apply:clashes",()=>settleClashes(replica,items));}
 catch(error){if(signal?.aborted)throw error;noteOnce(replica,`error:clash:${messageOf(error)}`,{event:"error",stage:"clash",message:messageOf(error)});}
 const stageInputs={removals:[] as number[],creations:[] as number[]},worktree={removals:[] as number[],creations:[] as number[]},later:number[]=[],otherObjects:number[]=[];
 const worktreeRetries:{id:number;due:number;deleted:boolean}[]=[];
 const host=indexHost(replica),pending=host.pending(),stageObjects=stageObjectsForApplyV1(host,pending),stagedPaths=new Set<string>();
 for(const path of pending.keys())if(path.startsWith(INDEX_PREFIX_V1))stagedPaths.add(path.slice(INDEX_PREFIX_V1.length));
 const cooldowns=cooling.get(replica),now=replica.settings.now();
 for(const id of items){
  const path=replica.book.name(id),operation=replica.manifest.operationAt(id),deleted=operation==="delete",stageInput=path.startsWith(".git/")||stagedPaths.has(path);
  if(!stageInput&&stage===undefined){
   const wait=cooldowns?.get(path);
   if(wait!==undefined&&wait.operation===operation&&wait.hlc===replica.manifest.hlcAt(id)){
    if(wait.until>now)continue;
    if(path!==".gitignore"){worktreeRetries.push({id,due:wait.until,deleted});continue;}
   }
  }
  if(path.startsWith(objectsPrefix)){
   if(deleted){later.push(id);continue;}
   if(stageObjects!==undefined&&!stageObjects.has(path)){otherObjects.push(id);continue;}
  }
  const group=stageInput?stageInputs:worktree;
  (deleted?group.removals:group.creations).push(id);
 }
 if(worktreeRetries.length>schema.definitions.Queue.const.maximumWorktreeRetriesPerTurn)worktreeRetries.sort((a,b)=>a.due-b.due).length=schema.definitions.Queue.const.maximumWorktreeRetriesPerTurn;
 for(const {id,deleted} of worktreeRetries)(deleted?worktree.removals:worktree.creations).push(id);
 let applied=0,dropped=0,done=0;
 const turnStarted=performance.now(),hold=inboundHolds.get(replica);
 let begun=0,cut=false;
 const attempt=(incomingWorktree:boolean)=>async(id:number):Promise<void>=>{
  if(stage===undefined&&begun++>0&&performance.now()-turnStarted>replica.settings.applyMilliseconds){cut=true;return;}
  if(incomingWorktree&&hold!==undefined&&inboundYieldsV1(performance.now()-turnStarted,inboundSliceV1(replica.queue.size,hold.sliceMilliseconds),hold.pending()))return;
  const path=replica.book.name(id),entry=replica.manifest.entryAt(id),cool=cooling.get(replica)??new Map<string,QueueCooldown>(),prior=cool.get(path),wait=prior?.hlc===entry.hlc&&prior.operation===entry.operation?prior:undefined;
  cooling.set(replica,cool);
  if(wait!==undefined&&replica.settings.now()<wait.until)return;
  let outcome:Outcome;
  let timedOut=false;
  try{outcome=await boundApplyStepV1(applyPhaseOf(replica),"apply:materialise",()=>materialise(replica,path,entry,incomingWorktree,signal),undefined,replica.settings.stepScheduler);}
  catch(error){
   if(signal?.aborted)throw error;
   if(error instanceof ApplyStepTimeoutV1){timedOut=true;noteOnce(replica,`${APPLY_STALL_POLICY_V1.stepFailureKind}:${path}`,{event:"error",path,message:error.message});}
   else if(sharing(error))noteOnce(replica,`blocked:${path}`,{event:"blocked",path,reason:code(error)});
   else if(code(error)==="ENAMETOOLONG"){noteOnce(replica,`skipped:${path}`,{event:"skipped",path,reason:"too-long"});dequeue(replica,path);dropped++;return;}
   else noteOnce(replica,`error:${path}:${messageOf(error)}`,{event:"error",path,message:messageOf(error)});
   outcome="queued";
  }
  if(outcome==="queued"&&(timedOut||replica.noted.has(`blocked:${path}`)||replica.noted.has(`blob-wanted:${path}`))){const attempts=(wait?.attempts??0)+1;cool.set(path,{hlc:entry.hlc,operation:entry.operation,attempts,until:replica.settings.now()+Math.min(30_000,250*2**attempts)});}
  else cool.delete(path);
  if(outcome==="applied"){
   const pending=replica.queue.hasId(id);
   applied++;appliedPaths.push(path);if(parseHlcV1(entry.hlc).ms>=replica.startedMs)replica.latency.apply(replica.settings.now()-parseHlcV1(entry.hlc).ms);resolved(replica,`blocked:${path}`);dequeue(replica,path);
   if(pending&&!signal?.aborted)replica.beat();
  }
  else if(outcome==="dropped"){dropped++;dequeue(replica,path);}
  else if(outcome==="kept"){kept.push(path);dequeue(replica,path);}
  if(stage!==undefined&&++done%200===0)replica.say({event:"progress",stage,done,total:items.length});
 };
 const work=attempt(false),worktreeWork=attempt(true);
 const hydrateOtherObjects=async():Promise<void>=>{
  if(otherObjects.length===0)return;
  await pool(otherObjects,concurrency,work,signal);
  otherObjects.length=0;
 };
 const codePrefix=`${bootModuleRelativeV1}/`,codeIds=(ids:number[]):number[]=>{const code:number[]=[];let kept=0;for(const id of ids){if(replica.book.name(id).startsWith(codePrefix))code.push(id);else ids[kept++]=id;}ids.length=kept;return code;};
 const codeRemovals=codeIds(worktree.removals),codeCreations=codeIds(worktree.creations);
 await phased(replica,"apply:code",async()=>{await pool(codeRemovals,concurrency,worktreeWork,signal);await pool(codeCreations,concurrency,worktreeWork,signal);});
 const largeWork:{id:number;run:(id:number)=>Promise<void>}[]=[];
 for(const [ids,run] of [[stageInputs.creations,work],[worktree.creations,worktreeWork]] as const){const {small,large}=splitLargeV1(ids,replica.manifest.bytes,APPLY_LARGE_BYTES_V1);ids.length=0;ids.push(...small);for(const id of large)largeWork.push({id,run});}
 await phased(replica,"apply:stage-inputs",async()=>{await pool(stageInputs.removals,concurrency,work,signal);await pool(stageInputs.creations,concurrency,work,signal);});
 const stageApply=async():Promise<void>=>{
  await phased(replica,"apply:stage",()=>applyStage(replica,signal,otherObjects.length===0?undefined:hydrateOtherObjects));
  await phased(replica,"apply:objects",()=>hydrateOtherObjects());
 };
 if(stage!==undefined||!stageDetached.has(replica))await stageApply();
 else if(!stageApplies.has(replica)){
  const running=stageApply().catch(error=>{if(!signal?.aborted)noteOnce(replica,`error:stage-apply:${messageOf(error)}`,{event:"error",stage:"git",message:messageOf(error)});}).finally(()=>{stageApplies.delete(replica);replica.activity++;});
  stageApplies.set(replica,running);
 }
 await phased(replica,"apply:removals",()=>pool(worktree.removals,concurrency,worktreeWork,signal));
 const diskGuard=applyGuardOfV1(replica);
 const guardedWork=async(id:number):Promise<void>=>{
  const verdict=await diskGuard.check(replica.manifest.bytes[id]??0);
  if(verdict.short){noteOnce(replica,"blocked:disk-short",{event:"blocked",reason:"disk-short",message:verdict.message,count:worktree.creations.length});return;}
  resolved(replica,"blocked:disk-short");
  await worktreeWork(id);
 };
 if(worktree.creations.length===0||!(await phased(replica,"apply:disk",()=>diskGuard.check())).short)await phased(replica,"apply:creations",async()=>{const {fresh,edits}=createdBeforeEditsV1(worktree.creations,id=>replica.files.get(replica.book.name(id)));await pool(fresh,concurrency,guardedWork,signal);await pool(edits,concurrency,guardedWork,signal);});
 else noteOnce(replica,"blocked:disk-short",{event:"blocked",reason:"disk-short",message:(await diskGuard.check()).message,count:worktree.creations.length});
 if(largeWork.length>0&&performance.now()-turnStarted<replica.settings.applyMilliseconds)await phased(replica,"apply:large",()=>pool(largeWork.slice(0,1),1,item=>item.run(item.id),signal));
 if(later.length>0){
  if(packsComplete(replica)){packWaits.delete(replica);await pool(later,concurrency,work,signal);}
  else{
   const step=Math.min(packBackoffCapMilliseconds,(packWaits.get(replica)?.step??packBackoffFirstMilliseconds/2)*2);
   packWaits.set(replica,{until:replica.settings.now()+step,step,size:replica.queue.size});
   noteOnce(replica,"blocked:objects:pack-incomplete",{event:"blocked",reason:"pack-incomplete",count:later.length});
  }
 }else if(!paused)packWaits.delete(replica);
 if(stage!==undefined)replica.say({event:"progress",stage,done:items.length,total:items.length});
 if(applied>0){replica.activity++;replica.hot.noteMany(appliedPaths,applied,replica.settings.now());noteClaimsV1(replica,"applied",appliedPaths);noteViewDirtV1(replica,appliedPaths);replica.say({event:"applied",count:applied});}
 return {applied:applied+takeSetsAppliedV1(replica),dropped,kept,full:cut||taken>=APPLY_TAKE_V1};
}

/** 🪞️ What the last apply of each path replaced and applied (the echo-revert hold reads it), the paths whose publish is held and the paths whose applied content is written back over the disk.
 * @see ../🎣️tiers/🧬️schema/🔣️.json */
export const echoRecords=new WeakMap<ReplicaV1,Map<string,EchoRecordV1>>(),echoHeld=new WeakMap<ReplicaV1,Map<string,string>>(),echoRestores=new WeakMap<ReplicaV1,Set<string>>();

export const histories=new WeakMap<ReplicaV1,Map<number,ContentEventV1[]>>(),stales=new WeakMap<ReplicaV1,Map<number,string>>(),savedHistory=new WeakMap<ReplicaV1,{dirty:boolean;at:number}>(),historyDepth=6,historyPaths=20_000,historySaved=1000,historySaveMilliseconds=30_000,historyMemo="stale.history";

type PathRingV1={head:string|null;ring:string[]};
export const rings=new WeakMap<ReplicaV1,Map<string,PathRingV1>>(),savedRing=new WeakMap<ReplicaV1,{dirty:boolean;at:number}>(),jumps=new WeakMap<ReplicaV1,number|null>(),ringMemo="recent.hashes";

/** 🗃️ The recent-hash ring of one path: the contents its head replaced, oldest first, bounded by the schema policy (newest `paths` paths in memory, `depth` contents each) and kept in the replica state. A path whose head moved since the last look (an apply, an own publish) pushes the content it replaced.
 * @see ../🎣️tiers/🧬️schema/🔣️.json `RecentHashRingPolicy` */
function ringOf(replica:ReplicaV1,path:string,head:string|null):PathRingV1{
 let table=rings.get(replica);
 if(table===undefined){table=new Map();rings.set(replica,table);}
 const found=table.get(path)??{head:null,ring:[]};
 if(head!==null&&found.head!==null&&found.head!==head){found.ring=ringPushV1(found.ring,found.head,RECENT_HASH_RING_POLICY_V1.depth);markRing(replica);}
 if(head!==null&&found.head!==head){found.head=head;markRing(replica);}
 table.delete(path);table.set(path,found);
 if(table.size>RECENT_HASH_RING_POLICY_V1.paths)table.delete(table.keys().next().value!);
 return found;
}
function markRing(replica:ReplicaV1):void{
 const saved=savedRing.get(replica);
 savedRing.set(replica,{dirty:true,at:saved?.at??0});
}

/** 🗃️ The contents the head of a path replaced, oldest first, as short hashes: the ring (learned only when an incoming event looked at the path) followed by every content the history of the path saw before the head, own publishes and applies included, so a head that moved several times between two looks still has every content it left behind in the evidence. */
/** 🪜️ Whether local content is the newer work of this origin: the head of the path is our own put and the content is neither published before nor one the head replaced. Such content is never stale. */
function ownSuccessorV1(replica:ReplicaV1,path:string,sha256:string,published:boolean):boolean{
 const head=replica.manifest.get(path),id=replica.book.find(path);
 if(published||head?.operation!=="put"||head.sha256===undefined||path.startsWith(".git/")||path.startsWith(".cache/f/")||parseHlcV1(head.hlc).originId!==replica.settings.originId||shortSha(head.sha256)===shortSha(sha256))return false;
 return id===undefined||!replacedContents(replica,id,ringOf(replica,path,head.sha256).ring).includes(shortSha(sha256)!);
}

function replacedContents(replica:ReplicaV1,id:number,ring:readonly string[]):string[]{
 const seen=ring.map(item=>shortSha(item)!),headAt=replica.manifest.hlcAt(id),head=shortSha(replica.manifest.shaAt(id));
 for(const item of histories.get(replica)?.get(id)??[])if(item.hlc<headAt&&item.sha256!==null&&!item.sha256.startsWith("link ")&&item.sha256!==head&&seen.at(-1)!==item.sha256)seen.push(item.sha256);
 return seen;
}

/** 🧬️ Whether `sha256` is a content the head of `path` replaced (ring and history, `replacedContents`): an untracked local file of such a content is an old copy of the head's ancestry, not an edit, so an apply overwrites it (twin of `is_base` in the Rust `put`). */
export function replacedByHeadV1(replica:ReplicaV1,path:string,sha256:string):boolean{
 const id=replica.book.find(path);
 if(id===undefined||!replica.manifest.live(id)||replica.manifest.operationAt(id)!=="put"||sealed(path)||path.startsWith(".git/"))return false;
 return replacedContents(replica,id,ringOf(replica,path,replica.manifest.shaAt(id)).ring).includes(shortSha(sha256)!);
}

/** 🪦️ Whether this put restores a content its path held before this replica applied the delete of it: the explicit `reassert` marker tells every receiver that the publisher saw the delete, so `deletedPutVerdictV1` does not hold the restore. */
function restoresDeletedV1(replica:ReplicaV1,path:string,current:StateEntry|undefined,sha256:string,kinds:boolean):boolean{
 if(!kinds||current?.operation!=="delete")return false;
 const id=replica.book.find(path);
 return id!==undefined&&(histories.get(replica)?.get(id)??[]).some(past=>past.sha256!==null&&shortSha(past.sha256)===shortSha(sha256));
}

/** 🗃️ Holds the incoming puts that republish an older content of their path on an older base (`ringVerdictV1`): they are not applied, their audit row (origin, hlc, path, content, base, head) is appended to `.cache/f/held-stale.jsonl` and a `stale-put-held` finding names the path. Nothing is dropped: the content stays in the store. */
function holdStalePuts(replica:ReplicaV1,origin:string,events:readonly FleetEventV1[]):FleetEventV1[]{
 const kept:FleetEventV1[]=[],by=(stamp:string):string=>stamp.split("-").slice(2).join("-"),batch=new Map<string,string|null>();
 const keep=(event:FleetEventV1):void=>{kept.push(event);if(event.operation==="put"||event.operation==="delete")batch.set(event.path,event.operation==="put"?shortSha(event.sha256)!:null);};
 const audit=(event:FleetEventV1,head:string,reason?:string):void=>{
  try{
   mkdirSync(join(replica.settings.worktree,".cache","f"),{recursive:true});
   appendFileSync(join(replica.settings.worktree,".cache","f","held-stale.jsonl"),`${JSON.stringify({version:1,wallMs:replica.settings.now(),origin,hlc:event.hlc,path:event.path,sha256:event.sha256,base:event.base??null,head,...reason===undefined?{}:{reason}})}\n`);
  }catch{}
  noteOnce(replica,`stale-put-held:${event.path}:${event.hlc}`,{event:"stale-put-held",path:event.path,origin,hlc:event.hlc,reason:"stale-put-held",loser:event.sha256,message:`held=${shortSha(event.sha256)} base=${shortSha(event.base)} head=${head==="delete"?"delete":shortSha(head)}`});
 };
 for(const event of events){
  const id=event.operation==="put"&&event.sha256!==undefined&&!sealed(event.path)&&!event.path.startsWith(".git/")?replica.book.find(event.path):undefined;
  if(id!==undefined&&event.reassert===true){
   const here=batch.has(event.path)?batch.get(event.path)!:replica.manifest.live(id)&&replica.manifest.operationAt(id)==="put"?shortSha(replica.manifest.shaAt(id)):null;
   if(here!==null&&here!==shortSha(event.sha256)){
    audit(event,here,"echo");
    noteOnce(replica,`echo-refused:${event.path}:${event.hlc}`,{event:"echo-refused",path:event.path,origin,hlc:event.hlc,reason:"echo-refused",loser:event.sha256,message:`echo=${shortSha(event.sha256)} base=${shortSha(event.base)} head=${here.slice(0,12)}`});
    continue;
   }
   if(batch.get(event.path)===null){keep(event);continue;}
  }
  if(id!==undefined&&replica.manifest.operationAt(id)==="delete"&&replica.manifest.hlcAt(id)<event.hlc){
   const past=(histories.get(replica)?.get(id)??[]).some(item=>item.sha256!==null&&shortSha(item.sha256)===shortSha(event.sha256));
   if(deletedPutVerdictV1(past,shortSha(event.base)===null,by(replica.manifest.hlcAt(id))===origin,event.reassert===true)!=="hold"){keep(event);continue;}
   audit(event,"delete");
   continue;
  }
  if(id===undefined||!replica.manifest.live(id)||replica.manifest.operationAt(id)!=="put"||replica.manifest.hlcAt(id)>=event.hlc){keep(event);continue;}
  const head=replica.manifest.shaAt(id),state=ringOf(replica,event.path,head),seen=replacedContents(replica,id,state.ring);
  if(ringVerdictV1(seen,shortSha(head)!,shortSha(event.sha256)!,shortSha(event.base))==="hold"){audit(event,head);continue;}
  if(staleWriterVerdictV1(seen,shortSha(head)!,shortSha(event.sha256)!,shortSha(event.base),(parseHlcV1(event.hlc).ms-parseHlcV1(replica.manifest.hlcAt(id)).ms)/1000,STALE_WRITER_POLICY_V1.graceSeconds)==="hold"){audit(event,head,"stale-writer");continue;}
  keep(event);
 }
 return kept;
}

type HeldRowV1=Readonly<{hlc:string;path:string;sha256:string|null;base:string|null;head:string|null}>;
type HeldLedgerV1={fast:Map<string,Set<string>>;fastOffset:number};
const heldLedgers=new WeakMap<ReplicaV1,HeldLedgerV1>();

function heldLedgerOf(replica:ReplicaV1):HeldLedgerV1{
 let state=heldLedgers.get(replica);
 if(state===undefined){state={fast:new Map(),fastOffset:0};heldLedgers.set(replica,state);}
 return state;
}

const heldLedgerFile=(replica:ReplicaV1):string=>join(replica.settings.worktree,".cache","f","held-stale.jsonl");

/** 🧾️ The held puts and deletes (`sha256` null) of the ledger from `offset` on (a released row is no hold) and the offset after the last whole line. */
function readHeldRowsV1(file:string,offset:number):Readonly<{rows:HeldRowV1[];end:number}>{
 const rows:HeldRowV1[]=[];
 let size:number;
 try{size=statSync(file).size;}catch{return {rows,end:offset};}
 const from=offset>size?0:offset,buffer=Buffer.alloc(size-from);
 const handle=openSync(file,"r");
 try{readSync(handle,buffer,0,buffer.length,from);}finally{closeSync(handle);}
 const last=buffer.lastIndexOf(10);
 if(last<0)return {rows,end:from};
 for(const line of buffer.subarray(0,last+1).toString("utf8").split("\n")){
  if(line==="")continue;
  let row:Record<string,unknown>;
  try{row=JSON.parse(line) as Record<string,unknown>;}catch{continue;}
  const deleting=row.operation==="delete";
  if((row.operation!==undefined&&row.operation!=="put"&&!deleting)||row.reason==="released"||typeof row.hlc!=="string"||typeof row.path!=="string"||(!deleting&&typeof row.sha256!=="string"))continue;
  rows.push({hlc:row.hlc,path:row.path,sha256:deleting?null:row.sha256 as string,base:typeof row.base==="string"?row.base:null,head:typeof row.head==="string"?row.head:null});
 }
 return {rows,end:from+last+1};
}

/** 🧾️ Whether `base` is the content of a put this receiver holds as a proven fast-forward of `path` (`heldFastForwardV1`; a row without a recorded head, written before the head was recorded, is judged against the head the path has now: its base still being the head proves that nothing was published in between): the ledger is read once and then from where it ended. Twin of `base_is_held`. */
export function baseIsHeldV1(replica:ReplicaV1,path:string,base:string|null|undefined):boolean{
 if(base===null||base===undefined)return false;
 const state=heldLedgerOf(replica),{rows,end}=readHeldRowsV1(heldLedgerFile(replica),state.fastOffset);
 state.fastOffset=end;
 for(const row of rows){
  const entry=replica.manifest.get(row.path),head=row.head??(entry?.operation==="put"?entry.sha256??null:null);
  if(row.sha256===null||!heldFastForwardV1(row.base,head))continue;
  let held=state.fast.get(row.path);
  if(held===undefined){held=new Set();state.fast.set(row.path,held);}
  held.add(row.sha256);
 }
 const held=state.fast.get(path);
 return held===undefined?false:base.length===64?held.has(base):[...held].some(each=>each.startsWith(base));
}

function auditHeld(replica:ReplicaV1,row:Readonly<Record<string,unknown>>):void{
 try{
  mkdirSync(join(replica.settings.worktree,".cache","f"),{recursive:true});
  appendFileSync(join(replica.settings.worktree,".cache","f","held-stale.jsonl"),`${JSON.stringify({version:1,wallMs:replica.settings.now(),...row})}\n`);
 }catch{}
}

/** 🔓️ Splits the events of an origin the publish gate holds into what stays held and what is released (`heldReleaseVerdictV1`): a put that is not a stale tree (written on the head or on an own line of the origin that contains the head, with content that is neither the head nor older) is released and applied like any other put, the stale puts and every delete, link and Git object stay held and are audited in `.cache/f/held-stale.jsonl` (reason `publish-held`); the genuine work of a level-0 worker is not lost. */
/** 🔓️ The held-origin rule of a fold of the whole store (a rebuild of a corrupt or missing state, a join): see `HeldFoldV1`. */
export function heldFoldV1(replica:ReplicaV1):HeldFoldV1{
 return {isHeld:async origin=>origin!==replica.settings.originId&&!(await publishGateOf(replica,origin)).verdict.admit,release:(origin,events)=>partitionHeldV1(replica,origin,events).release};
}

const HELD_LINE_DEPTH_V1=16,HELD_LINES_V1=100_000,heldLines=new WeakMap<ReplicaV1,Map<string,string[]>>();

function partitionHeldV1(replica:ReplicaV1,origin:string,events:readonly FleetEventV1[]):Readonly<{release:FleetEventV1[];held:number}>{
 const release:FleetEventV1[]=[],lines=heldLines.get(replica)??new Map<string,string[]>(),running=new Map<string,string>();
 heldLines.set(replica,lines);
 let held=0;
 for(const event of events){
  const plain=event.operation==="put"&&event.sha256!==undefined&&!sealed(event.path)&&!event.path.startsWith(".git/");
  const id=plain?replica.book.find(event.path):undefined,released=plain?running.get(event.path):undefined,head=released!==undefined?released:id!==undefined&&replica.manifest.live(id)&&replica.manifest.operationAt(id)==="put"?replica.manifest.shaAt(id):null;
  const ring=plain&&head!==null?ringOf(replica,event.path,head).ring:[];
  const key=`${origin}\0${event.path}`,own=lines.get(key),chain=head!==null&&event.base!==undefined&&event.base!==null&&own!==undefined&&own.includes(event.base)&&own.includes(head);
  if(event.sha256!==undefined){if(lines.size>=HELD_LINES_V1)lines.clear();const line=[...own??[],event.sha256];lines.set(key,line.length>HELD_LINE_DEPTH_V1?line.slice(-HELD_LINE_DEPTH_V1):line);}
  if(plain&&heldReleaseVerdictV1(ring,head,event.sha256!,event.base??null,chain)==="release"){if(head!==null&&head!==event.sha256){ringOf(replica,event.path,head);ringOf(replica,event.path,event.sha256!);}running.set(event.path,event.sha256!);release.push(event);continue;}
  held++;
  if(!event.path.startsWith(".git/"))auditHeld(replica,{origin,hlc:event.hlc,path:event.path,operation:event.operation,sha256:event.sha256??null,base:event.base??null,head,reason:"publish-held"});
 }
 return {release,held};
}

/** 🔓️ Applies the puts a release sweep queued in `.cache/f/release-queue.jsonl` (one `{origin,event}` row per line, written by the quarantine tool for events the publish gate had held): they enter like any other event of that origin (conflict-aware, the older-copy and ring rules still apply) and every row is audited as `released`. */
const absentAt=new WeakMap<ReplicaV1,number>(),absentOffset=new WeakMap<ReplicaV1,number>();

/** 🕳️ Looks after the live manifest puts the tree lacks and the local state never held (`absentHeadVerdictV1`): those of a held origin are counted (neutral, the publish-held finding names them), those with their blob are queued through the normal apply path, those without a blob raise a bilingual `manifest-absent` finding; a delete is never published for them. At most `limit` paths per call (a rotating window), at most once a minute. */
export async function reconcileAbsentV1(replica:ReplicaV1,limit:number=256,everyMilliseconds:number=60_000):Promise<Readonly<{held:number;materialised:number;missing:number}>>{
 const now=replica.settings.now(),report={held:0,materialised:0,missing:0};
 if(now-(absentAt.get(replica)??-Infinity)<everyMilliseconds)return report;
 absentAt.set(replica,now);
 const ids:number[]=[];
 for(const id of replica.manifest.ids()){
  if(replica.manifest.operationAt(id)!=="put"||!replica.manifest.live(id)||replica.queue.hasId(id))continue;
  const path=replica.book.name(id);
  if(replica.files.get(path)===undefined&&sourcePathV1(path)&&!indexRealmV1(path))ids.push(id);
 }
 if(ids.length===0)return report;
 const from=(absentOffset.get(replica)??0)%ids.length,window=ids.length<=limit?ids:[...ids.slice(from,from+limit),...ids.slice(0,Math.max(0,from+limit-ids.length))];
 absentOffset.set(replica,from+limit);
 for(const id of window){
  const path=replica.book.name(id),entry=replica.manifest.get(path);
  if(entry===undefined||await lstat(absolute(replica.settings.worktree,path)).then(()=>true,()=>false))continue;
  const origin=entry.hlc.split("-").slice(2).join("-");
  if(origin===replica.settings.originId)continue;
  const admitted=(await publishGateOf(replica,origin)).verdict.admit,blobPresent=entry.sha256!==undefined&&await stat(blobPathV1(replica.settings.storeRoot,entry.sha256)).then(()=>true,()=>false),verdict=absentHeadVerdictV1(entry.operation,admitted,blobPresent);
  if(verdict==="held")report.held++;
  else if(verdict==="materialise"){enqueueId(replica,id);report.materialised++;}
  else if(verdict==="finding"){report.missing++;noteOnce(replica,`manifest-absent:${path}`,{event:"error",origin,path,message:`The manifest holds ${path} (${origin}) but the tree lacks it and its blob ${entry.sha256?.slice(0,12)} is not in the store. / Das Manifest enthält ${path} (${origin}), der Baum nicht, und der Blob ${entry.sha256?.slice(0,12)} liegt nicht im Store.`});}
 }
 return report;
}

async function drainReleases(replica:ReplicaV1):Promise<void>{
 const file=join(replica.settings.worktree,".cache","f","release-queue.jsonl"),taking=`${file}.${process.pid}.taking`;
 try{renameSync(file,taking);}catch{return;}
 const byOrigin=new Map<string,FleetEventV1[]>();
 for(const line of readFileSync(taking,"utf8").split("\n")){
  if(line==="")continue;
  try{
   const row=JSON.parse(line) as {origin?:unknown;event?:unknown};
   if(typeof row.origin!=="string"||!isEventV1(row.event)||(row.event as FleetEventV1).operation!=="put")continue;
   const list=byOrigin.get(row.origin)??[];list.push(row.event as FleetEventV1);byOrigin.set(row.origin,list);
  }catch{}
 }
 for(const [origin,events] of byOrigin){
  ingest(replica,origin,await quarantineIncomingV1(replica,origin,await refuseRetiredPuts(replica,origin,events)));
  for(const event of events)auditHeld(replica,{origin,hlc:event.hlc,path:event.path,operation:event.operation,sha256:event.sha256??null,base:event.base??null,reason:"released"});
 }
 rmSync(taking,{force:true});
}

/** 🪢 Writes the recent-hash ring into the local state memo, at most every `saveSeconds` unless `force`: the newest `saved` paths. */
function keepRing(replica:ReplicaV1,force:boolean):void{
 const saved=savedRing.get(replica),table=rings.get(replica);
 if(saved===undefined||!saved.dirty||table===undefined)return;
 const now=replica.settings.now();
 if(!force&&now-saved.at<RECENT_HASH_RING_POLICY_V1.saveSeconds*1000)return;
 const rows:[string,string|null,string[]][]=[];
 for(const [path,state] of [...table].slice(-RECENT_HASH_RING_POLICY_V1.saved))rows.push([path,state.head,state.ring]);
 replica.memo.set(ringMemo,encoder.encode(JSON.stringify({version:1,paths:rows})));replica.memoDirty.add(ringMemo);
 if(force)replica.dirty=true;
 savedRing.set(replica,{dirty:false,at:now});
}

function restoreRing(replica:ReplicaV1):void{
 const raw=replica.memo.get(ringMemo);
 if(raw!==undefined)try{
  const value=JSON.parse(Buffer.from(raw).toString("utf8")) as {version:number;paths:[string,string|null,string[],string[]?][]};
  if(value.version===1&&Array.isArray(value.paths)){
   const table=new Map<string,PathRingV1>();
   for(const [path,head,ring] of value.paths)if(typeof path==="string"&&path.isWellFormed()&&(head===null||typeof head==="string")&&Array.isArray(ring)&&ring.every(item=>typeof item==="string"))table.set(path,{head,ring:ring.slice(-RECENT_HASH_RING_POLICY_V1.depth)});
   rings.set(replica,table);savedRing.set(replica,{dirty:false,at:replica.settings.now()});
  }
 }catch{}
 const jump=replica.memo.get(JUMP_POLICY_V1.memo);
 if(jump!==undefined){const at=Number(Buffer.from(jump).toString("utf8"));jumps.set(replica,Number.isSafeInteger(at)?at:null);}
}

/** 🧳️ Remembers that the replica adopted a snapshot now: files written before it are leftovers of the old tree and are never published (`jumpPublishVerdictV1`). */
function noteJump(replica:ReplicaV1):void{
 const at=replica.settings.now();
 jumps.set(replica,at);replica.memo.set(JUMP_POLICY_V1.memo,encoder.encode(String(at)));replica.memoDirty.add(JUMP_POLICY_V1.memo);
}

export const shortSha=(value:string|null|undefined):string|null=>value==null?null:value.slice(0,32);
const contentOf=(event:FleetEventV1):string|null=>event.operation==="put"?shortSha(event.sha256):event.operation==="link"?`link ${event.target}`:null;

/** 🕰️ Remembers one content event of a path for the stale rule: its hlc, the content it leaves and its `base`, the newest `historyDepth` events of each of the newest `historyPaths` paths. A path without history is seeded with the manifest entry it holds, so the events that follow have a predecessor. The memory is a cache of journal events and is kept with the local state (`stale.history`); a replica that lost it decides from the events it still reads. */
function track(replica:ReplicaV1,event:FleetEventV1):void{
 if(sealed(event.path)||event.path.startsWith(".git/"))return;
 let held=histories.get(replica);
 if(held===undefined){held=new Map();histories.set(replica,held);}
 const id=replica.book.intern(event.path),list=held.get(id)??[];
 if(list.length===0&&replica.manifest.live(id)){
  const prior=replica.manifest.operationAt(id)!,hlc=replica.manifest.hlcAt(id);
  if(prior!=="delete"&&hlc!==event.hlc)list.push({hlc,sha256:prior==="put"?shortSha(replica.manifest.shaAt(id)):`link ${replica.manifest.targets.get(id)}`,base:null});
 }
 if(list.some(item=>item.hlc===event.hlc))return;
 list.push({hlc:event.hlc,sha256:contentOf(event),base:shortSha(event.base),...event.reassert===true?{reassert:true as const}:{}});
 list.sort((left,right)=>left.hlc<right.hlc?-1:left.hlc>right.hlc?1:0);
 if(list.length>historyDepth)list.splice(0,list.length-historyDepth);
 held.delete(id);held.set(id,list);
 if(held.size>historyPaths)held.delete(held.keys().next().value!);
 savedHistory.set(replica,{dirty:true,at:savedHistory.get(replica)?.at??0});
}

/** 🪢 Writes the stale-rule memory into the local state memo, at most every 30 s unless `force`: the newest 1000 paths. */
function keepHistory(replica:ReplicaV1,force:boolean):void {
 const saved=savedHistory.get(replica),held=histories.get(replica);
 if(saved===undefined||!saved.dirty||held===undefined)return;
 const now=replica.settings.now();
 if(!force&&now-saved.at<historySaveMilliseconds)return;
 const rows:[string,ContentEventV1[]][]=[];
 for(const [id,list] of [...held].slice(-historySaved))rows.push([replica.book.name(id),list]);
 replica.memo.set(historyMemo,encoder.encode(JSON.stringify({version:1,paths:rows})));replica.memoDirty.add(historyMemo);
 if(force)replica.dirty=true;
 savedHistory.set(replica,{dirty:false,at:now});
}

function restoreHistory(replica:ReplicaV1):void {
 const raw=replica.memo.get(historyMemo);
 if(raw===undefined)return;
 try{
  const value=JSON.parse(Buffer.from(raw).toString("utf8")) as {version:number;paths:[string,ContentEventV1[]][]};
  if(value.version!==1||!Array.isArray(value.paths))return;
  const held=new Map<number,ContentEventV1[]>();
  for(const [path,list] of value.paths)if(typeof path==="string"&&Array.isArray(list)&&path.isWellFormed())held.set(replica.book.intern(path),list.filter(item=>typeof item?.hlc==="string"&&(item.sha256===null||typeof item.sha256==="string")&&(item.base===null||typeof item.base==="string")).slice(-historyDepth));
  histories.set(replica,held);savedHistory.set(replica,{dirty:false,at:replica.settings.now()});
 }catch{}
}

function ingest(replica:ReplicaV1,origin:string,events:readonly FleetEventV1[],adopting=false):void{
 const wall=replica.settings.now(),accepted:FleetEventV1[]=[];
 for(const event of origin===replica.settings.originId||adopting?events:holdStalePuts(replica,origin,events)){
  try{replica.clock=mergeClockV1(replica.clock,event.hlc,wall);accepted.push(event);}
  catch{replica.say({event:"clock-refused",origin,hlc:event.hlc,path:event.path});}
 }
 for(const event of accepted)track(replica,event);
 settleReadV1(replica,origin,accepted);
 for(const event of foldEventsV1(replica.manifest,accepted)){
  const id=replica.book.intern(event.path);
  stales.get(replica)?.delete(id);
  const stale=event.operation==="put"&&!adopting&&!event.path.startsWith(".git/")?staleRepublishV1(histories.get(replica)?.get(id)??[],event.hlc):undefined;
  if(stale?.winner!=null){
   let marks=stales.get(replica);
   if(marks===undefined){marks=new Map();stales.set(replica,marks);}
   marks.set(id,stale.winner);
  }
  if(!replica.files.live(id)||!replica.files.sameHlcAs(replica.manifest,id))enqueueId(replica,id);
 }
 replica.dirty=true;
}

/** 🧺️ How many blobs of the queue an attestation names (`Attestation.queue.blobs`). */
/** 🛒️ How many queued paths change the checkout (`queue.checkout` of the attestation): the queue without the paths below `.git/` and the virtual index realm (twin of `Replica::checkout` of the Rust engine). */
export function queuedCheckoutV1(replica:ReplicaV1):number{
 let count=0;
 for(const path of replica.queue.keys())if(checkoutPathV1(path))count++;
 return count;
}

const queuedBlobsLimit=256;

/** 🧺️ The blobs of the queued puts this replica has not applied yet, the stranded heads first and then in path order, at most `queuedBlobsLimit`: the attestation carries them (`queue.blobs`) so the compaction of the store keeps what a worker still has to apply (twin of `Replica::queue_blobs` of the Rust engine). */
export function queuedBlobsV1(replica:ReplicaV1):readonly string[]{
 const first:string[]=[],rest:string[]=[],seen=new Set<string>(),late=stranded.get(replica);
 for(const path of replica.queue.keys()){
  if(indexRealmV1(path))continue;
  const entry=replica.manifest.get(path);
  if(entry?.operation!=="put"||entry.sha256===undefined||seen.has(entry.sha256))continue;
  seen.add(entry.sha256);
  if(late?.has(path)===true)first.push(entry.sha256);else if(rest.length<queuedBlobsLimit)rest.push(entry.sha256);
 }
 return [...first,...rest].slice(0,queuedBlobsLimit);
}

const rejudgePauses=new WeakMap<ReplicaV1,number>();

const blobStored=(storeRoot:string,sha256:string):Promise<boolean>=>stat(blobPathV1(storeRoot,sha256)).then(()=>true,()=>false);

/** 🩹️ Judges again the heads whose blob nobody supplies (the want stayed unanswered for `REJUDGE_POLICY_V1.waitMilliseconds` and the blob is not in the store): the newest snapshot and then the journals are read for the entries of those paths, `rejudgeVerdictV1` picks the newest later entry whose blob is in the store, and that entry goes through `ingest`, the ordinary fold, so it becomes the head like any other entry; a path without such an entry stays unappliable and wanted. At most `REJUDGE_POLICY_V1.paths` paths per pass, one pass per `passPauseMilliseconds`. Returns how many paths were judged and how many entries were adopted (twin of `Replica::rejudge_step` of the Rust engine).
 * @see ../🎣️tiers/🧬️schema/🔣️.json `RejudgePolicy` */
export async function rejudgeStrandedV1(replica:ReplicaV1,signal?:AbortSignal):Promise<Readonly<{judged:number;adopted:number}>>{
 const {storeRoot}=replica.settings,now=replica.settings.now(),held=stranded.get(replica);
 if(held===undefined||held.size===0||now<(rejudgePauses.get(replica)??0))return {judged:0,adopted:0};
 const heads=new Map<string,string>();
 for(const [path,row] of held){
  if(heads.size>=REJUDGE_POLICY_V1.paths)break;
  const entry=replica.manifest.get(path);
  if(now-row.since<REJUDGE_POLICY_V1.waitMilliseconds||entry?.operation!=="put"||entry.hlc!==row.hlc||await blobStored(storeRoot,row.sha256))continue;
  heads.set(path,row.hlc);
 }
 if(heads.size===0)return {judged:0,adopted:0};
 const found=new Map<string,FleetEventV1[]>(),take=(event:FleetEventV1):void=>{
  const head=heads.get(event.path);
  if(event.operation!=="put"||head===undefined||event.hlc<=head)return;
  const list=found.get(event.path)??[];
  found.set(event.path,list);
  list.push(event);
 };
 const collector={get:():undefined=>undefined,set:(path:string,entry:FleetManifestEntryV1):void=>{take({version:1,hlc:entry.hlc,operation:entry.operation,path,...(entry.sha256===undefined?{}:{sha256:entry.sha256}),...(entry.bytes===undefined?{}:{bytes:entry.bytes}),...(entry.executable===undefined?{}:{executable:entry.executable}),base:null});}};
 const target={...replica.cursors},snapshot=await readNewestSnapshotV1(storeRoot,undefined,()=>collector).catch(()=>undefined);
 const reaches=(to:FleetCursorV1,end:FleetCursorV1):boolean=>to.segment>end.segment||(to.segment===end.segment&&to.bytes>=end.bytes);
 for(const origin of await listOriginsV1(storeRoot)){
  const to=target[origin];
  if(to===undefined)continue;
  let from:FleetCursorV1=snapshot?.cursors[origin]??{segment:0,bytes:0};
  for(;;){
   signal?.throwIfAborted();
   const spans=await readEventSpansV1(storeRoot,origin,from,undefined,undefined,5000,signal).catch(error=>{if(signal?.aborted)throw error;return undefined;});
   if(spans===undefined||spans.events.length===0)break;
   let cut=false;
   spans.events.forEach((event,index)=>{if(cut)return;if(!reaches(to,spans.ends[index]!)){cut=true;return;}take(event);});
   if(cut||!reaches(to,spans.cursor)||(spans.cursor.segment===from.segment&&spans.cursor.bytes===from.bytes))break;
   from=spans.cursor;
  }
 }
 let adopted=0;
 for(const [path,headHlc] of heads){
  const events=found.get(path)??[],candidates=await Promise.all(events.map(async event=>({hlc:event.hlc,present:await blobStored(storeRoot,event.sha256!)})));
  const verdict=rejudgeVerdictV1(headHlc,false,now-held.get(path)!.since,candidates);
  if(verdict.verdict!=="adopt")continue;
  const event=events.find(row=>row.hlc===verdict.hlc)!;
  abandonBlob(replica,path);
  ingest(replica,event.hlc.split("-").slice(2).join("-"),[event],true);
  adopted++;
 }
 rejudgePauses.set(replica,replica.settings.now()+REJUDGE_POLICY_V1.passPauseMilliseconds);
 return {judged:heads.size,adopted};
}

async function adoptSnapshot(replica:ReplicaV1,origin:string|undefined,heads?:ReadonlyMap<string,FleetHeadV1|undefined>):Promise<boolean>{
 const {storeRoot,originId,compaction}=replica.settings,newest=(await listSnapshotsV1(storeRoot))[0];
 if(newest===undefined)return false;
 const useful=(cursors:Readonly<Record<string,FleetCursorV1>>):boolean=>origin!==undefined?cursors[origin]!==undefined&&cursorAheadV1(cursors[origin]!,replica.cursors[origin]):heads!==undefined&&snapshotSavesV1(replica.cursors,cursors,heads,originId,compaction.catchUpEvents);
 if(!useful(newest.cursors))return false;
 const staged=new CompactTableV1(replica.book,false),snapshot=await readNewestSnapshotV1(storeRoot,undefined,()=>{staged.clear();return staged;});
 if(snapshot===undefined||!useful(snapshot.cursors))return false;
 try{replica.clock=mergeClockV1(replica.clock,snapshot.hlc,replica.settings.now());}catch{replica.say({event:"clock-refused",origin:origin??"",hlc:snapshot.hlc});}
 for(const id of staged.ids()){
  const entry=staged.entryAt(id);
  if(!winsV1(entry.hlc,replica.manifest.live(id)?replica.manifest.hlcAt(id):undefined))continue;
  replica.manifest.write(id,entry);
  if(!replica.files.live(id)||!replica.files.sameHlcAs(replica.manifest,id))enqueueId(replica,id);
 }
 for(const id of replica.manifest.ids()){
  if(staged.live(id)||replica.manifest.operationAt(id)==="delete"||!expiredHorizonV1(replica.manifest.hlcAt(id),snapshot.hlc))continue;
  replica.manifest.write(id,{hlc:snapshot.hlc,operation:"delete"});
  if(!replica.files.live(id)||!replica.files.sameHlcAs(replica.manifest,id))enqueueId(replica,id);
 }
 for(const [other,cursor] of Object.entries(snapshot.cursors))if(other!==originId&&cursorAheadV1(cursor,replica.cursors[other]))replica.cursors[other]=cursor;
 replica.dirty=true;noteJump(replica);
 replica.say({event:"progress",stage:origin===undefined?"jump":"rejoin",origin:origin??"",done:staged.size,total:staged.size});
 return true;
}

const jumpTried=new WeakMap<ReplicaV1,number>(),jumpRetryMilliseconds=30_000;

async function jumpIfFar(replica:ReplicaV1,heads:ReadonlyMap<string,FleetHeadV1|undefined>):Promise<void>{
 const {compaction,originId}=replica.settings,now=replica.settings.now();
 if(!compaction.automatic||now-(jumpTried.get(replica)??-Infinity)<jumpRetryMilliseconds||estimateEventsBehindV1(replica.cursors,heads,originId)<compaction.catchUpEvents)return;
 jumpTried.set(replica,now);
 try{await adoptSnapshot(replica,undefined,heads);}catch(error){noteOnce(replica,`jump:${messageOf(error)}`,{event:"error",stage:"jump",message:messageOf(error)});}
}

export type Spans=Awaited<ReturnType<typeof readEventSpansV1>>;
export type Admitted=Readonly<{events:readonly FleetEventV1[];cursor:FleetCursorV1|undefined;late:FleetEventV1|undefined}>;

export function admit(read:Spans,after:FleetCursorV1|undefined,wall:number):Admitted{
 const stop=read.events.findIndex(event=>parseHlcV1(event.hlc).ms>wall+futureMilliseconds);
 if(stop<0)return {events:read.events,cursor:read.cursor,late:undefined};
 return {events:read.events.slice(0,stop),cursor:stop===0?after:read.ends[stop-1],late:read.events[stop]};
}

export function skew(late:FleetEventV1,origin:string,wall:number):Omit<ReplicaEventV1,"version">{
 return {event:"clock-skew",origin,hlc:late.hlc,path:late.path,seconds:Math.ceil((parseHlcV1(late.hlc).ms-wall)/1000)};
}

const originLists=new WeakMap<ReplicaV1,Readonly<{at:number;list:readonly string[]}>>();

async function originsOf(replica:ReplicaV1):Promise<readonly string[]>{
 const known=originLists.get(replica),now=replica.settings.now();
 if(known!==undefined&&now-known.at<Math.max(250,replica.settings.pollMilliseconds*8))return known.list;
 const list=await listOriginsV1(replica.settings.storeRoot);
 originLists.set(replica,{at:now,list});
 return list;
}

const audited=new WeakMap<ReplicaV1,number>(),auditMilliseconds=10_000,followBudgetMilliseconds=500,sliceEvents=1024;
const behind=(cursor:FleetCursorV1|undefined,head:FleetHeadV1):boolean=>cursor===undefined||cursor.segment<head.segment||(cursor.segment===head.segment&&cursor.bytes<head.bytes);
export const aheadOf=(left:FleetHeadV1,right:FleetHeadV1):boolean=>left.segment>right.segment||(left.segment===right.segment&&left.bytes>right.bytes);

async function followHeads(replica:ReplicaV1,origins:readonly string[],signal?:AbortSignal):Promise<Map<string,FleetHeadV1|undefined>>{
 const {storeRoot,concurrency}=replica.settings,flat=await readFlatHeadsV1(storeRoot).catch(()=>new Map<string,FleetHeadV1>()),now=Date.now(),audit=now-(audited.get(replica)??0)>=auditMilliseconds,heads=new Map<string,FleetHeadV1|undefined>(),polled:string[]=[];
 if(audit)audited.set(replica,now);
 for(const origin of origins){
  const hint=flat.get(origin);
  if(hint!==undefined&&!audit)heads.set(origin,hint);else polled.push(origin);
 }
 await pool(polled,concurrency,async origin=>{
  try{
   const head=await readHeadV1(storeRoot,origin),hint=flat.get(origin);
   heads.set(origin,head!==undefined&&hint!==undefined&&aheadOf(hint,head)?hint:head??hint);
  }catch(error){
   if(signal?.aborted)throw error;
   noteOnce(replica,`error:${origin}:${messageOf(error)}`,{event:"error",origin,message:messageOf(error)});
  }
 },signal);
 return heads;
}

const upgrading=new WeakSet<ReplicaV1>();

/** 🛰️ Moves a daemon whose code is not the newest sealed snapshot of the store onto that snapshot: content addressed and complete by construction, so the churn of the live tree never matters. Once per daemon, only for a snapshot sealed after the daemon started; the record `newer-code.json` carries the snapshot digest. */
const upgradeCheckedAt=new WeakMap<ReplicaV1,number>(),upgradeSightings=new WeakMap<ReplicaV1,Readonly<{digest:string;sinceMs:number}>|undefined>();
function upgradeToSnapshot(replica:ReplicaV1,runningDigest:string):void{
 if(upgrading.has(replica)||recovering.has(replica)||!replica.settings.newerCode)return;
 const nowMs=Date.now();
 upgrading.add(replica);
 void import("./🆕️newer-code/🟦️.ts").then(async module=>{
  if(!module.upgradeCheckDueV1(upgradeCheckedAt.get(replica),nowMs)){upgrading.delete(replica);return;}
  upgradeCheckedAt.set(replica,nowMs);
  const {worktree,storeRoot,originId,groupId}=replica.settings,bootSource=process.env.SEMIO_FLEET_BOOT_SOURCE,source:"worktree"|"snapshot"|"store"=bootSource===undefined||bootSource===""||bootSource==="worktree"?"worktree":bootSource==="store"?"store":"snapshot";
  const sealedMs=source==="worktree"?undefined:await module.runningSealedMsV1(worktree,storeRoot,runningDigest),candidate=await module.upgradeCandidateV1(storeRoot,runningDigest,replica.startedMs,{source,...sealedMs===undefined?{}:{sealedMs}});
  const decision=module.snapshotUpgradeVerdictV1(upgradeSightings.get(replica),candidate?.digest,Date.now(),replica.startedMs);
  upgradeSightings.set(replica,decision.seen);
  if(candidate===undefined||decision.verdict!=="upgrade"){upgrading.delete(replica);return;}
  const options={worktree,storeRoot,originId,groupId},paths={worktree,storeRoot};
  let adopted:string|null=null;
  await module.recoverNewerCodeV1({originId,reason:`snapshot-upgrade: ${runningDigest.slice(0,12)} -> ${candidate.digest.slice(0,12)}`,snapshot:()=>adopted,record:record=>module.writeNewerCodeRecordV1(paths,record),steps:module.stagedUpgradeStepsV1(options,()=>module.exitForRestartV1(module.processExitPortsV1),digest=>{adopted=digest;})});
  upgrading.delete(replica);
 }).catch(()=>{upgrading.delete(replica);});
}

const nativeUpgrading=new WeakSet<ReplicaV1>(),nativeCheckedAt=new WeakMap<ReplicaV1,number>();

/** 🦀️ Moves a machine whose native daemon binary is not the newest one the fleet published for its platform onto it: on its own timer (`upgradeEveryMilliseconds` of the native schema, after `upgradeAfterMilliseconds` of uptime), never inside the follow loop. The binary is staged behind its record (payload digest, self-check, source digest; fresh file and rename, never an in-place overwrite) and the daemon exits with code 75 so that the boot stage starts it again on the native engine. Only a machine with a boot entry takes part.
 * @see ../🔄️native/🧬️schema/🔣️.json `Publication` `Upgrade`
 * @see ./🥾️entry/🟨️.mjs `upgradeNativeFromStoreV1` */
function upgradeNative(replica:ReplicaV1,entryDirectory:string):void{
 if(nativeUpgrading.has(replica)||recovering.has(replica)||!existsSync(join(entryDirectory,"entry.json")))return;
 const nowMs=Date.now(),last=nativeCheckedAt.get(replica);
 nativeUpgrading.add(replica);
 void Promise.all([import("./🥾️entry/🟨️.mjs"),import("./🆕️newer-code/🟦️.ts")]).then(async([boot,newer])=>{
  const policy=boot.nativePublicationV1;
  if(nowMs-replica.startedMs<policy.upgradeAfterMilliseconds||!newer.upgradeCheckDueV1(last,nowMs,policy.upgradeEveryMilliseconds))return;
  nativeCheckedAt.set(replica,nowMs);
  const result=await boot.upgradeNativeFromStoreV1(entryDirectory,replica.settings.storeRoot,process.env,boot.limitsV1(process.env),line=>replica.say({event:"sync",stage:"native",result:line}));
  if(result.action==="staged"){newer.exitForRestartV1(newer.processExitPortsV1);return;}
  if(result.action==="refused")noteOnce(replica,`native-upgrade:${result.digest??""}`,{event:"error",stage:"native",message:`native binary not staged: ${result.reason??""}`});
  else resolved(replica,`native-upgrade:${result.digest??""}`);
 }).catch(()=>{}).finally(()=>{nativeUpgrading.delete(replica);});
}

const escalating=new WeakSet<ReplicaV1>();

/** 🪜️ Asks the boot stage for the receive-only start of the code of the store when the upgrade of this daemon ended `exhausted` (bounded: after 30 minutes of the record, once per 6 hours, only with an installed boot program). On its own timer, never inside the follow loop.
 * @see ./🆕️newer-code/🟦️.ts `exhaustedEscalationV1` */
function escalateExhausted(replica:ReplicaV1,entryDirectory:string):void{
 if(escalating.has(replica)||recovering.has(replica)||upgrading.has(replica)||!replica.settings.newerCode)return;
 escalating.add(replica);
 void import("./🆕️newer-code/🟦️.ts").then(module=>module.escalateExhaustedV1({worktree:replica.settings.worktree,entryDirectory,startedMs:replica.startedMs},()=>module.exitForRestartV1(module.processExitPortsV1))).catch(()=>{}).finally(()=>{escalating.delete(replica);});
}

const recovering=new WeakSet<ReplicaV1>();

/** 🔓️ Lets a replica whose recovery ended without a restart try again after `RECOVERY_RETRY_MILLISECONDS`; an abandoned or exhausted recovery never blocks the next one for the life of the daemon. */
const RECOVERY_RETRY_MILLISECONDS=1_800_000;
function releaseRecovery(replica:ReplicaV1):void{const timer=setTimeout(()=>{recovering.delete(replica);},RECOVERY_RETRY_MILLISECONDS);timer.unref?.();}

/** 🆕️ Starts, once per replica, the zero-touch recovery of a reader that cannot validate an event: it installs the sealed fleet code of the store beside the worktree, proves it by its self-check and exits with code 75 so that the boot stage runs it (the worktree is never written, so a joined or half-applied tree is no obstacle); an upgrade that ends `exhausted` escalates through `escalateExhausted`. Needs the follow loop's error message to name an unsupported or closed event. */
function recoverNewerCode(replica:ReplicaV1,message:string):void{
 if(recovering.has(replica)||!replica.settings.newerCode)return;
 recovering.add(replica);
 void import("./🆕️newer-code/🟦️.ts").then(async module=>{
  if(!module.needsNewerCodeV1(message))return;
  const {worktree,storeRoot,originId,groupId}=replica.settings,options={worktree,storeRoot,originId,groupId},paths={worktree,storeRoot};
  const previous=await readFile(join(worktree,".cache","f","newer-code.json"),"utf8").then(text=>JSON.parse(text) as Parameters<typeof module.recoverNewerCodeV1>[0]["previous"],()=>undefined);
  let adopted:string|null=null;
  await module.recoverNewerCodeV1({originId,reason:message,previous,snapshot:()=>adopted,record:record=>module.writeNewerCodeRecordV1(paths,record),steps:module.stagedUpgradeStepsV1(options,()=>module.exitForRestartV1(module.processExitPortsV1),digest=>{adopted=digest;})});
  releaseRecovery(replica);
 }).catch(()=>{releaseRecovery(replica);});
}

const corruptSince=new WeakMap<ReplicaV1,Map<string,Readonly<{key:string;sinceMs:number;turns:number}>>>();

/** 🚧️ A corrupt line of one origin (for example a torn append that a later append continued on the same line) stays in front of the cursor of that origin for ever and every later event of it would never be applied. After `quarantineCorruptAfterMilliseconds` and `quarantineCorruptAfterTurns` of the same line the bytes are kept in `.cache/f/quarantine/<origin>.corrupt.jsonl` and every read of the store skips that line, still returning the complete events glued into it (the cursor stays in front of the line and the next read moves over it); a line of an unsupported event version is never skipped.
 * @see ../📒️journal/🟦️.ts `quarantineCorruptLineV1` */
async function quarantineCorruptLine(replica:ReplicaV1,origin:string,message:string):Promise<void>{
 const found=/Fleet segment (\d+)\.jsonl of .* is corrupt at byte (\d+):/u.exec(message);
 if(found===null)return;
 const segment=Number(found[1]),byte=Number(found[2]),key=`${segment}:${byte}`,table=corruptSince.get(replica)??new Map(),wall=replica.settings.now(),seen=table.get(origin);
 corruptSince.set(replica,table);
 const next=seen?.key===key?{key,sinceMs:seen.sinceMs,turns:seen.turns+1}:{key,sinceMs:wall,turns:1};
 table.set(origin,next);
 try{
  const start=await lineStartV1(replica.settings.storeRoot,origin,segment,byte);
  if(start!==byte){
   replica.cursors[origin]={segment,bytes:start};table.delete(origin);
   noteOnce(replica,`realigned:${origin}:${key}`,{event:"error",origin,message:`The cursor of ${origin} pointed into the middle of a line (byte ${byte}) and moved to the line start ${start}. / Der Zeiger von ${origin} zeigte mitten in eine Zeile (Byte ${byte}) und wurde auf den Zeilenanfang ${start} gesetzt.`});
   return;
  }
 }catch(error){noteOnce(replica,`realign-failed:${origin}:${key}`,{event:"error",origin,message:`realign failed: ${messageOf(error)}`});return;}
 if(wall-next.sinceMs<600_000||next.turns<20)return;
 try{
  const kept=await quarantineCorruptLineV1(replica.settings.storeRoot,origin,segment,byte,join(replica.settings.worktree,".cache","f","quarantine",`${origin}.corrupt.jsonl`));
  table.delete(origin);
  noteOnce(replica,`quarantined:${origin}:${key}`,{event:"error",origin,message:`Corrupt line ${key} of ${origin} (${kept.bytes} bytes, sha256 ${kept.sha256}) is kept in .cache/f/quarantine and skipped. / Defekte Zeile ${key} von ${origin} (${kept.bytes} Bytes, sha256 ${kept.sha256}) liegt in .cache/f/quarantine und wird übersprungen.`});
 }catch(error){noteOnce(replica,`quarantine-failed:${origin}:${key}`,{event:"error",origin,message:`quarantine failed: ${messageOf(error)}`});}
}

const publishGates=new WeakMap<ReplicaV1,Map<string,Readonly<{at:number;verdict:PublishGateVerdictV1;level:number|null}>>>();

/** 🚪️ Whether the events of `origin` are applied: its attestation says the level of the publish guards its code has (read at most every `checkSeconds`); below the fleet floor its events are held back, because an old build can write stale content over newer content and cannot be asked to stop. Never throws: a store that cannot be read holds nothing.
 * @see ../🎣️tiers/🧬️schema/🔣️.json `PublishFloorPolicy` */
async function publishGateOf(replica:ReplicaV1,origin:string):Promise<Readonly<{verdict:PublishGateVerdictV1;level:number|null}>>{
 const table=publishGates.get(replica)??new Map(),now=replica.settings.now(),known=table.get(origin);
 publishGates.set(replica,table);
 if(known!==undefined&&now-known.at<PUBLISH_FLOOR_POLICY_V1.checkSeconds*1000)return known;
 const observation=await readPublishObservationV1(replica.settings.storeRoot,origin).catch(():PublishObservationV1=>({state:"unreadable"}));
 const found={at:now,verdict:publishGateVerdictV1(observation,PUBLISH_FLOOR_POLICY_V1.minimumPublishCode,known!==undefined&&!known.verdict.admit,fallbackCodeV1()),level:observation.state==="attested"?observation.level??null:known?.level??null};
 table.set(origin,found);
 return found;
}

/** 🔑️ Whether a path is content-addressed store of the tool (`.git/`, `.cache/f/`): the same path holds the same object whatever bytes it is compressed to, so a differing put there is no stale base and the probation never judges it. */
const contentAddressedV1=(path:string):boolean=>path.startsWith(".git/")||path.startsWith(".cache/f/");

/** 🛡️ Whether `origin` attests a publish level at or above the floor: its publisher refuses a stale put before it publishes, so a put of it on a base that is not the head lost a concurrent race and is no stale tree.
 * @see ../🎣️tiers/🧬️schema/🔣️.json `ProbationPutCase` `PublishFloorPolicy` */
async function publisherGuardedV1(replica:ReplicaV1,origin:string):Promise<boolean>{
 const {verdict,level}=await publishGateOf(replica,origin);
 return verdict.admit&&level!==null&&level>=PUBLISH_FLOOR_POLICY_V1.minimumPublishCode;
}

/** 🛂️ The probation verdict on one event of `origin`; the publish level of the origin is read only for a put that would be refused otherwise. */
async function probationAdmitsV1(replica:ReplicaV1,origin:string,record:ProbationObservationV1,now:number,event:FleetEventV1,head:string|null):Promise<{admit:boolean}>{
 if(contentAddressedV1(event.path))return {admit:true};
 const sha256=event.operation==="put"?event.sha256!:null,held=baseIsHeldV1(replica,event.path,event.base);
 const first=probationPutVerdictV1(record,now,event.hlc,head,sha256,event.base,held);
 return first.admit||event.base==null?first:probationPutVerdictV1(record,now,event.hlc,head,sha256,event.base,held,await publisherGuardedV1(replica,origin));
}

const pendingBreaches=new WeakMap<ReplicaV1,{origin:string;path:string;hlc:string;sha256:string|null;base:string|null}[]>();

/** 🚨️ Writes the probation breaches this replica noted (`refuseRetiredPuts`) once it may (`BreachAuthorityCase`): not while it is retired or incomplete, and only when it is caught up with every origin head; a fresh joiner judges a put against the part of the fleet it folded so far (g1-m20 retired g1-m14 on 14 Dec 17:44 with a head it did not have yet). Each pending breach is judged again against the head the replica has by then and written only when the put is still neither the head nor its fast-forward. Twin of `Replica::confirm_breaches`.
 * @see ../🎣️tiers/🧬️schema/🔣️.json `BreachAuthorityCase` `ProbationPutCase` */
async function confirmBreachesV1(replica:ReplicaV1,signal?:AbortSignal):Promise<void>{
 const pending=pendingBreaches.get(replica);
 if(pending===undefined||pending.length===0)return;
 const own=await readRetirementV1(replica.settings.storeRoot,replica.settings.originId).catch(()=>undefined);
 if(!breachAuthorityVerdictV1(own?.retired===true,!rebaselineActiveV1(replica)&&lagFigures.get(replica)?.verdict!=="lagging").authority||!await rebaselineCaughtUpV1(replica,signal))return;
 pendingBreaches.delete(replica);
 const now=replica.settings.now();
 for(const breach of pending){
  const read=await readRetirementV1(replica.settings.storeRoot,breach.origin).catch(()=>undefined);
  if(read===undefined||read.retired||read.probation===undefined)continue;
  const entry=replica.manifest.get(breach.path),head=entry?.operation==="put"?entry.sha256??null:null;
  if(contentAddressedV1(breach.path)||probationPutVerdictV1({hlc:read.hlc,retired:false,probationUntilMs:read.probation.untilMs},now,breach.hlc,head,breach.sha256,breach.base,baseIsHeldV1(replica,breach.path,breach.base),await publisherGuardedV1(replica,breach.origin)).admit)continue;
  if(await retireAfterProbationBreachV1(replica.settings.storeRoot,replica.settings.originId,breach.origin,{path:breach.path,hlc:breach.hlc},now).catch(()=>false))originRetirements.get(replica)?.delete(breach.origin);
 }
}

const originRetirements=new WeakMap<ReplicaV1,Map<string,Readonly<{at:number;record:ProbationObservationV1|null}>>>();
const retirementCheckMilliseconds=5000;

/** 🚷️ Drops the puts of `origin` that the origin published after its own retirement (`retiredPutVerdictV1`): a retired origin publishes nothing, so such a put is the stale tree of an old build that cannot receive the sender fix while it lags. A put on a path that has no head and no tombstone (in the manifest or earlier in the batch) is a first put and is admitted (reason `new-path`): it cannot overwrite anything, and it is the only work a retired origin still publishes (`newPathPutVerdictV1`). A dropped put never enters the fold, so it cannot become the head and the path keeps its head; the cursor still moves behind it, so the path is not wedged and later puts win normally, also after the retirement is lifted. An origin whose retirement was lifted is on probation until `probation.untilMs` (`probationPutVerdictV1`): a put of it that differs from the head of its path is dropped the same way and the origin is retired again (`retireAfterProbationBreachV1`), so that lifting a retirement is safe. Every drop is audited in `.cache/f/held-stale.jsonl`, the first one of a batch is also said as a `refused` event in English and German.
 * @see ../🎣️tiers/🧬️schema/🔣️.json `RetiredPutCase` `ProbationPutCase` */
async function refuseRetiredPuts(replica:ReplicaV1,origin:string,events:readonly FleetEventV1[]):Promise<FleetEventV1[]>{
 noteReadV1(replica,events);
 if(origin===replica.settings.originId||!events.some(event=>event.operation==="put"||event.operation==="delete"))return [...events];
 const table=originRetirements.get(replica)??new Map(),now=replica.settings.now(),known=table.get(origin);
 originRetirements.set(replica,table);
 let record=known?.record??null;
 if(known===undefined||now-known.at>=retirementCheckMilliseconds){
  const read=await readRetirementV1(replica.settings.storeRoot,origin).catch(()=>undefined);
  record=read!==undefined?{hlc:read.hlc,retired:read.retired,probationUntilMs:read.probation?.untilMs??null}:known?.record??null;
  table.set(origin,{at:now,record});
 }
 if(record===null||!record.retired&&(record.probationUntilMs??0)<=now)return [...events];
 const kept:FleetEventV1[]=[],dropped:FleetEventV1[]=[],probation=!record.retired;
 const seen=new Set<string>(),heads=new Map<string,string|null>(),headAt=new Map<FleetEventV1,string|null>();
 for(const event of events){
  const entry=replica.manifest.get(event.path),head=heads.has(event.path)?heads.get(event.path)!:entry?.operation==="put"?entry.sha256??null:null;
  const refused=(event.operation==="put"||probation&&event.operation==="delete")&&!(probation?await probationAdmitsV1(replica,origin,record,now,event,head):retiredPutVerdictV1(record,event.hlc,seen.has(event.path)||entry!==undefined)).admit;
  if(!refused){seen.add(event.path);heads.set(event.path,event.operation==="put"?event.sha256??null:null);}
  if(refused)headAt.set(event,head);
  (refused?dropped:kept).push(event);
 }
 if(dropped.length===0)return kept;
 const reason=probation?"probation":"retired-origin";
 for(const event of dropped){auditHeld(replica,{origin,hlc:event.hlc,path:event.path,operation:event.operation,sha256:event.sha256??null,base:event.base??null,head:headAt.get(event)??null,reason});}
 const first=dropped[0]!;
 if(probation){
  const own=await readRetirementV1(replica.settings.storeRoot,replica.settings.originId).catch(()=>undefined);
  const authority=breachAuthorityVerdictV1(own?.retired===true,!rebaselineActiveV1(replica)&&lagFigures.get(replica)?.verdict!=="lagging").authority;
  if(authority){const pending=pendingBreaches.get(replica)??[];pendingBreaches.set(replica,pending);pending.push({origin,path:first.path,hlc:first.hlc,sha256:first.operation==="put"?first.sha256??null:null,base:first.base??null});}
  noteOnce(replica,`refused:probation:${origin}:${dropped[dropped.length-1]!.hlc}`,{event:"refused",origin,reason:"probation",count:dropped.length,hlc:record.hlc,message:`${dropped.length} puts of ${origin} are not applied: the origin published a content that differs from the head of ${first.path} while it was on probation after its retirement was lifted, and it is retired again; the heads stay as they are. / ${dropped.length} Puts von ${origin} werden nicht angewendet: der Origin hat in der Bewährung nach Aufhebung seiner Stilllegung einen Inhalt veröffentlicht, der vom Kopf von ${first.path} abweicht, und wird erneut stillgelegt; die Köpfe bleiben unverändert.`});
  return kept;
 }
 noteOnce(replica,`refused:retired-origin:${origin}:${dropped[dropped.length-1]!.hlc}`,{event:"refused",origin,reason:"retired-origin",count:dropped.length,hlc:record.hlc,message:`${dropped.length} puts of ${origin} are not applied: the origin is retired since ${record.hlc} and published them afterwards (the stale tree of an old build); the heads stay as they are. / ${dropped.length} Puts von ${origin} werden nicht angewendet: der Origin ist seit ${record.hlc} stillgelegt und hat sie danach veröffentlicht (der veraltete Baum eines alten Builds); die Köpfe bleiben unverändert.`});
 return kept;
}

/** 🔄️ Folds what the other origins published into the manifest and the queue without applying anything to the tree (twin of `Replica::refresh` of the Rust engine): the history and the ring learn every content the heads replace, the paths wait in the apply queue. */
export async function refreshV1(replica:ReplicaV1,signal?:AbortSignal):Promise<number>{
 const origins=(await originsOf(replica)).filter(origin=>origin!==replica.settings.originId),heads=await followHeads(replica,origins,signal);
 let events=0;
 for(;;){const slice=await ingestFollowSlice(replica,origins,heads,signal);events+=slice.events;if(!slice.more)return events;}
}

async function ingestFollowSlice(replica:ReplicaV1,origins:readonly string[],heads:ReadonlyMap<string,FleetHeadV1|undefined>,signal?:AbortSignal):Promise<Readonly<{events:number;more:boolean}>>{
 const {storeRoot}=replica.settings;
 let events=0,more=false;
 for(const origin of origins){
  signal?.throwIfAborted();
  const head=heads.get(origin),cursor=replica.cursors[origin];
  if(head===undefined||!behind(cursor,head)||await quarantineFullV1(replica,origin))continue;
  const wall=replica.settings.now(),until=replica.held.get(origin);
  if(until!==undefined&&wall<until)continue;
  let read:Spans|undefined;
  for(let attempt=0;attempt<2&&read===undefined;attempt++){
   try{read=await readEventSpansV1(storeRoot,origin,replica.cursors[origin],1,head,sliceEvents);}
   catch(error){
    if(signal?.aborted)throw error;
    if(gone(error)){
     if(attempt===0&&await adoptSnapshot(replica,origin))continue;
     noteOnce(replica,`rejoin:${origin}`,{event:"rejoin-required",origin});
    }else{
     noteOnce(replica,`${messageOf(error).includes("unsupported event version")?"unsupported":"error"}:${origin}:${messageOf(error)}`,{event:"error",origin,message:messageOf(error)});
     recoverNewerCode(replica,messageOf(error));
     await quarantineCorruptLine(replica,origin,messageOf(error));
    }
    break;
   }
  }
  if(read===undefined)continue;
  resolved(replica,`rejoin:${origin}`);
  signal?.throwIfAborted();
  const after=replica.cursors[origin],taken=admit(read,after,wall);
  if(taken.late===undefined){replica.held.delete(origin);resolved(replica,`skew:${origin}`);}
  else{replica.held.set(origin,parseHlcV1(taken.late.hlc).ms-futureMilliseconds);noteOnce(replica,`skew:${origin}`,skew(taken.late,origin,wall));}
  const gate=taken.events.length===0?undefined:await publishGateOf(replica,origin);
  if(gate!==undefined&&!gate.verdict.admit){
   const split=partitionHeldV1(replica,origin,taken.events);
   if(split.release.length>0)ingest(replica,origin,await quarantineIncomingV1(replica,origin,await refuseRetiredPuts(replica,origin,split.release)));
   noteOnce(replica,`publish-held:${origin}`,{event:"publish-held",origin,message:`${split.held} of the ${taken.events.length} newest events of ${origin} are not applied (${split.release.length} genuine puts are released): its code attests publish level ${gate.level??0}, below the floor ${PUBLISH_FLOOR_POLICY_V1.minimumPublishCode}, and an old build can write stale content over newer content (${gate.verdict.reason}). / ${split.held} der ${taken.events.length} neuesten Ereignisse von ${origin} werden nicht angewendet (${split.release.length} echte Puts werden freigegeben): sein Code attestiert die Veröffentlichungsstufe ${gate.level??0}, unter der Untergrenze ${PUBLISH_FLOOR_POLICY_V1.minimumPublishCode}, und ein alter Build kann veralteten Inhalt über neueren zurückschreiben (${gate.verdict.reason}).`});
  }else{
   if(gate!==undefined)resolved(replica,`publish-held:${origin}`);
   ingest(replica,origin,await quarantineIncomingV1(replica,origin,await refuseRetiredPuts(replica,origin,taken.events)));
  }
  const advanced=taken.cursor!==undefined&&(cursor===undefined||taken.cursor.segment!==cursor.segment||taken.cursor.bytes!==cursor.bytes);
  if(taken.cursor!==undefined){
   replica.cursors[origin]=taken.cursor;
   if(cursorAheadV1(taken.cursor,after??{segment:0,bytes:0})&&!signal?.aborted)replica.beat();
  }
  events+=taken.events.length;
  if(taken.late===undefined&&advanced&&behind(replica.cursors[origin],head))more=true;
 }
 return {events,more};
}

/** 🎯 Holds the author's published head across bounded follow passes so an index cannot apply a prefix of its journal append. */
function pinAuthorHead(replica:ReplicaV1,heads:Map<string,FleetHeadV1|undefined>):void{
 const {server,archivist}=indexHost(replica);
 if(server)return;
 const cursor=replica.cursors[archivist],prior=authorHeads.get(replica);
 if(prior!=null&&behind(cursor,prior)){heads.set(archivist,prior);return;}
 const head=heads.get(archivist);
 authorHeads.set(replica,head===undefined||cursor!==undefined&&cursorAheadV1(cursor,head)?null:head);
}

/** 🌊️ Whether the follow turn runs another ingest and apply round: only while it made progress in the last round, events are unread or the last apply round took its full `APPLY_TAKE_V1` (otherwise what is queued is blocked or cooling and waits for the next follow), local work (`holdInboundForPublishV1`) is not waiting and the drain budget of the schema is not spent. The rule behind a backlog of hundreds of thousands of paths draining within minutes instead of one bounded round per publish turn.
 * @see ./🧪️tests/🌊️drain.ts */
export const followDrainDueV1=(input:Readonly<{elapsedMilliseconds:number;saturated:boolean;moreEvents:boolean;progressed:boolean;localPending:boolean}>):boolean=>input.progressed&&!input.localPending&&input.elapsedMilliseconds<schema.definitions.Drain.const.budgetMilliseconds&&(input.saturated||input.moreEvents);

/** 📥️ Folds bounded journal slices before materialising their winners. The author head stays fixed across passes, and an ignore-file change settles before the next pass. Local edits that an inbound change was kept away from publish at the end of the turn unless `publishKept` is false (the shared scenarios of the engine drive inbound and outbound turns apart, like the Rust engine does). */
export async function followOnceV1(replica:ReplicaV1,signal?:AbortSignal,reuse:boolean=false,publishKept:boolean=true):Promise<FollowResultV1>{
 const {storeRoot,originId}=replica.settings;
 try{
  signal?.throwIfAborted();
  await phased(replica,"follow:ignore",()=>refreshIgnore(replica));
  const origins=(await phased(replica,"follow:origins",()=>reuse?originsOf(replica):listOriginsV1(storeRoot))).filter(origin=>origin!==originId),heads=await phased(replica,"follow:heads",()=>followHeads(replica,origins,signal));
  pinAuthorHead(replica,heads);
  await phased(replica,"follow:jump",()=>jumpIfFar(replica,heads));
  await phased(replica,"follow:release",()=>drainReleases(replica));
  await phased(replica,"follow:absent",()=>reconcileAbsentV1(replica));
  while(await phased(replica,"follow:quarantine",()=>settleQuarantineV1(replica,(origin,held)=>{ingest(replica,origin,held);})));
  let events=0,applied=0,dropped=0,more=false;
  const kept:string[]=[],drainFrom=Date.now(),hold=inboundHolds.get(replica);
  for(let round=Date.now();;round=Date.now()){
   let sliced=0;
   for(;;){
    const slice=await phased(replica,"follow:ingest",()=>ingestFollowSlice(replica,origins,heads,signal));
    sliced+=slice.events;more=slice.more;
    if(!slice.more||replica.queue.has(".gitignore")||Date.now()-round>=followBudgetMilliseconds)break;
   }
   events+=sliced;
   const result=await phased(replica,"follow:apply",()=>applyQueue(replica,signal));
   applied+=result.applied;dropped+=result.dropped;kept.push(...result.kept);
   if(!followDrainDueV1({elapsedMilliseconds:Date.now()-drainFrom,saturated:result.full,moreEvents:more,progressed:sliced+result.applied+result.dropped>0,localPending:hold?.pending()===true&&Date.now()-drainFrom>=inboundSliceV1(replica.queue.size,hold.sliceMilliseconds)}))break;
  }
  if(publishKept&&kept.length>0)await phased(replica,"follow:publish-kept",()=>publishOnceV1(replica,signal,kept));
  await phased(replica,"follow:breaches",()=>confirmBreachesV1(replica,signal));
  await phased(replica,"follow:persist",()=>persist(replica,false));
  return {events,applied,dropped,kept:kept.length,queued:replica.queue.size};
 }catch(error){if(signal?.aborted)await stagedPuts.get(replica)?.clear();throw error;}
}

/** 🎲️ The wait until the next safety-net scan in milliseconds: `scanSeconds` spread uniformly over 75 % to 125 % (`random` in [0,1)), so that machines started together (a fleet-wide restart, a power cut) do not scan their trees in the same second for ever. */
export function scanDelayV1(scanSeconds:number,random:number=Math.random()):number{
 return Math.round(scanSeconds*1000*(0.75+0.5*random));
}

const hintMilliseconds=50,hotMilliseconds=300,sweepMilliseconds=2000,hotLimit=20_000,hotSliceMilliseconds=6,sweepSliceMilliseconds=10,hotDuty=8,sweepDuty=10,fileDuty=5,walkDuty=5,viewDuty=5,defaultWalkSeconds=1800,sliceGapMilliseconds=1;

/** 🐤️ The recency-first scan: the directories of the files written in the last `recentWindowMilliseconds` (at most `recentFileLimit` files, `recentDirectoryLimit` directories) are listed completely, every `recentProvingMilliseconds` while the event source is not proven live and every `recentLiveMilliseconds` when it is, at most `recentDuty` percent of one core; a pass over the files or the directories that was cut by a restart goes on for `scanMaxAgeMilliseconds`, a cursor is kept every `scanKeepMilliseconds`. */
/** 🔁️ Whether a daemon that restarts publishes the paths it still holds first: only while sync is on and the origin is not retired (a retired tree is a stale copy; its restart flush republished old contents over newer edits, 2026-12-11 19:09). Twin of `flushes_on_restart` of the native daemon. */
export function flushesBeforeRestartV1(syncOn:boolean,retired:boolean):boolean{return syncOn&&!retired;}

const recentLiveMilliseconds=30_000,recentProvingMilliseconds=1500,recentDuty=8,recentBacklogDuty=25,recentWindowMilliseconds=21_600_000,recentFileLimit=4096,recentDirectoryLimit=96,recentRoundDirectories=12,scanMaxAgeMilliseconds=21_600_000,scanKeepMilliseconds=1000,restartFlushMilliseconds=5000,canaryName=".git/objects/tmp_semio-canary";

const cpuCost=():(()=>number)=>{
 const cpu=process.cpuUsage();
 return ()=>{const used=process.cpuUsage(cpu);return (used.user+used.system)/1000;};
};

const meter=():(()=>number)=>{
 const wall=performance.now(),cpu=process.cpuUsage();
 return ()=>{const used=process.cpuUsage(cpu);return Math.min(performance.now()-wall,(used.user+used.system)/1000);};
};

const ancestors=(path:string):string[]=>{const found:string[]=[];for(let cut=path.lastIndexOf("/");cut>0;cut=path.lastIndexOf("/",cut-1))found.push(path.slice(0,cut));return found;};

function hotChanged(replica:ReplicaV1,path:string,now:number,target:string,found:StatResultV1):boolean{
 const {files,queue}=replica,id=replica.book.find(path);
 if(id!==undefined&&queue.hasId(id))return false;
 let info:Stats;
 try{if(isStatsV1(found))info=found;else throw found;}
 catch(error){return gone(error)&&id!==undefined&&files.live(id)&&files.operationAt(id)!=="delete"&&!linkless(replica,id);}
 if(info.isDirectory())return false;
 if(id===undefined||!files.live(id)||files.operationAt(id)==="delete")return (info.isFile()||info.isSymbolicLink())&&sharedV1(path,false,replica.ignore);
 if(info.isSymbolicLink()){
  try{return files.operationAt(id)!=="link"||files.targets.get(id)!==readlinkSync(target);}catch{return true;}
 }
 if(!info.isFile())return false;
 return !(files.operationAt(id)==="put"&&files.bytes[id]===info.size&&files.mtime[id]===info.mtimeMs&&(!files.racyAt(id)||now-info.mtimeMs<racyMilliseconds)&&(replica.settings.modeless||files.executableAt(id)===((info.mode&0o111)!==0)));
}

function directoryMoved(replica:ReplicaV1,directory:string,found:StatResultV1):boolean{
 const recorded=replica.dirs.get(directory);
 if(recorded===undefined)return false;
 try{if(!isStatsV1(found))throw found;return found.mtimeMs!==recorded;}catch(error){return gone(error);}
}

const viewDirtLimit=4000;
/** 📣️ Notes the paths that a publish or an apply changed, for the incremental working-tree view; beyond 4000 distinct paths only the overflow is kept (the view is then read completely). */
function noteViewDirtV1(replica:ReplicaV1,paths:readonly string[]):void{
 const dirt=replica.viewDirt;
 if(dirt.overflow)return;
 for(const path of paths)dirt.paths.add(path);
 if(dirt.paths.size>viewDirtLimit){dirt.overflow=true;dirt.paths.clear();}
}
function takeViewDirtV1(replica:ReplicaV1):Readonly<{paths:readonly string[];overflow:boolean}>{
 const dirt=replica.viewDirt,taken={paths:[...dirt.paths],overflow:dirt.overflow};
 dirt.paths.clear();dirt.overflow=false;
 return taken;
}

const viewPattern=/^[0-9a-f]{64}$/u;
function seedView(replica:ReplicaV1):Readonly<{staged:number;modified:number;deleted:number;untracked:number;digest:string}>|undefined{
 const raw=recallV1(replica,"view");
 if(raw===undefined)return undefined;
 try{
  const value=JSON.parse(Buffer.from(raw).toString("utf8")) as Record<string,unknown>;
  const counts=["staged","modified","deleted","untracked"].map(key=>value[key]);
  if(counts.every(count=>Number.isSafeInteger(count)&&(count as number)>=0)&&typeof value.digest==="string"&&viewPattern.test(value.digest))return {staged:counts[0] as number,modified:counts[1] as number,deleted:counts[2] as number,untracked:counts[3] as number,digest:value.digest};
 }catch{}
 return undefined;
}

const defaultLogFiles=(worktree:string):readonly string[]=>[...process.platform==="darwin"?["/var/log/semio-fleet-replica.log"]:[],join(worktree,".cache","f","native-bootstrap.log")];

async function maintain(replica:ReplicaV1,options:ReplicaOptionsV1):Promise<void>{
 const {settings,paths}=replica,now=Date.now();
 await pruneLostV1(paths.lost,{now,retainMs:settings.retentionDays*86_400_000,maxEntries:lostEntries}).catch(()=>0);
 await sweepGitGarbageV1(settings.worktree,{now}).catch(()=>undefined);
 for(const file of options.logFiles??defaultLogFiles(settings.worktree))await rotateLogV1(file,{maxBytes:logLimitFileBytes,keepBytes:logKeepBytes}).catch(()=>false);
 replica.failures.forgetOlderThan(3_600_000);
 const cool=cooling.get(replica);
 if(cool!==undefined)for(const path of cool.keys()){const id=replica.book.find(path);if(id===undefined||!replica.queue.hasId(id))cool.delete(path);}
}

/** 🧯️ How long the store may stay stalled, unreachable or its turn busy before the daemon ends itself for the supervisor to start it again (ten minutes): a hung call of a network mount can hold a worker thread for ever, and a restart is the only thing that frees it. */
export const storeStuckRestartMillisecondsV1=600_000;

/** 🪤️ How often the daemon says that its open has not returned yet (30 s). */
export const openNoticeMillisecondsV1=30_000;

/** 🔭️ Opens the replica for the daemon so that the open can neither outlive an abort nor stay silent: an abort ends the wait at once (the lock of a call that is still stuck in a worker thread is taken over as stale once the process is gone), and every `openNoticeMillisecondsV1` that the open takes longer an `error` event of stage `open` names how long it has been running, so `status` and the log show a daemon that waits on a blocked folder instead of an idle one. */
async function openWatchedV1(options:ReplicaOptionsV1,sink:ReplicaSinkV1,signal:AbortSignal):Promise<ReplicaV1>{
 const startedMs=Date.now(),notice=setInterval(()=>{sink({version:1,event:"error",stage:"open",message:`the open has not returned for ${Math.round((Date.now()-startedMs)/1000)} s: a read of the worktree or the state is blocked`});},options.openNoticeMilliseconds??openNoticeMillisecondsV1);
 notice.unref?.();
 try{return await withinDeadlineV1(()=>openReplicaV1({...options,newerCode:true},sink,signal),Infinity,signal);}
 finally{clearInterval(notice);}
}

/** 🧯️ The ports of the bound of git's fsmonitor daemon on this machine (see `boundFsmonitorV1` and `Fsmonitor` in the schema): on macOS the `git fsmonitor--daemon run` processes of `ps`, each attributed to a worktree by the IPC socket `lsof` lists; on Windows the PowerShell process listing, attributed only when the machine runs a single such daemon and `git fsmonitor--daemon status` of the worktree answers that one runs; on Linux none (the replica leaves `core.fsmonitor=false` there). Bytes are the footprint through `observeTreeMegabytesV1`.
 * @see ../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts */
export function systemFsmonitorPortsV1(platform:NodeJS.Platform=process.platform,run:HostCommandRunnerV1=runHostCommandV1,measure:(pid:number)=>Promise<number|null>=pid=>observeTreeMegabytesV1(pid)):FsmonitorPortsV1{
 const quiet=(command:string,args:readonly string[]):Promise<string>=>run(command,args).catch(()=>"");
 return {
  daemons:async worktree=>{
   if(platform==="darwin")return Promise.all(fsmonitorPidsV1(await quiet("ps",["-axo","pid=,command="])).map(async pid=>({pid,worktree:fsmonitorWorktreeV1(await quiet("lsof",["-a","-p",String(pid),"-U","-Fn"]))})));
   if(platform!=="win32")return [];
   const rows=JSON.parse((await quiet("powershell.exe",["-NoProfile","-NonInteractive","-Command",WINDOWS_PROCESS_LISTING_V1])).trim()||"[]") as unknown,list=(Array.isArray(rows)?rows:[rows]) as {pid?:unknown;command?:unknown}[],pids=fsmonitorPidsV1(list.map(row=>`${String(row.pid)} ${String(row.command)}`).join("\n"));
   return pids.length===1&&await fsmonitorRunsV1(worktree)?[{pid:pids[0]!,worktree}]:pids.map(pid=>({pid,worktree:undefined}));
  },
  bytes:async pid=>{const megabytes=await measure(pid).catch(()=>null);return megabytes===null?null:megabytes*1_048_576;},
  stop:worktree=>stopFsmonitorV1(worktree)
 };
}

/** 🌳️ Which top-level trees the native watch of the daemon covers: none of the build caches of the watch policy (`.cache` alone takes about 97 % of the events of a busy host and the daemon drops them all; FSEvents filters by stream path only, so a watch of the whole root makes `fseventsd` queue them for this client), and of `.git` only its own files plus `refs` and `objects`, the shared parts.
 * @see https://developer.apple.com/documentation/coreservices/1443980-fseventstreamsetexclusionpaths */
export const REPLICA_WATCH_LAYOUT_V1=watchLayoutV1("replica",{".git":["refs","objects"]});

/** ⏳️ How long ago the local state of a worktree was last written (checkpoint or log), in milliseconds; `Infinity` when there is none. */
export async function stateIdleMillisecondsV1(worktree:string,nowMs:number=Date.now()):Promise<number>{
 const paths=localPathsV1(worktree),written=Math.max(await mtimeOf(paths.checkpoint),await mtimeOf(paths.wal));
 return written===0?Infinity:Math.max(0,nowMs-written);
}

/** 🚶️ Whether a start or the end of a store outage needs the full walk of the tree at once: when no directory is known (a cold state) or the gap since the last write of the state or since the outage began reached `limitMilliseconds`. A shorter gap, as after a code reload or a store that answered late, is reconciled by the hint, hot, directory and file tiers from the saved state, and the scheduled walk follows later. */
export function fullWalkDueV1(directories:number,gapMilliseconds:number,limitMilliseconds:number):boolean{return directories===0||gapMilliseconds>=limitMilliseconds;}

/** 🧠️ Samples the memory of the daemon against its budget (`MemoryBudget` in the schema), publishes the sample in the beat, and above the budget collects the heap at once and says one `memory` event each time the footprint crosses the budget (it never costs trust and is no failure).
 * @see ./🧬️schema/🔣️.json */
export async function reviewMemoryV1(replica:ReplicaV1,state:{over:boolean},observe?:(pid:number)=>Promise<number|null>):Promise<MemoryVerdictV1>{
 const verdict=await sampleMemoryV1(replica.book.count,observe);
 memoryV1(verdict.sample);
 if(verdict.over){
  settleHeap();
  if(!state.over)replica.say({event:"memory",message:`footprint ${verdict.sample.footprintMegabytes} MB over the budget of ${verdict.sample.budgetMegabytes} MB for ${replica.book.count} paths (heap ${verdict.sample.heapMegabytes} MB)`});
 }
 state.over=verdict.over;
 return verdict;
}

/** 🏃️ The long-running daemon. Changes are found by four tiers that never depend on operating-system file events: a durable drop directory of hints (`.cache/f/hints/`, polled every 50 ms and acknowledged after scoped publication), the hot set (every path published, applied, hinted or seen by the watcher in the last ten minutes, re-`lstat`ed about every 300 ms together with the directories that contain them and the stat signature of `.git/index`), the directory sweep (a duty-limited `lstat` of every known shared directory, about 12 % of one core at most and never more often than every 2 s, which re-lists only directories whose modification time moved and so finds creates, deletes and atomic-rename saves anywhere within seconds) and the full file sweep every `scanSeconds` (jittered, in the background; in-place edits of cold files), which also runs at start, after an outage, after `.gitignore` changes and after a watcher or large-ready overflow. The recursive native watch (when the platform has it and `watch` is not `false`) with a 150 ms debounce stays an accelerator. The other discovery tiers share a publish step, so a path found twice is published once, and each tier works in slices of a few milliseconds so follow and apply never wait for it. Follow runs every `pollMilliseconds`; the sync switch, the retirement record, repair requests, store reachability and the origin list are read at slower cadences; an unreachable store is reported once per outage while local work continues; every 5 s (and at most once a second when a value changed) it writes its attestation into the store, also while sync is off, and when the code on disk has differed from the code at start for 5 s it persists, reports `restarting` and returns so that the service manager starts the new code; while the own origin carries a retirement record with `retired: true` it reports one `retired` event, publishes and applies nothing and keeps attesting with sync off, until `retire --undo` re-admits it; `.gitignore` changes reload the matcher; `.cache/f/sync.json` with `enabled: false` holds publish and apply until the file is removed; cancelling the signal persists state and releases the lock.  Every store turn runs under a deadline guard: a store call that a hard mount blocks cannot be cancelled, so when the store has not answered a probe within `storeDeadlineMilliseconds` (10 s) the round is abandoned and aborted, `store-unreachable` is reported (reason `stalled`), no further store call is issued while one is outstanding, the loop, the hint channel, the attestation to memory and the state persistence keep running, and the daemon resumes by itself when the store answers again. New code is adopted only after a fresh process proved that it starts (`restart-refused` otherwise), after a deterministic per-origin delay of 0 to 60 s and while the incoming queue is empty. Recurring failures are counted per kind, announced at most once a minute and shown in `status`, the health file and the attestation. */
export async function runV1(options:ReplicaOptionsV1,outer:AbortSignal,sink:ReplicaSinkV1=()=>{}):Promise<void>{
 const restartSignal=new AbortController(),signal=AbortSignal.any([outer,restartSignal.signal]);
 const stateGap=withinDeadlineV1(()=>stateIdleMillisecondsV1(options.worktree),options.openStoreMilliseconds??openStoreMillisecondsV1,outer).catch(()=>Infinity),walkGap=options.fullWalkAfterGapMilliseconds??900_000;
 await awaitWorktreeAccessV1({worktree:options.worktree,storeRoot:options.storeRoot,originId:options.originId},signal,(state,error)=>{sink({version:1,event:"blocked",reason:"worktree-access-denied",path:options.worktree,message:`${state} ${error}`});});
 const replica=await openWatchedV1(options,sink,signal),settings=replica.settings,touched=new Set<string>(),largeReady=new Set<string>(),deferredHints=new Map<string,number>();
 watchProfileRequestV1(join(settings.worktree,".cache","f"),signal);
 const hintCursor:HintReadCursorV1={};
 let hintBatch:readonly HintReceiptV1[]=[],hintPaths=new Set<string>();
 const hintEvery=options.hintMilliseconds??hintMilliseconds,hotEvery=options.hotMilliseconds??hotMilliseconds,sweepEvery=options.sweepMilliseconds??sweepMilliseconds,slow=Math.max(settings.pollMilliseconds,Math.min(1000,settings.pollMilliseconds*4));
 stageDetached.add(replica);
 let fullDeferrals=0,rounds=0,walk:Promise<void>|undefined,walked:WalkV1|undefined,wake:(()=>void)|undefined,lastTouch=0,full=false,nextWalk=0,outage=false,outageSince=0,recovering=true,watcher:WatchSetV1|undefined,suspended=false,ignoreSeen=replica.ignoreHash,hinting=false,settledAt=-1,failed=0,healthAt=-Infinity,maintainedAt=-Infinity,tendedAt=-Infinity,fsmonitorAt=-Infinity,daemonReapAt=-Infinity,daemonReaping=false,compactionAt=Date.now();
 const stageWatch={signature:undefined as string|undefined,pollAt:0,retryAt:Infinity,attempts:0},memoryState={at:-Infinity,over:false,sampling:false};

 let holding:Parameters<typeof activityV1>[0]="idle",pendingSince:number|undefined,flushing=false,completedTurns=0;
 const act=(name:Parameters<typeof activityV1>[0]):void=>{holding=name;activityV1(name);};
 const pendingLocal=():boolean=>touched.size>0||hintBatch.length>0||hintPaths.size>0;
 const lagCheck=():void=>{
  const now=settings.now();
  if(pendingLocal())pendingSince??=now;else pendingSince=undefined;
  if(publishLagV1(pendingSince,now)){const seconds=Math.round((now-pendingSince!)/1000);noteOnce(replica,"blocked:publish-lag",{event:"blocked",reason:"publish-lag",count:seconds,message:`Local changes wait ${seconds} s for publication behind the activity ${holding}. / Lokale Änderungen warten seit ${seconds} s auf die Veröffentlichung hinter der Aktivität ${holding}.`});}
  else if(pendingSince===undefined)resolved(replica,"blocked:publish-lag");
 };
 const flushTouched=async():Promise<void>=>{
  if(flushing||touched.size===0||settings.now()-lastTouch<settings.debounceMilliseconds)return;
  flushing=true;
  const list=[...touched];
  touched.clear();
  try{for(const path of (await publishOnceV1(replica,signal,list,undefined,undefined,undefined,large)).retry)touched.add(path);}
  catch{for(const path of list)touched.add(path);}
  finally{flushing=false;}
 };
 const publishWhile=async<T>(work:()=>Promise<T>):Promise<T>=>{
  const timer=setInterval(()=>{void flushTouched().finally(lagCheck);},schema.definitions.Publish.const.flushMilliseconds);
  try{return await named("publish:while",work);}finally{clearInterval(timer);}
 };
 holdInboundForPublishV1(replica,pendingLocal);
 const probe={state:eventSourceStartV1(settings.now()),seenMs:null as number|null,ready:existsSync(join(settings.worktree,".git","objects")),policy:options.eventSource??EVENT_SOURCE_POLICY_V1},recent={next:0,cursor:0},kept={file:0,dirs:0};
 const stats=new StatBudgetV1(),hot={list:[] as string[],dirs:[] as string[],cursor:0,active:false,spent:0,next:0},sweep={active:false,spent:0,next:0,startedMs:0},file={active:false,ids:new Int32Array(0) as Int32Array<ArrayBufferLike>,times:new Float64Array(0) as Float64Array<ArrayBufferLike>,index:0,spent:0,next:0,startedMs:0,drift:false,twin:undefined as ((path:string)=>boolean)|undefined},walkEvery=options.walkSeconds??defaultWalkSeconds,walkNext=(cost:number):number=>{const delay=nextDelayV1(scanDelayV1(walkEvery),cost,walkDuty);replica.latency.tiers.record("walk",cost,delay);return settings.now()+delay;};
 const recentDirectoriesNow=(now:number):string[]=>{
  const times=replica.files.mtime,since=now-recentWindowMilliseconds,fresh:number[]=[],rows:{path:string;mtimeMs:number}[]=[];
  for(let id=0;id<replica.files.flags.length&&id<times.length;id++)if(times[id]!>=since&&replica.files.operationAt(id)==="put")fresh.push(id);
  for(const id of recencyOrderV1(fresh,id=>times[id]!)){const name=replica.book.name(id);if(name.startsWith(".git/objects/"))continue;rows.push({path:name,mtimeMs:times[id]!});if(rows.length>=recentFileLimit)break;}
  const known=replica.dirs.columns();
  for(let index=0;index<known.members.length;index++){const id=known.members[index]!;if(known.present[id]===1&&known.mtime[id]!>=since&&!replica.dirs.nameAt(id).startsWith(".git/objects"))rows.push({path:`${replica.dirs.nameAt(id)}/`,mtimeMs:known.mtime[id]!});}
  return [...recentDirectoriesV1(rows,since,recentFileLimit*2,recentDirectoryLimit)];
 };
 const flushBeforeRestart=async():Promise<void>=>{
  if(!flushesBeforeRestartV1(syncOn,parked))return;
  const paths=[...touched,...hintPaths].filter(path=>path!==".git/index");
  const bound=new AbortController(),timer=setTimeout(()=>{bound.abort();},restartFlushMilliseconds);
  try{await publishOnceV1(replica,bound.signal,paths.length>0?paths:undefined,undefined,recentDirectoriesNow(settings.now()).slice(0,recentRoundDirectories),undefined,large);}catch{}finally{clearTimeout(timer);}
  if(file.active)keepFileScanV1(replica,{order:file.ids,times:file.times,index:file.index,startedMs:file.startedMs},file.index);
  if(sweep.active)keepDirectoryScanV1(replica,sweep.startedMs,false);
 };
 const walkDone=Number(Buffer.from(recallV1(replica,"walk-done")??new Uint8Array(0)).toString("utf8"));
 if(!fullWalkDueV1(replica.dirs.size,await stateGap,walkGap))nextWalk=Math.max(settings.now(),Number.isFinite(walkDone)&&walkDone>0&&walkDone<=settings.now()?walkDone+scanDelayV1(walkEvery):settings.now()+scanDelayV1(walkEvery));
 const large=largePublishV1(replica,signal,path=>{if(largeReady.size<hotLimit)largeReady.add(path);else full=true;wake?.();});
 const loopStepMilliseconds=Math.min((options.applyStall??APPLY_STALL_POLICY_V1).stepMs,60_000);
 const named=<T,>(label:string,work:()=>Promise<T>):Promise<T>=>phased(replica,label,work);
 const pause=(milliseconds:number)=>sleepUnlessAborted(milliseconds,signal,finish=>{wake=()=>{wake=undefined;finish();};}).then(()=>{wake=undefined;});
 const cached=<T>(milliseconds:number,read:()=>Promise<T>)=>{
  let at=-Infinity,value:T;
  return {get:async(fresh:boolean=false):Promise<T>=>{if(fresh||settings.now()-at>=milliseconds){value=await read();at=settings.now();}return value;},expire:():void=>{at=-Infinity;}};
 };
 const storeGuard=()=>createStoreGuardV1({probe:()=>(options.storeProbe??storeReachableV1)(settings.storeRoot),deadlineMs:options.storeDeadlineMilliseconds??10_000,now:Date.now,changed:()=>{}});
 const guard=storeGuard(),attestStore=storeGuard();
 replica.beat=()=>{guard.beat();};
 const baseDrift=options.driftMilliseconds??120_000,drift={at:settings.now()+baseDrift,wait:baseDrift,attempts:0};
 const sound={at:0,healAt:settings.now()+(options.gitHealMilliseconds??600_000),stageHeal:settings.now()+60_000,broken:null as GitBrokenV1|null,shallowAt:0,shallow:false};
 let rescueAt=0,gitHeal:GitHealSweepV1|undefined;
 const armProgressExit=(globalThis as unknown as Record<symbol,unknown>)[Symbol.for("semio.fleet.gitProgressRestart")];
 const progressFile=join(replica.paths.directory,"boot","git-progress-restart.json");
 const progress=options.lock===false||typeof armProgressExit!=="function"?undefined:createReplicaProgressWatchV1({
  pid:process.pid,signal,
  probe:async()=>{
   const [store,lock]=await Promise.all([(options.storeProbe??storeReachableV1)(settings.storeRoot),readLock(replica.paths.lock)]);
   return {store:store&&guard.state()==="ok",local:lock?.pid===process.pid&&!lock.stale};
  },
  prepare:async receipt=>{
   const row=await lstat(progressFile).catch(error=>{if(!gone(error))throw error;return undefined;});
   if(row!==undefined&&(!row.isFile()||row.isSymbolicLink()||row.size>4096))return false;
   if(!replicaProgressRestartDueV1(await readJson(progressFile),Date.now())||signal.aborted)return false;
   await writeJson(replica.paths,progressFile,receipt);return true;
  },
  restart:()=>{
   if(!armProgressExit())return;
   restart=true;restartSignal.abort(Error("Owned Git metadata progress expired"));wake?.();
  },
 });
 const metadata=(scope:ReplicaProgressScopeV1):GitMetadataRead=>read=>progress===undefined?read():progress.run(scope,read);
 const healthMetadata=metadata("git-health-metadata"),healMetadata=metadata("git-heal-metadata");
 const watchGit=async(signal:AbortSignal):Promise<void>=>{
  const now=settings.now(),id=replica.manifest.idOf(".git/HEAD");
  if(id===undefined||replica.manifest.operationAt(id)!=="put"){gitHeal=undefined;return;}
  await drainLooseStepV1(replica,now,signal);
  if(now<sound.at)return;
  sound.at=now+(options.gitCheckMilliseconds??30_000);
  if(now>=rescueAt){
   rescueAt=now+(options.rescueMilliseconds??60_000);
   act("git");
   const rescued=await rescueLocalPacksV1(settings.worktree,pack=>fleetPack(replica,pack),{now,signal,...options.rescueAgeMilliseconds===undefined?{}:{minAgeMilliseconds:options.rescueAgeMilliseconds}});
   if(rescued.objects>0||rescued.retired>0){replica.say({event:"repaired",stage:"git",reason:"local-packs",count:rescued.objects});if(rescued.objects>0)full=true;}
  }
  act("git");
  let reason=await gitBrokenV1(settings.worktree,signal,healthMetadata);signal.throwIfAborted();
  if(reason==="config-unreadable"&&await repairGitConfigV1(settings.worktree,now,signal)){replica.say({event:"repaired",stage:"git",reason:"git-config"});reason=await gitBrokenV1(settings.worktree,signal,healthMetadata);signal.throwIfAborted();}
  if(sound.broken!==null&&sound.broken!==reason){resolved(replica,`git-broken-${sound.broken}`);replica.say({event:"repaired",stage:"git",reason:"git-sound"});}
  sound.broken=reason;
  if(now>=sound.shallowAt){
   const shallow=await healthMetadata(()=>lstat(join(settings.worktree,".git","shallow")).then(()=>true,()=>false))&&!await repairGitShallowV1(settings.worktree,now,signal);
   signal.throwIfAborted();
   if(shallow){sound.shallowAt=now+(options.gitHealMilliseconds??600_000);noteOnce(replica,"git-broken-history-shallow",{event:"blocked",path:".git/shallow",reason:"git-broken-history-shallow"});}
   else if(sound.shallow){resolved(replica,"git-broken-history-shallow");replica.say({event:"repaired",stage:"git",reason:"git-shallow"});}
   sound.shallow=shallow;
  }
  const unstaged=await healthMetadata(()=>lstat(join(settings.worktree,".git","index")).then(()=>false,()=>true)),stage=await stageHealthV1(settings.worktree);
  signal.throwIfAborted();
  if(reason===null&&!unstaged&&!(stage.reason==="objects-missing"&&now>=sound.stageHeal)){
   if(gitHeal===undefined&&now>=sound.healAt){
    gitHeal={next:0,end:replica.book.count,queued:0};
    sound.healAt=now+(options.gitHealMilliseconds??600_000);
   }
   return;
  }
  gitHeal=undefined;
  if(stage.reason==="objects-missing")sound.stageHeal=now+(options.gitHealMilliseconds??600_000);
  if(reason!==null)noteOnce(replica,`git-broken-${reason}`,{event:"blocked",path:".git/HEAD",reason:`git-broken-${reason}`});
  sound.healAt=now+(options.gitHealMilliseconds??600_000);
  const queued=await healGitV1(replica,signal,healMetadata);
  if(unstaged)await publishIndexV1(indexHost(replica),signal);
  if(queued>0){replica.say({event:"repaired",stage:"git",count:queued,...reason===null?{}:{reason}});full=true;}
 };
 const converge=createConvergeV1({origin:settings.originId,now:settings.now,clear:()=>clearInfoExcludeV1(settings.worktree),publish:record=>writeConvergeV1(settings.storeRoot,settings.worktree,record),say:event=>{replica.say(event);}});
 const status=createReplicaStatusPublisherV1({worktree:settings.worktree,storeRoot:settings.storeRoot,origin:settings.originId,now:settings.now});
 const statusRefusal=status.refusal();
 if(statusRefusal!==undefined)noteOnce(replica,statusRefusal.code,{event:"blocked",path:"replica-status.json",reason:statusRefusal.code,message:`${statusRefusal.en} / ${statusRefusal.de}`});
 const liveCut=createReplicaCutPublisherV1({worktree:settings.worktree,origin:settings.originId,now:settings.now});
 const cutRefusal=liveCut.refusal();
 if(cutRefusal!==undefined)noteOnce(replica,cutRefusal.code,{event:"blocked",path:"replica-cut.json",reason:cutRefusal.code,message:`${cutRefusal.en} / ${cutRefusal.de}`});
 const drifted=async(signal:AbortSignal):Promise<readonly string[]>=>{
  const now=settings.now();
  if(now<drift.at)return [];
  act("drift");
  const report=await bounded(()=>fleetReportV1(settings.storeRoot,now,signal));boundedReads.reset();
  void converge.judge(convergeJudgementOfV1(report,settings.originId,attester.pending())).catch(()=>{});
  const fields=repairableDriftV1(report,settings.originId);
  if(fields.length>0&&drift.attempts>=3){drift.at=now+3_600_000;return [];}
  drift.attempts=fields.length===0?0:drift.attempts+1;
  drift.wait=fields.length===0?baseDrift:Math.min(baseDrift*2**drift.attempts,3_600_000);
  drift.at=now+drift.wait;
  return fields;
 };
 const switchOn=cached(slow,async()=>await syncEnabledV1(settings.worktree)&&await readParkV1(settings.storeRoot,settings.originId)===undefined),reachable=cached(slow,()=>guard.reachable()),retirement=cached(slow*2,()=>readRetirementV1(settings.storeRoot,settings.originId)),retirementWatch=cached(RETIREMENT_POLICY_V1.watchEveryMilliseconds,async()=>{for(const origin of await liftDrainedRetirementsV1(settings.storeRoot,settings.originId,settings.now()))replica.say({event:"sync",reason:"retirement-lifted",origin,message:`the retirement of ${origin} is lifted: it drained its queue on code with the older-copy check; it is on probation / die Stilllegung von ${origin} ist aufgehoben: er hat seine Warteschlange auf Code mit Älteres-Exemplar-Prüfung abgebaut; er steht unter Bewährung`});}),restartAsked=cached(slow,()=>readRestartV1(settings.storeRoot,settings.originId)),repairAsked=cached(slow,()=>repairRequestedV1(settings.worktree));
 let everUp=false;
 const down=()=>{large.reset();if(!outage){outage=true;outageSince=settings.now();replica.say({event:"store-unreachable",path:settings.storeRoot,reason:everUp?guard.state():"waiting-for-mount",...storeAccessSeenV1(settings.storeRoot)===undefined?{}:{message:storeAccessSeenV1(settings.storeRoot)}});}};
 let verifying:Promise<void>|undefined;
 let heldPass:Promise<void>|undefined,heldNext=0,syncOn=true,restart=false,parked=false,sidecarsAdmitted=false,busySince:number|undefined,abandonTurn:(()=>void)|undefined;
 const abandonable=<T,>(work:Promise<StoreTurnV1<T>>):Promise<StoreTurnV1<T>|Readonly<{status:"busy"}>>=>new Promise((resolve,reject)=>{
  const leave=applyPhaseOf(replica).enter("turn:store");
  const abandon=():void=>{leave();resolve({status:"busy"});};
  abandonTurn=abandon;
  work.then(resolve,reject).finally(()=>{leave();if(abandonTurn===abandon)abandonTurn=undefined;});
 });
 const stallPrevious=await readApplyStallV1(settings.storeRoot,settings.originId).catch(()=>undefined);
 if(applyStallReportableV1(stallPrevious,settings.now()))noteOnce(replica,`${APPLY_STALL_POLICY_V1.failureKind}:${stallPrevious.phase??"idle"}`,{event:"error",message:`The apply loop stalled at ${new Date(stallPrevious.atMs).toISOString()} in ${stallPrevious.phase??"no open await"} (${stallPrevious.activity}) and was restarted. / Die Anwendungsschleife stand seit ${new Date(stallPrevious.atMs).toISOString()} in ${stallPrevious.phase??"keinem offenen Await"} (${stallPrevious.activity}) und wurde neu gestartet.`});
 const stallWatch=options.lock===false&&options.applyStall===undefined?undefined:createApplyStallWatchV1({
  originId:settings.originId,pid:process.pid,now:settings.now,phase:applyPhaseOf(replica),activity:()=>holding,queued:()=>replica.queue.size,
  previousAtMs:stallPrevious?.atMs,forcedExit:()=>typeof armProgressExit==="function",
  observe:async()=>{
   if(!syncOn||parked||restart||signal.aborted||guard.state()!=="ok")return null;
   const heads=await withinApplyStallProbeV1(originsOf(replica).then(list=>followHeads(replica,list.filter(origin=>origin!==settings.originId))).catch(()=>undefined),APPLY_STALL_POLICY_V1.probeMs,undefined);
   if(heads===undefined)return null;
   const wall=settings.now(),behindOrigins=[];
   for(const [origin,head] of heads){
    const cursor=replica.cursors[origin],until=replica.held.get(origin);
    if(head===undefined||origin===settings.originId||!behind(cursor,head)||until!==undefined&&wall<until||await quarantineFullV1(replica,origin))continue;
    behindOrigins.push({origin,head:{segment:head.segment,bytes:head.bytes},cursor:cursor===undefined?null:{segment:cursor.segment,bytes:cursor.bytes}});
   }
   return {token:applyStallTokenV1(replica.cursors,replica.queue.size,publishRoundsV1(replica)),behind:behindOrigins};
  },
  write:record=>writeApplyStallV1(settings.storeRoot,settings.worktree,record).then(()=>{noteOnce(replica,`${APPLY_STALL_POLICY_V1.failureKind}:${record.phase??"idle"}`,{event:"error",message:`The apply loop made no progress for ${Math.round(record.staleMs/1000)} s in ${record.phase??"no open await"} (${record.activity}); ${record.action==="restart"?"restarting":"restart paused"}. / Die Anwendungsschleife kam ${Math.round(record.staleMs/1000)} s nicht voran in ${record.phase??"keinem offenen Await"} (${record.activity}); ${record.action==="restart"?"Neustart":"Neustart ausgesetzt"}.`});}),
  restart:()=>{restart=true;restartSignal.abort(Error("Apply loop stalled"));wake?.();abandonTurn?.();if(typeof armProgressExit==="function")(armProgressExit as ()=>boolean)();},
  ...options.applyStall===undefined?{}:{policy:options.applyStall},
 });
 const kitKey=`${STORAGEKIT_FAILURE_V1.kind}:host`,kitWatch=process.platform==="darwin"&&(options.lock!==false||options.storageKit!==undefined)?createStorageKitWatchV1({probe:options.storageKit??(()=>probeStorageKitV1(storageKitRunnerV1)),report:verdict=>{if(verdict==="wedged")noteOnce(replica,kitKey,{event:"error",message:"The StorageKit daemon did not answer: diskutil image calls would hang, UDRW images attach through hdiutil. / Der StorageKit-Daemon antwortete nicht: diskutil-image-Aufrufe würden hängen, UDRW-Images hängen über hdiutil an."});else resolved(replica,kitKey);}}):undefined;
 stallWatch?.start(signal);kitWatch?.start(signal);
 const history={current:await readRunHistoryV1(settings.worktree)};
 const running=options.codeRoot??codeRootV1,runningRoot=running,watching=options.watchRoot??running;
 const checks=new Map<string,number>();
 const checkCode=async(digest:string,aborted?:AbortSignal):Promise<RestartCheckV1>=>{
  const attempt=checks.get(digest)??0,base=options.selfCheckMilliseconds??180_000;
  checks.set(digest,attempt+1);
  const timeoutMs=Math.min(base*2**Math.min(attempt,10),Math.max(base,1_800_000));
  const result=await runSelfCheckV1({command:process.execPath,args:[join(watching,"🔁️replica","📜️script.ts"),"self-check","--boot-seconds",String(Math.max(1,Math.floor(timeoutMs*2/3000)))],cwd:settings.worktree,timeoutMs,signal:aborted});
  if(!result.ok)return {ok:false,reason:result.reason};
  if(result.digest!==digest)return {ok:false,reason:"code changed during the check",again:true};
  const sealed=await sealCodeV1({root:settings.worktree,moduleRoot:watching,digest,digestOf:codeDigestV1,signal:aborted});
  if(sealed.reason==="code-changed-while-copying")return {ok:false,reason:sealed.reason,again:true};
  if(sealed.reason!==null)noteOnce(replica,`seal:${sealed.reason}`,{event:"error",stage:"seal",message:sealed.reason});
  return {ok:true};
 };
 const boundedReads=createBoundedReadV1({...options.storeDeadlineMilliseconds===undefined?{}:{deadline:options.storeDeadlineMilliseconds},usable:async deadline=>guard.state()==="ok"||await storeReachableV1(settings.storeRoot,deadline).catch(()=>false)});
 const bounded=<T,>(work:()=>Promise<T>):Promise<T>=>boundedReads.run(work);
 const admission=createAdmissionStateV1();
 const adoptedSnapshot=():string|null=>{try{const record=JSON.parse(readFileSync(join(settings.worktree,".cache","f","newer-code.json"),"utf8")) as {snapshot?:string|null};return typeof record.snapshot==="string"&&record.snapshot===attester.running()?record.snapshot:null;}catch{return null;}};
 const attester=createAttesterV1({reflog:()=>reflogOf(settings.worktree),eventSource:()=>probe.ready?{state:probe.state.state,sinceMs:probe.state.sinceMs,misses:probe.state.misses}:undefined,snapshot:adoptedSnapshot,storeRoot:settings.storeRoot,originId:settings.originId,groupId:settings.groupId,now:settings.now,heartbeatMilliseconds:options.attestMilliseconds,stableMilliseconds:options.restartStableMilliseconds??CODE_RESTART_POLICY_V1.stableMilliseconds,deferLimitMilliseconds:options.restartDeferLimitMilliseconds??CODE_RESTART_POLICY_V1.deferLimitMilliseconds,codeRoot:options.codeRoot,watchRoot:options.watchRoot,check:options.selfCheck??checkCode,admit:options.admit??(options.selfCheck===undefined?(digest,aborted)=>admitCodeV1(replica,{digest,running:attester.running(),moduleRoot:watching,bounded,signal:aborted,state:admission}).then(result=>{boundedReads.reset();return result;}):undefined),fallback:options.fallback,returnMilliseconds:options.returnMilliseconds,busy:()=>replica.queue.size>0||replica.applying>0||pendingLocal(),jitterSpanMilliseconds:options.restartJitterMilliseconds,minimumUptimeMilliseconds:options.minimumUptimeMilliseconds,refused:(digest,reason)=>{replica.say({event:"restart-refused",reason:digest,message:reason});if(blamesCheckV1(reason))void recordRefusedV1(settings.worktree,digest).then(next=>{history.current=next;}).catch(()=>{});if(blamesCheckV1(reason))void publishRefusalV1(settings.storeRoot,settings.originId,{digest,reason},settings.now()).catch(()=>{});},suspect:(digest,runningDigest)=>suspectCodeV1(history.current,runningDigest,digest),suspicious:(digest,reason)=>{replica.say({event:"code-reverted",reason:digest,message:reason});},ran:digest=>{void recordRunV1(settings.worktree,digest).then(next=>{history.current=next;}).catch(()=>{});},failures:()=>{const stage=stageRecordedV1(settings.worktree);return stage===null||stage.state==='shared'||stage.reason===null?replica.failures.diagnostics():[...replica.failures.diagnostics(7),{kind:`stage-${stage.reason}`,count:1,lastMs:settings.now()}];},store:work=>attestStore.call(work),git:signal=>options.gitState===undefined?gitStateV1(settings.worktree,signal,indexHost(replica).server?undefined:observeTreeV1):options.gitState(settings.worktree,signal),gitObservationFailed:reason=>{replica.failures.note(`stage-observe-${reason}`,reason);},view:async(signal,request)=>{if(request!==undefined&&options.gitView===undefined){const next=await gitViewDeltaV1(settings.worktree,request.previous as GitViewV1,{paths:request.paths,restage:request.restage},signal);if(next!==null)return next;}return (options.gitView??gitViewV1)(settings.worktree,signal);},changes:()=>takeViewDirtV1(replica),unsettled:()=>[...touched,...largeReady,...hintPaths,...(full?[".gitignore"]:[])],viewMilliseconds:options.viewMilliseconds,viewDebounceMilliseconds:options.viewDebounceMilliseconds,deltaDebounceMilliseconds:options.deltaDebounceMilliseconds,deltaLimit:options.deltaLimit,guards:async signal=>{if(options.gitGuards!==undefined)return options.gitGuards(settings.worktree,signal);const found=await gitGuardsV1(settings.worktree,{signal,modeless:settings.modeless});if(found===null)return null;const {samples:_,...guards}=found;return guards;},guardsMilliseconds:options.guardsMilliseconds,guardsMinimumMilliseconds:options.guardsMinimumMilliseconds,reachable:()=>attestStore.reachable(),prepare:()=>ensureHome(replica),latency:()=>replica.latency.report(),timed:(name,cost,delay)=>{replica.latency.tiers.record(name,cost,delay);},viewSeed:()=>seedView(replica),onView:view=>{rememberV1(replica,"view",encoder.encode(JSON.stringify(view)));}});
 options.opened?.(replica);
 replica.say({event:"started",originId:settings.originId,groupId:settings.groupId});
 const booted=attester.start(signal).catch(()=>{});
 let disowned=false,attesterReady=false;const daemonStartedMs=settings.now();
 void booted.then(async()=>{
  attesterReady=true;
  const running=attester.running();
  if(running==="")return;
  try{
   if(options.fallback!==undefined){
    if(!blamesStartV1(options.fallback.reason))return;
    const failed=await codeDigestV1(watching);
    if(failed===running)return;
    if(!transientStartV1(options.fallback.reason))history.current=await recordRefusedV1(settings.worktree,failed);
    await publishRefusalV1(settings.storeRoot,settings.originId,{digest:failed,reason:options.fallback.reason},settings.now());
    return;
   }
   const first=history.current.runs.find(run=>run.digest===running)?.firstMs,restart=await readBlockedRestartV1(settings.worktree),supervisor=await readFile(join(runningRoot,"🔁️replica","🛟️supervisor","🟦️.ts")).catch(()=>undefined);
   if(!blamesWatchdogV1({firstRunMs:first,endedMs:restart?.wallMs,windowMs:watchdogWindowMsV1,judged:judgedByV1(restart?.judge,supervisor)}))return;
   const ended="the watchdog ended this code while it was new / der Wächter hat diesen Code beendet, als er neu war";
   if(!transientStartV1(ended))history.current=await recordRefusedV1(settings.worktree,running);
   await publishRefusalV1(settings.storeRoot,settings.originId,{digest:running,reason:ended},settings.now());
   replica.say({event:"restart-refused",reason:running,message:"watchdog"});
   disowned=true;
  }catch{}
 });
 const sidecars=options.sidecars===undefined?undefined:createSidecarsV1({settings:options.sidecars,facts:{worktree:settings.worktree,storeRoot:settings.storeRoot,originId:settings.originId,groupId:settings.groupId,platform:process.platform==="darwin"?"macos":process.platform==="win32"?"windows":"linux"}});
 void booted.then(()=>{if(!relative(settings.worktree,running).startsWith("..")&&!relative(settings.worktree,running).startsWith(".cache")&&attester.running()!=="")void sealCodeV1({root:settings.worktree,moduleRoot:running,digest:attester.running(),digestOf:codeDigestV1,signal}).catch(()=>{}).then(()=>installBootStageV1(settings.worktree,join(running,"🔁️replica","🛟️supervisor","🟦️.ts"))).catch(()=>{}).then(()=>settings.originId===`${settings.groupId}-server`&&!signal.aborted?maintainKitV1({root:settings.worktree,moduleRoot:running,store:settings.storeRoot,originId:settings.originId,digest:attester.running(),digestOf:codeDigestV1,signal}):undefined).catch(()=>{});});
 const keepService=(entryDirectory:string):void=>{
  try{
   const ports=realServiceDefinitionPortsV1(entryDirectory,()=>sidecars?.report().some(slot=>slot.state==="waiting"||slot.state==="backoff")??false,process.platform==="darwin"?"macos":process.platform==="win32"?"windows":"linux",homedir(),userInfo().username,process.getuid?.()??0);
   const result=takeReloadOutcomeV1(ports)??maintainServiceDefinitionV1({topology:readTopologyV1(),groupId:settings.groupId,ports});
   if(result.action==="current"||result.action==="absent"){resolved(replica,"service-definition");return;}
   if(result.action==="pending"){const timer=setTimeout(()=>{void keepEntry().catch(()=>{});},(result.dueMs??60_000)+1000);timer.unref?.();return;}
   if(result.action==="applied"||result.action==="reloading")replica.say({event:"sync",stage:"service",result:serviceDefinitionTextV1(result)});
   else noteOnce(replica,"service-definition",{event:"error",stage:"service",message:serviceDefinitionTextV1(result)});
  }catch{}
 };
 const keepEntry=async():Promise<void>=>{
  if(attester.running()===""||relative(settings.worktree,running).startsWith("..")||relative(settings.worktree,running).startsWith(".cache"))return;
  const entryDirectory=options.entryDirectory??entryDirectoryV1(),result=await maintainEntryV1({worktree:settings.worktree,moduleRoot:running,storeRoot:settings.storeRoot,entryDirectory,signal});
  if(result.action.startsWith("refused"))noteOnce(replica,"entry-boot:update",{event:"error",stage:"entry",message:`${result.action}: ${result.reason??result.installed??""}`});
  else{resolved(replica,"entry-boot:update");if(result.action==="installed")replica.say({event:"sync",stage:"entry",result:`boot program ${result.version} installed`});if(options.entryDirectory===undefined)migrateAgentV1({home:homedir(),entryDirectory});}
  if(options.entryDirectory===undefined)keepService(entryDirectory);
  if(options.entryDirectory===undefined&&process.platform==="darwin")try{ensureLauncherConsentV1({root:settings.worktree,probeScript:fileURLToPath(new URL("../../📚️library/🏗️build/🏡️resident/🔐️consent/🔎️probe/🟨️.mjs",import.meta.url)),run:(program,args)=>{const outcome=spawnSync(program,[...args],{windowsHide:true,encoding:"utf8",timeout:10_000});return{status:outcome.status??1,stdout:outcome.stdout??""};},waitMilliseconds:0});}catch{}
 };
 void booted.then(()=>keepEntry()).catch(()=>{});
 const entryTimer=setInterval(()=>{void keepEntry().catch(()=>{});},options.entryMilliseconds??3_600_000);entryTimer.unref?.();
 const bootWall=Date.now(),publishAfter=options.publishCodeMilliseconds??600_000;
 const shareRetry=Math.max(settings.pollMilliseconds,Math.min(publishAfter,CODE_SNAPSHOT_PUBLICATION_RETRY_MAXIMUM_V1));
 let shared=false,sharing=false,nextShareAt=codeSharingFirstAtV1(bootWall,publishAfter),lastShareRefusal:string|null=null;
 const shareStore=storeGuard();
 const shareCode=async():Promise<boolean>=>{
  const digest=attester.running();
  const turn=await shareStore.turn(async aborted=>{
   const progress={signal:aborted,beat:shareStore.beat};
   const result=await publishCodeSnapshotV1({root:settings.worktree,store:settings.storeRoot,digest,originId:settings.originId},progress);
   if(!result.published&&result.reason!=="present")return result.reason;
   const live=new Set(Object.values(await readAttestationsV1(settings.storeRoot)).map(item=>item.code));
   live.add(digest);
   for(const named of (await import("./🥾️entry/🟨️.mjs")).nativeSourceDigestsV1(settings.storeRoot))live.add(named);
   await pruneStoreCodeV1(settings.storeRoot,options.codeKeep??4,live,Date.now(),progress);
   return null;
  },signal);
  const reason=turn.status==="done"?turn.value:turn.status;
  if(reason===null){if(lastShareRefusal!=="published"){replica.say({event:"sync",stage:"code-snapshot",result:`code ${digest.slice(0,12)} is in the store / der Code ${digest.slice(0,12)} liegt im Store`});lastShareRefusal="published";}return true;}
  if(!signal.aborted&&(reason==="aborted"||reason==="stalled"||reason==="busy")&&lastShareRefusal!==reason)noteOnce(replica,`code-snapshot:${reason}`,{event:"error",stage:"code-snapshot",message:`sharing the code ${digest.slice(0,12)} did not finish (${reason}), it is tried again / das Teilen des Codes ${digest.slice(0,12)} wurde nicht beendet (${reason}), es wird erneut versucht`});
  if(!signal.aborted&&reason!=="aborted"&&reason!=="stalled"&&reason!=="busy"&&lastShareRefusal!==reason)replica.say({event:"error",stage:"code-snapshot",message:reason});
  lastShareRefusal=reason;
  return false;
 };
 let configured=false;
 await ensureHintsV1(settings.worktree).catch(()=>{});
 const ticker=setInterval(()=>{
  if(hinting||hintBatch.length>0||signal.aborted)return;
  const wall=Date.now();
  for(const [name,until] of deferredHints)if(wall>=until)deferredHints.delete(name);
  hinting=true;
  void readHintsV1(settings.worktree,undefined,settings.now(),deferredHints,hintCursor).then(batch=>{
   if(signal.aborted||batch.length===0)return;
   hintBatch=batch;
   hintPaths=new Set(batch.flatMap(receipt=>receipt.paths));
   noteViewDirtV1(replica,[...hintPaths]);
   wake?.();
  }).finally(()=>{hinting=false;});
 },hintEvery);
 const watchFailed=(error:unknown):void=>{watcher?.close();watcher=undefined;noteOnce(replica,"watch:disabled",{event:"error",stage:"watch",message:`file watching stopped, only the scans remain: ${messageOf(error)}`});};
 const subscribe=():void=>{
  if(options.watch===false)return;
  try{
   watcher=openWatchSetV1({root:settings.worktree,layout:REPLICA_WATCH_LAYOUT_V1,onError:watchFailed,...options.watchImpl===undefined?{}:{watchImpl:options.watchImpl},listener:(kind,path)=>{
    probe.seenMs=settings.now();
    if(path===canaryName)return;
    if(path===".cache/f"||path.startsWith(".cache/f/")||(gitPrivateV1(path)&&path!==".git/index")||(path.split("/").includes(".git")&&!path.startsWith(".git/")&&path!==".git")||(!(path===".git"||path.startsWith(".git/"))&&ignoreWatchEventV1(settings.worktree,path,replica.ignore,replica.files.has(path)||replica.manifest.has(path))))return;
    noteViewDirtV1(replica,[path]);
    if(path===".gitignore"||touched.size>5000){full=true;touched.clear();}
    else{touched.add(path);if(kind==="rename")touched.add(`${path}/`);replica.hot.note(path,settings.now());}
    replica.activity++;lastTouch=settings.now();wake?.();
   }});
  }catch(error){watchFailed(error);}
 };
 subscribe();
 const attestController=new AbortController(),attestSignal=AbortSignal.any([signal,attestController.signal]);
 let attesting:Promise<void>|undefined;
 let sidecarsPublishedMs=-Infinity,sidecarsPublishing=false;
 const publishSidecars=():void=>{
  if(sidecars===undefined||sidecarsPublishing||settings.now()-sidecarsPublishedMs<sidecarProtocolV1.healthPublishMilliseconds)return;
  sidecarsPublishing=true;sidecarsPublishedMs=settings.now();
  void replaceOriginFileV1(settings.storeRoot,settings.originId,"sidecars.json",JSON.stringify(sidecars.health({attesterReady,admitted:sidecarsAdmitted,parked,store:guard.state()}))).catch(()=>{}).finally(()=>{sidecarsPublishing=false;});
 };
 const attest=():void=>{
  publishSidecars();
  if(!attestSignal.aborted&&!restart&&!disowned&&sidecarGateOpenV1(attesterReady,daemonStartedMs,settings.now()))sidecars?.tick(sidecarsAdmitted&&guard.state()==="ok",!syncOn?"held":parked?"record":"none");
  if(attester.running()===""||attestSignal.aborted||restart)return;
  if(disowned){restart=true;wake?.();return;}
  if(attesting!==undefined||guard.state()!=="ok")return;
  attesting=attester.tick({sync:syncOn&&!parked&&!rebaselineActiveV1(replica)&&lagFigures.get(replica)?.verdict!=="lagging",publishGround:publishGroundV1(replica),files:replica.files.shared,manifest:replica.files.manifestHex(),buckets:replica.files.bucketsHex(),cursors:{...replica.cursors},incoming:replica.queue.size,checkout:queuedCheckoutV1(replica),queueBlobs:queuedBlobsV1(replica),busy:replica.applying>0,hlc:formatHlcV1(replica.clock,settings.originId),activity:replica.activity},attestSignal).then(result=>{
   if(result==="written")progress?.attested();
   if(result==="restart"&&!attestSignal.aborted){restart=true;wake?.();}
  }).catch(error=>{if(!attestSignal.aborted)noteOnce(replica,`attest:${messageOf(error)}`,{event:"error",message:messageOf(error)});}).finally(()=>{attesting=undefined;});
 };
 let resubscribedMs=-Infinity;
 const resubscribeNow=(reason:"event-source-dead"|"event-daemon-restarted",count:number):void=>{resubscribedMs=settings.now();watcher?.close();watcher=undefined;subscribe();replica.say({event:"resubscribed",reason,count});};
 const daemonPolicy=EVENT_DAEMON_POLICY_V1,daemon={known:null as EventDaemonGenerationV1|null,nextMs:settings.now(),reading:false};
 const readDaemon=options.eventDaemon??(daemonPolicy.platforms.includes(process.platform)?(aborted:AbortSignal)=>runHostCommandV1(daemonPolicy.listing[0]!,daemonPolicy.listing.slice(1),aborted):undefined);
 const daemonProbe=():void=>{
  if(readDaemon===undefined||options.watch===false||daemon.reading||settings.now()<daemon.nextMs)return;
  daemon.reading=true;daemon.nextMs=settings.now()+daemonPolicy.checkEveryMs;
  const deadline=openDeadline(daemonPolicy.timeoutMs,signal);
  void readDaemon(deadline.signal).catch(()=>"").finally(deadline.release).then(listing=>{
   const moved=eventDaemonStepV1(daemon.known,eventDaemonGenerationV1(listing,daemonPolicy.program));
   daemon.known=moved.next;
   if(!moved.restarted||signal.aborted)return;
   probe.state=eventSourceStartV1(settings.now());
   resubscribeNow("event-daemon-restarted",0);
   void stopFsmonitorV1(settings.worktree).then(stopped=>{if(stopped)replica.say({event:"repaired",stage:"git",reason:"fsmonitor-stale-stream"});}).catch(()=>{});
  }).finally(()=>{daemon.reading=false;});
 };
 const eventProbe=():void=>{
  if(!probe.ready)return;
  const before=probe.state.state,moved=eventSourceStepV1(probe.state,settings.now(),probe.seenMs,probe.policy);
  probe.state=moved.next;
  if(probe.state.state==="dead"&&options.watch!==false&&settings.now()-resubscribedMs>=(options.resubscribeMilliseconds??RESUBSCRIBE_MILLISECONDS_V1))resubscribeNow("event-source-dead",probe.state.misses);
  if(moved.probe)void writeFile(join(settings.worktree,...canaryName.split("/")),String(settings.now())).catch(()=>{});
  if(before===probe.state.state)return;
  if(probe.state.state==="dead")noteOnce(replica,"blocked:event-source-dead",{event:"blocked",reason:"event-source-dead",message:`The file event source delivered no event for ${probe.state.misses} canary probes: edits are found by the recency-first scans only. / Die Dateiereignisquelle lieferte zu ${probe.state.misses} Kanarienvogel-Sonden kein Ereignis: Änderungen finden nur die Aktualitäts-Scans.`});
  else resolved(replica,"blocked:event-source-dead");
 };
 let phaseWrittenMs=-Infinity;
 const writePhase=():void=>{
  const now=settings.now();
  if(now-phaseWrittenMs<PHASE_RECORD_MILLISECONDS_V1)return;
  phaseWrittenMs=now;
  const open=applyPhaseOf(replica).open();
  void replaceOriginFileV1(settings.storeRoot,settings.originId,"phase.json",JSON.stringify({version:1,originId:settings.originId,pid:process.pid,atMs:now,turns:rounds,queued:replica.queue.size,sets:setCountsV1(replica),phase:open[open.length-1]?.label??null,open})).catch(()=>{});
 };
 const upgradeTimer=():void=>{const running=attester.running();if(running!==""&&Date.now()-replica.startedMs>=120_000)upgradeToSnapshot(replica,running);upgradeNative(replica,options.entryDirectory??entryDirectoryV1());escalateExhausted(replica,options.entryDirectory??entryDirectoryV1());};
 const heartbeat=setInterval(()=>{eventProbe();daemonProbe();writePhase();attest();upgradeTimer();},options.attestMilliseconds??healthMilliseconds);
 let lastHealth:HealthV1|undefined;
 const pulseMilliseconds=Math.max(1000,Math.floor((options.attestMilliseconds??healthMilliseconds)/3));
 const pulse=setInterval(()=>{const last=lastHealth,next=last===undefined?undefined:healthPulseV1(last,Date.now(),holding,pulseMilliseconds);if(next===undefined)return;lastHealth=next;void writeHealthV1(settings.worktree,lastHealth).catch(()=>{});},pulseMilliseconds);
 heartbeat.unref?.();
 try{
  while(!signal.aborted&&!restart){
   try{
    const enabled=await boundApplyStepV1(applyPhaseOf(replica),"loop:switch",()=>switchOn.get(),loopStepMilliseconds,options.stepScheduler);syncOn=enabled;
    if(!enabled){large.reset();sidecarsAdmitted=true;if(!suspended){suspended=true;replica.say({event:"sync",reason:"off"});}}
    else{
    if(suspended){suspended=false;full=true;replica.say({event:"sync",reason:"on"});}
    if(!await boundApplyStepV1(applyPhaseOf(replica),"loop:reachable",()=>reachable.get(outage),loopStepMilliseconds,options.stepScheduler))down();
    else{
     everUp=true;
     if(outage){outage=false;replica.say({event:"store-reachable"});if(fullWalkDueV1(replica.dirs.size,settings.now()-outageSince,walkGap)){full=true;nextWalk=0;}}
     const turn=await abandonable(guard.turn(async signal=>{
     await phased(replica,"turn:gate",async()=>options.storeGate?.());
     await named("turn:catch-up",()=>catchUpReplicaV1(replica)).catch(error=>{if(error instanceof OriginTakenV1)throw error;if(!signal.aborted&&!(error instanceof StoreStalledV1))noteOnce(replica,`catch-up:${messageOf(error)}`,{event:"error",stage:"open",message:messageOf(error)});});
     const stopped=await named("turn:retirement",()=>retirement.get());
     const ordered=await named("turn:restart-directive",()=>restartAsked.get()).catch(()=>undefined);
     if(!restart&&restartDueV1(ordered,handledRestart(settings.worktree))){
      const refusal=await dryImportRefusalV1(supervisorEntryOfV1(settings.worktree));
      try{
       noteRestartHandled(settings.worktree,ordered!.nonce);
       if(refusal!==undefined)replica.say({event:"refused",reason:"swap-refused",originId:ordered!.by,message:swapRefusedMessageV1(refusal)});
       else{restart=true;replica.say({event:"restarting",reason:"directive",originId:ordered!.by,message:ordered!.reason});wake?.();}
      }catch{}
     }
     sidecarsAdmitted=true;
     if(stopped?.retired===true){
      large.reset();
      if(!parked){parked=true;replica.say({event:"retired",originId:settings.originId,origin:stopped.by,reason:"retired",message:stopped.reason});}
      if(heldPass===undefined&&settings.now()>=heldNext){const spent=cpuCost();heldPass=publishNewPathsV1(replica,signal).then(()=>{},error=>{if(!signal.aborted)noteOnce(replica,`scan:${messageOf(error)}`,{event:"error",message:messageOf(error)});}).finally(()=>{heldPass=undefined;heldNext=walkNext(spent());});}
      try{act("follow");await named("turn:follow-retired",()=>followOnceV1(replica,signal,true));}
      catch(inbound){if(inbound instanceof OriginTakenV1)throw inbound;if(!signal.aborted)noteOnce(replica,`follow:${messageOf(inbound)}`,{event:"error",stage:"follow",message:messageOf(inbound)});}
     }
     else{
     if(parked){parked=false;full=true;replica.say({event:"sync",reason:"on"});}
     const retry:string[]=[];
     let followed=false;
     const follow=async():Promise<void>=>{followed=true;act("follow");await named("turn:follow",()=>followOnceV1(replica,signal,true));};
     const outbound=async<T>(work:()=>Promise<T>,requeue?:readonly string[]):Promise<T>=>{
      try{return await named("publish:outbound",work);}catch(error){
       if(requeue!==undefined){for(const path of requeue)touched.add(path);lastTouch=settings.now();}
       if(!followed&&!signal.aborted&&!(error instanceof OriginTakenV1)&&!(error instanceof StoreStalledV1)){
        try{await follow();}catch(inbound){
         if(inbound instanceof OriginTakenV1)throw inbound;
         if(!signal.aborted)noteOnce(replica,`follow:${messageOf(inbound)}`,{event:"error",stage:"follow",message:messageOf(inbound)});
        }
       }
       throw error;
      }
     };
     void named("turn:flush-touched",()=>flushTouched()).catch(()=>{});
     void named("turn:retirement-watch",()=>retirementWatch.get()).catch(()=>{});
     const author=indexHost(replica).server;
     if(!author||recovering&&hintBatch.length>0){await follow();recovering=false;}
     if(hintBatch.length>0){
      const batch=hintBatch,remaining=new Set(batch),paths=[...hintPaths].filter(path=>path!==".git/index");
      try{
       replica.hot.noteMany(hintPaths,hintPaths.size,settings.now());
       replica.activity++;
       await outbound(async()=>{
        const blocked=new Set<string>();
        if(paths.length>0){
         const result=await publishOnceV1(replica,signal,paths,undefined,undefined,undefined,large,true);
         for(const path of result.retry){blocked.add(path);for(const parent of ancestors(path))blocked.add(parent);}
        }
        const acknowledge=(stage:boolean)=>pool(batch,settings.concurrency,async receipt=>{
         if(receipt.paths.includes(".git/index")!==stage||receipt.paths.some(path=>blocked.has(path)))return;
         if(await named("hint:acknowledge",()=>receipt.acknowledge()))remaining.delete(receipt);
        },signal);
        await acknowledge(false);
        if(hintPaths.has(".git/index")){
         const result=await publishOnceV1(replica,signal,[".git/index"],undefined,undefined,undefined,large,true);
         if(!result.retry.includes(".git/index")&&(!author||await named("git:index-certified",()=>indexCertifiedV1(settings.worktree))))await acknowledge(true);
        }
       });
      }finally{
       const until=Date.now()+Math.max(slow,hotEvery);
       for(const receipt of remaining)deferredHints.set(receipt.name,until);
       hintBatch=[];hintPaths.clear();
      }
     }
     {
      const requests=takeAuthorityRequestsV1(settings.worktree,settings.now());
      if(requests.length>0&&!signal.aborted){
       const answered=await outbound(()=>reassertAuthorityV1(replica,requests,signal));
       const waiting=pendingAuthorityRequestsV1(settings.worktree)+answered.retry.length;
       if(answered.retry.length>0)writeAuthorityBatchV1(settings.worktree,answered.retry);
       replica.say({event:"progress",stage:"authority",done:answered.republished,total:answered.republished+waiting});
       if(answered.republished>0){replica.say({event:"published",stage:"authority",count:answered.republished});}
      }
     }
     act("publish");
     const stageNow=settings.now();
     if(stageNow>=stageWatch.pollAt){
      const signature=await named("git:index-signature",()=>indexSignatureV1(settings.worktree));
      stageWatch.pollAt=stageNow+hotEvery;
      if(signature!==stageWatch.signature){stageWatch.signature=signature;stageWatch.retryAt=stageNow;stageWatch.attempts=0;}
      if(stageNow>=stageWatch.retryAt){
       let settled=false;
       if(await named("git:state-ready",()=>stateReady(replica))){
        const priority=await named("git:stage-priority",()=>publishPriorityStage(replica,signal));
        if(priority.work!==undefined)retry.push(...priority.work.retry);
        settled=priority.settled||!priority.attempted&&await named("git:stage",()=>publishStage(replica,signal));
       }
       stageWatch.retryAt=settled?Infinity:settings.now()+gitStageRetryDelayV1(++stageWatch.attempts);
      }
     }
     await publishWhile(()=>watchGit(signal));
     if(gitHeal!==undefined){
      act("git");
      const sweep=gitHeal;
      try{
       if(await publishWhile(()=>healGitSliceV1(replica,sweep,signal,healMetadata))){
        gitHeal=undefined;
        if(sweep.queued>0){replica.say({event:"repaired",stage:"git",count:sweep.queued});full=true;}
       }
      }catch(error){if(!signal.aborted)gitHeal=undefined;throw error;}
     }
     if(verifying===undefined){
      const nonce=await named("turn:verify-request",()=>takeVerifyRequestV1(settings.worktree));
      if(nonce!==undefined)verifying=verifyV1(options,signal).then(report=>answerVerifyV1(settings.worktree,nonce,{report}),error=>answerVerifyV1(settings.worktree,nonce,{error:messageOf(error)})).catch(()=>{}).finally(()=>{verifying=undefined;});
     }
     const asked=await named("turn:repair-request",()=>repairAsked.get()),apart=asked?[]:await named("turn:drift",()=>drifted(signal));
     if(asked||apart.length>0){
      if(apart.length>0)replica.say({event:"drift",reason:apart.join(","),count:drift.attempts});
      replica.say({event:"repaired",count:await named("turn:repair",()=>repairV1(replica,signal,apart.length>0?"drift":"request")),...apart.length>0?{reason:"drift"}:{}});repairAsked.expire();full=true;
     }
     act("publish");
     if(recovering){recovering=false;await follow();act("publish");}
     if(replica.ignoreHash!==ignoreSeen){ignoreSeen=replica.ignoreHash;full=true;}
     const now=settings.now();
     if(walk===undefined&&walked===undefined&&rebaselineActiveV1(replica))nextWalk=Math.min(nextWalk,now+scanDelayV1(settings.scanSeconds)),full=true;
     const yielded=walkYieldV1(full&&now>=nextWalk,touched.size,fullDeferrals);fullDeferrals=yielded.deferrals;
     const startWalk=():void=>{
      nextWalk=Infinity;
      const digest=replica.ignoreHash,spent=cpuCost();
      walk=walkLocalV1(replica,signal).then(scan=>{walk=undefined;nextWalk=walkNext(spent());if(replica.ignoreHash===digest){walked=scan;rememberV1(replica,"walk-done",encoder.encode(String(settings.now())));}else full=true;settleHeap();},error=>{walk=undefined;nextWalk=walkNext(spent());if(!signal.aborted)noteOnce(replica,`scan:${messageOf(error)}`,{event:"error",message:messageOf(error)});});
     };
     if(yielded.run){full=false;walked=undefined;touched.clear();largeReady.clear();if(walk===undefined)startWalk();file.next=settings.now()+scanDelayV1(settings.scanSeconds);}
     else{
      if(walked!==undefined){const scan=walked;walked=undefined;retry.push(...(await outbound(()=>publishOnceV1(replica,signal,undefined,scan,undefined,undefined,large))).retry);}
      else if(walk===undefined&&now>=nextWalk)startWalk();
      const batch=new Set<string>(),flat=new Set<string>();
      if(touched.size>0&&settings.now()-lastTouch>=settings.debounceMilliseconds){for(const path of touched)batch.add(path);touched.clear();}
      if(largeReady.size>0){for(const path of largeReady)batch.add(path);largeReady.clear();}
      if(!hot.active&&now>=hot.next){hot.list=replica.hot.snapshot(now);hot.dirs=[...new Set([...hot.list.map(parentOf),...replica.warm.snapshot(now),...replica.dirs.shallow()])].filter(directory=>replica.dirs.has(directory));hot.cursor=0;hot.spent=0;hot.active=true;}
      if(hot.active){
       act("hot");
       const started=performance.now(),stop=meter(),total=hot.list.length+hot.dirs.length;
       while(hot.cursor<total&&performance.now()-started<hotSliceMilliseconds){
        const first=hot.cursor,last=Math.min(total,first+stats.chunk(hotSliceMilliseconds)),targets:string[]=[];
        for(let index=first;index<last;index++){const directory=hot.dirs[index-hot.list.length]??"";targets.push(index<hot.list.length?absolute(settings.worktree,hot.list[index]!):directory===""?settings.worktree:absolute(settings.worktree,directory));}
        const found=await named("scan:stat",()=>stats.many(targets,signal));
        for(let index=first;index<last;index++){
         hot.cursor=index+1;
         if(index<hot.list.length){const path=hot.list[index]!;if(hotChanged(replica,path,now,targets[index-first]!,found[index-first]!))batch.add(path);}
         else{const directory=hot.dirs[index-hot.list.length]!;if(directoryMoved(replica,directory,found[index-first]!))flat.add(directory);}
        }
       }
       hot.spent+=stop();
       if(hot.cursor>=total){
        hot.active=false;
        const delay=nextDelayV1(hotEvery,hot.spent,hotDuty);
        hot.next=settings.now()+delay;replica.latency.tiers.record("hot",hot.spent,delay);
       }
      }
      if(!sweep.active&&now>=sweep.next){replica.dirs.begin();sweep.spent=0;sweep.startedMs=now;sweep.active=true;sweep.startedMs=beginDirectoryScanV1(replica,now);}
      if(sweep.active){
       act("sweep");
       const started=performance.now(),stop=meter(),vanished:string[]=[],prefix=`${settings.worktree}${sep}`;
       while(sweep.active&&performance.now()-started<sweepSliceMilliseconds){
        const ids:number[]=[],limit=stats.chunk(sweepSliceMilliseconds);
        while(ids.length<limit){const id=replica.dirs.next();if(id<0){sweep.active=false;break;}ids.push(id);}
        const names=ids.map(id=>replica.dirs.nameAt(id)),found=await named("scan:stat",()=>stats.many(names.map(name=>name===""?settings.worktree:prefix+name),signal));
        for(let index=0;index<ids.length;index++){
         const name=names[index]!,info=found[index]!;
         if(isStatsV1(info)){if(info.mtimeMs!==replica.dirs.mtimeAt(ids[index]!))flat.add(name);}
         else if(gone(info)){replica.dirs.delete(name);vanished.push(name);}
        }
       }
       sweep.spent+=stop();
       if(sweep.active&&settings.now()-kept.dirs>=scanKeepMilliseconds){kept.dirs=settings.now();keepDirectoryScanV1(replica,sweep.startedMs,false);}
       if(!sweep.active){keepDirectoryScanV1(replica,sweep.startedMs,true);replica.trust.verified("directory",sweep.startedMs);const delay=nextDelayV1(sweepEvery,sweep.spent,sweepDuty);sweep.next=settings.now()+delay;replica.latency.tiers.record("sweep",sweep.spent,delay);}
       const lost=new Set(vanished);
       for(const name of vanished)if(!ancestors(name).some(parent=>lost.has(parent)))batch.add(name);
      }
      if(now>=recent.next){
       const stop=meter(),all=recentDirectoriesNow(now),round:string[]=[];
       for(let step=0;step<Math.min(recentRoundDirectories,all.length);step++)round.push(all[(recent.cursor+step)%all.length]!);
       recent.cursor=all.length===0?0:(recent.cursor+round.length)%all.length;
       const backlogged=observeBacklogV1(replica).size>0;
       if(round.length>0||backlogged){replica.activity++;retry.push(...(await outbound(()=>publishOnceV1(replica,signal,[],undefined,round,undefined,large))).retry);}
       recent.next=settings.now()+nextDelayV1(backlogged?options.recentMilliseconds??recentProvingMilliseconds:probe.state.state==="live"?recentLiveMilliseconds:options.recentMilliseconds??recentProvingMilliseconds,stop(),backlogged?recentBacklogDuty:recentDuty);
      }
      const cold:string[]=[];
      if(!file.active&&now>=file.next){const begun=beginFileScanV1(replica,now);file.ids=begun.order;file.times=begun.times;file.index=begun.index;file.spent=0;file.startedMs=begun.startedMs;file.drift=false;file.twin=undefined;file.active=true;}
      if(file.active){
       act("file");
       const started=performance.now(),stop=meter(),prefix=`${settings.worktree}${sep}`;
       while(file.index<file.ids.length&&performance.now()-started<sweepSliceMilliseconds){
        const names:string[]=[],limit=stats.chunk(sweepSliceMilliseconds);
        while(file.index<file.ids.length&&names.length<limit){
         const id=file.ids[file.index++]!;
         if(replica.files.operationAt(id)==="delete")continue;
         const name=replica.book.name(id);
         if(!indexRealmV1(name))names.push(name);
        }
        const absolutes=names.map(name=>prefix+name),found=await named("scan:stat",()=>stats.many(absolutes,signal));
        for(let index=0;index<names.length;index++){
         const name=names[index]!;
         if(hotChanged(replica,name,now,absolutes[index]!,found[index]!)){cold.push(name);if(!file.drift&&sweptDriftV1(replica,name,file.startedMs,found[index]!,file.twin??=manifestCaseTwinV1(replica)))file.drift=true;}
        }
       }
       file.spent+=stop();
       if(file.index<file.ids.length&&file.index>0&&settings.now()-kept.file>=scanKeepMilliseconds){kept.file=settings.now();keepFileScanV1(replica,{order:file.ids,times:file.times,index:file.index,startedMs:file.startedMs},file.index);}
       if(file.index>=file.ids.length){keepFileScanV1(replica,{order:file.ids,times:file.times,index:file.index,startedMs:file.startedMs},file.index);file.active=false;file.ids=new Int32Array(0);file.times=new Float64Array(0);if(file.drift)replica.trust.lost("sweep-drift");else replica.trust.verified("file",file.startedMs);const delay=nextDelayV1(scanDelayV1(settings.scanSeconds),file.spent,fileDuty);file.next=settings.now()+delay;replica.latency.tiers.record("file",file.spent,delay);}
      }
      if(cold.length>0)retry.push(...(await outbound(()=>publishOnceV1(replica,signal,cold,undefined,undefined,true,large))).retry);
      if(batch.size>0||flat.size>0){
       const list=[...batch],directories=[...flat];
       if(directories.length>0){replica.activity++;replica.warm.noteMany(directories,directories.length,now);}
       retry.push(...(await outbound(()=>publishOnceV1(replica,signal,list,undefined,directories,undefined,large),list)).retry);
      }
     }
     if(retry.length>0){for(const path of retry)touched.add(path);lastTouch=settings.now();}
     if(!followed)await follow();
     }
     },signal));
     if(turn.status==="stalled")down();
     busySince=turn.status==="busy"?busySince??Date.now():undefined;
    }
    }
    failed=0;
   }catch(error){
    if(signal.aborted)break;
    if(error instanceof OriginTakenV1)throw error;
    reachable.expire();
    if(!await boundApplyStepV1(applyPhaseOf(replica),"loop:reachable",()=>reachable.get(),loopStepMilliseconds,options.stepScheduler).catch(()=>false))down();
    else{failed++;noteOnce(replica,`round:${messageOf(error)}`,{event:"error",message:messageOf(error)});}
   }
   if(!signal.aborted){
    eventProbe();attest();void liveCut.tick(replica.cursors);
    const stuckLimit=options.storeStuckRestartMilliseconds??storeStuckRestartMillisecondsV1,stuckAt=Date.now();
    const latchedAt=guard.latchedSince();
    if(!restart&&(latchedAt!==undefined&&stuckAt-latchedAt>=stuckLimit||busySince!==undefined&&stuckAt-busySince>=stuckLimit)){restart=true;replica.say({event:"store-stuck",reason:guard.state()==="ok"?"latched":guard.state(),seconds:Math.round(stuckLimit/1000)});}
    if(restart)break;
    const wall=Date.now();
    act("health");
    if(wall-healthAt>=(options.attestMilliseconds??healthMilliseconds)){healthAt=wall;if(await named("health:lift-pause",()=>liftPublishPauseV1(replica))){full=true;nextWalk=0;}const findings=[...deleteFindingsV1(replica),...tornFindingsV1(replica),...moduleFindingsV1(replica),...driftFindingsV1(replica)].slice(0,8);lastHealth=({version:1,wallMs:wall,pid:process.pid,code:attester.running()===""?"0".repeat(64):attester.running(),store:guard.state(),storeSinceMs:guard.since(),pending:attester.pending(),failures:replica.failures.diagnostics(),trust:replica.trust.record(),...sidecars===undefined?{}:{sidecars:sidecars.report()},...findings.length===0?{}:{findings}}) as HealthV1;await writeHealthV1(settings.worktree,lastHealth).catch(()=>{});await replaceOriginFileV1(settings.storeRoot,settings.originId,"replica-errors.json",JSON.stringify({version:1,originId:settings.originId,wallMs:wall,errors:replica.failures.recent(16)})).catch(()=>{});if(attester.running()!==""&&Date.now()-replica.startedMs>=120_000)upgradeToSnapshot(replica,attester.running());await flushRefusalsV1(replica);status.note(JSON.stringify([guard.state(),syncOn&&!parked,attester.pending(),replica.failures.size(),converge.record()?.status??null,replica.queue.size>0,findings.length]));}
    void status.tick(signal);
    act("tend");
    if(wall-tendedAt>=tendMilliseconds&&syncOn&&!parked){tendedAt=wall;await publishWhile(async()=>{await tendBlobsV1(replica,signal).catch(()=>{});await rejudgeStrandedV1(replica,signal).catch(()=>{});await tendConflictsV1(replica,signal).catch(()=>{});});}
    act("maintain");
    const compaction=options.bookCompaction??schema.definitions.BookCompaction.const;
    if(wall-compactionAt>=compaction.checkMilliseconds){compactionAt=wall;const due=bookCompactionDueV1(replica,compaction);if(due!==undefined){replica.say({event:"compacted",stage:"book",reason:"restart-due",count:due.before-due.after,total:due.before});restart=true;break;}}
    if(wall-fsmonitorAt>=schema.definitions.Fsmonitor.const.checkMilliseconds&&(process.platform==="darwin"||process.platform==="win32")){fsmonitorAt=wall;void boundFsmonitorV1(settings.worktree,schema.definitions.Fsmonitor.const.maximumBytes,systemFsmonitorPortsV1()).then(found=>{if(found?.stopped===true)replica.say({event:"repaired",stage:"git",reason:"fsmonitor-bound",bytes:found.bytes});});}
    if(!daemonReaping&&wall-daemonReapAt>=HELPER_REAPING_V1.checkMilliseconds&&process.platform!=="win32"){daemonReapAt=wall;daemonReaping=true;void reapHelperDaemonsV1({ports:systemHelperReapPortsV1(),signal}).then(pass=>{for(const row of pass.reaped)replica.say({event:"repaired",stage:"git",path:row.repo,count:row.pid,reason:`fsmonitor-${row.reason}`});}).catch(()=>{}).finally(()=>{daemonReaping=false;});}
    if(wall-memoryState.at>=schema.definitions.MemoryBudget.const.sampleMilliseconds&&!memoryState.sampling){memoryState.at=wall;memoryState.sampling=true;void reviewMemoryV1(replica,memoryState).finally(()=>{memoryState.sampling=false;});}
    if(wall-maintainedAt>=maintenanceMilliseconds){maintainedAt=wall;await publishWhile(()=>maintain(replica,options).catch(()=>{}));}
    if(!shared&&!sharing&&wall>=nextShareAt&&guard.state()==="ok"&&shareStore.state()==="ok"&&attester.running()!==""&&!parked&&(codeSharingQuietV1(replica.failures.summary(),wall,publishAfter)||wall-bootWall>=120_000&&await codeSnapshotStaleV1(settings.storeRoot,wall).catch(()=>false))){
     sharing=true;
     void shareCode().then(complete=>{shared=complete;},()=>{}).finally(()=>{sharing=false;nextShareAt=Date.now()+shareRetry;});
    }
    if(wall-bootWall>=refusalProofMsV1&&attester.running()!==""&&history.current.refused.includes(attester.running())&&guard.state()==="ok"&&((await readBlockedRestartV1(settings.worktree))?.wallMs??0)<bootWall){
     const proven=attester.running();
     history.current=await withdrawRefusedV1(settings.worktree,proven).catch(()=>history.current);
     if(await withdrawRefusalV1(settings.storeRoot,settings.originId,proven).catch(()=>false))replica.say({event:"repaired",stage:"refusal",reason:proven.slice(0,12)});
    }
    act("compact");
    void autoCompactV1(replica,signal);
    void autoLagSnapshotV1(replica,signal);
   }
   if(!configured&&!signal.aborted){configured=true;void normaliseGitConfigV1(settings.worktree,undefined,signal).catch(()=>[]);}
   void converge.tend().catch(()=>{});
   if(++rounds%heapRounds===0&&replica.activity!==settledAt){settledAt=replica.activity;settleHeap();}
   if(restart)break;
   lagCheck();
   progressV1(++completedTurns);
   act("idle");
   await named("loop:pause",()=>pause(Math.max(hot.active||sweep.active||file.active?sliceGapMilliseconds:touched.size>0?Math.min(settings.pollMilliseconds,settings.debounceMilliseconds):settings.pollMilliseconds,failed===0?0:Math.min(30_000,250*2**Math.min(failed,7)))));
  }
 }finally{
  if(restart)await flushBeforeRestart();
  await progress?.close();
  stallWatch?.close();kitWatch?.close();
  clearInterval(heartbeat);clearInterval(pulse);
  large.reset();
  attestController.abort();
  await attesting;
  if(restart)sidecars?.release();else await sidecars?.stop().catch(()=>{});
  clearInterval(ticker);
  clearInterval(entryTimer);
  watcher?.close();
  watcher=undefined;
  await closeReplicaV1(replica,{checkpoint:true});
  if(restart)replica.say({event:"restarting"});
  replica.say({event:"stopped"});
 }
}
