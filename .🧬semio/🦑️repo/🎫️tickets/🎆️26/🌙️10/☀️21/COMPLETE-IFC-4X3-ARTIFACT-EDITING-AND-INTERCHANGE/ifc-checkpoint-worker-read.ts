import type { FetchTimeoutResponse } from "@semio-tech/framework";
import type { DocumentOpenCheckpointV1, DocumentScope } from "@semio-tech/framework/directory/schema";
import type { WireFrontierSummary } from "@semio-tech/framework-replication";
import { sameOriginalFrontier } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
import { admitCheckpointSelectionV1, CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1, CANONICAL_CHECKPOINT_PAIR_MAX_WIRE_BYTES } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🚪️io/🧱️binary/🪢️checkpoint-pair/🟦️.ts";
import type { readBoundedExecutionTargetBody } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📥️execution-target-read/🟦️.ts";
import { verifyCheckpointWebCryptoV1 } from "./ifc-checkpoint-webcrypto";

type Ports = {
  scope: DocumentScope; selection: DocumentOpenCheckpointV1; frontier: WireFrontierSummary; signal: AbortSignal;
  assertCurrent(): void;
  fetch(path: string, init: RequestInit, options: {timeoutMs: number; signal: AbortSignal; admit: () => boolean; retain: () => boolean}): Promise<FetchTimeoutResponse>;
  readBody: typeof readBoundedExecutionTargetBody;
};

/** 📥 Reads and verifies one scoped pair through the session owner's fixed route. */
export async function readCheckpointWorkerV1(ports: Ports) {
  const {scope,selection,frontier}=structuredClone({scope:ports.scope,selection:ports.selection,frontier:ports.frontier});
  const signal=AbortSignal.any([ports.signal,AbortSignal.timeout(30_000)]), deadlineAtMs=Date.now()+30_000;
  const assertCurrent=()=>{signal.throwIfAborted();ports.assertCurrent();};
  const admitted=()=>{try{assertCurrent();return true;}catch{return false;}};
  assertCurrent();
  if ([scope.spaceId,scope.documentId].some(x=>!x || x==="." || x==="..")) throw Error("checkpoint.scope");
  const baseline=admitCheckpointSelectionV1(selection).baselineFrontier;
  const selected: WireFrontierSummary={document_id:baseline.documentId,head_edit_ordinal:baseline.headEditOrdinal,head_edit_id:baseline.headEditId,last_commit_seq:baseline.lastCommitSeq,chain_hash:baseline.chainHash};
  if (frontier.document_id!==scope.documentId || !sameOriginalFrontier(selected,frontier)) throw Error("checkpoint.frontier");
  const path=`/spaces/${encodeURIComponent(scope.spaceId)}/documents/${encodeURIComponent(scope.documentId)}/active-checkpoint/pair`;
  const response=await ports.fetch(path,{method:"GET",headers:{accept:CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1}},{timeoutMs:30_000,signal,admit:admitted,retain:admitted});
  try {
    assertCurrent();
    if (response.status!==200 || response.headers.get("content-type")!==CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1 || (response as {redirected?:boolean}).redirected) throw Error("checkpoint.response");
    const body=await ports.readBody(response,null,CANONICAL_CHECKPOINT_PAIR_MAX_WIRE_BYTES,{signal,deadlineAtMs,assertCurrent},()=>{});
    try { assertCurrent(); const evidence=await verifyCheckpointWebCryptoV1(body,scope,selection,frontier.last_commit_seq); assertCurrent(); return evidence; }
    finally {body.fill(0);}
  } catch (error) {
    const body=(response as {body?:ReadableStream<Uint8Array>|null}).body;
    if (body && !body.locked) void body.cancel().catch(()=>{});
    throw error;
  }
}
