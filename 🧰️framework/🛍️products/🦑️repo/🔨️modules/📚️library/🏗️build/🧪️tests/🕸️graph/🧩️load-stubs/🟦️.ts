import{existsSync,statfsSync}from"node:fs";
import{staleOwnerRowsReportV1}from"../../../🕸️graph/📥️load/🔬️stale-report/🟦️.ts";
import{staleOwnerManifestFailureV1}from"../../../🕸️graph/📥️load/🥀️stale-manifest/🟦️.ts";
import{churnOfFailureV1,stableOwnerFailureHoldsV1}from"../../../🕸️graph/📥️load/🛟️owner-isolation/🟦️.ts";

/** 🧩️ Inert ports for every collaborator of `loadBuildGraphAttemptV1` that the extracted-load harnesses do not exercise (journal, checkpoint, partial segments, sibling seeds, recycle, headroom), so a harness spreads these first and overrides only what it observes.
 * @see ../🩹️repair-rounds/🟦️.ts
 * @see ../🧊️stale-facts/🟦️.ts
 * @see ../🌊️seal-under-churn/🏗️world.ts */
export const inertLoadPortsV1=()=>({
 buildGraphRetryDiagnosticV1:()=>({}),captureBoundedSourceRevisionV1:()=>({sha256:""}),REVISION_POLICY_V1:{maximumSourceBytes:0},
 openProgressOwnerCheckpointV1:async()=>undefined,repositoryBuildGraphWriterDirectoryV1:(root:string)=>root+"/a/b/c",pinInflightOptionalGroupV1:()=>undefined,
 statfsSync,existsSync,progressHeadroomVerdictV1:()=>true,PROGRESS_MINIMUM_AVAILABLE_BYTES_V1:0,
 journalCleanRowsV1:async()=>undefined,journalMembershipRecordsV1:async()=>undefined,readJournalAttestationV1:async()=>undefined,writeJournalAttestationV1:async()=>undefined,immutableJournalFeedV1:()=>undefined,
 seedFromSiblingMemosV1:async()=>({owners:0}),seedPartialSegmentsV1:async()=>({segments:0,owners:0}),
 createPartialSegmentWriterV1:()=>({append:async()=>({fresh:0,owners:0,published:undefined}),compact:async()=>0}),
 publishPartialAdmissionMemoV1:async()=>({owners:0,fresh:0}),partialAdmissionMemoTextV1:()=>"",GRAPH_PARTIAL_MEMO_INTERVAL_MILLISECONDS_V1:Number.MAX_SAFE_INTEGER,
 createSiblingReseedV1:()=>undefined,createOwnerRecycleV1:()=>({afterOwner:()=>undefined,flush:()=>undefined}),inventoryHandoverV1:()=>undefined,
 registryAskV1:()=>({}),buildGraphProjectSourceViewV1:()=>undefined,scopeBudgetGuardV1:()=>undefined,
 buildGraphPresentMembersV1:async(_root:string,files:readonly string[])=>({kept:files,absent:[]as string[]}),
 packRowListV1:()=>undefined,admissionMemoObservationDigestV1:()=>"",
 staleOwnerRowsReportV1,staleOwnerManifestFailureV1,stableOwnerFailureHoldsV1,churnOfFailureV1,
});
