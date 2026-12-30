/** 🪢️ Verifies the exact Hub checkpoint for an IFC witness's already observed commit. */
import { createHash } from "node:crypto";
import type { WireFrontierSummary } from "@semio-tech/framework-replication";
import { sameOriginalFrontier } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
import { admitCanonicalCheckpointPairV1, type DocumentOpenCheckpointV1, type DocumentScope } from "@semio-tech/framework/directory/schema";
import { admitCheckpointSelectionV1, CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1, CANONICAL_CHECKPOINT_PAIR_MAX_PAIR_BYTES, CANONICAL_CHECKPOINT_PAIR_MAX_RECORDS, decodeCanonicalCheckpointPairV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🚪️io/🧱️binary/🪢️checkpoint-pair/🟦️.ts";

const hex = (hash: readonly number[]) => Buffer.from(hash).toString("hex");
const digest = (...parts: Uint8Array[]) => {
  const sha = createHash("sha256");
  for (const part of parts) sha.update(part);
  return sha.digest("hex");
};

/** 📌️ Binds a checkpoint pair from an authenticated actor read to the admitted selection and exact edit head. */
export function verifyIfcCheckpoint(body: Uint8Array, scope: DocumentScope, selection: DocumentOpenCheckpointV1, committedHead: number) {
  if (!Number.isSafeInteger(committedHead) || committedHead < 0) throw Error("ifc-checkpoint.head");
  const pair = decodeCanonicalCheckpointPairV1(body);
  admitCanonicalCheckpointPairV1(pair, scope, admitCheckpointSelectionV1(selection));
  if (pair.baselineFrontier.lastCommitSeq !== committedHead) throw Error("ifc-checkpoint.head");
  if (digest(pair.packBytes) !== hex(pair.pack.sha256)) throw Error("ifc-checkpoint.pack-digest");
  if (digest(pair.sprBytes) !== hex(pair.spr.sha256)) throw Error("ifc-checkpoint.spr-digest");
  const aggregateSha256 = digest(pair.packBytes, pair.sprBytes);
  if (aggregateSha256 !== hex(pair.aggregateSha256)) throw Error("ifc-checkpoint.aggregate-digest");
  return {
    spaceId: pair.scope.spaceId,
    documentId: pair.scope.documentId,
    checkpointId: hex(pair.activeCheckpointId),
    descriptorDigestV1: hex(pair.descriptorDigestV1),
    head: committedHead,
    aggregateSha256,
  };
}

interface IfcCheckpointBinding {
  scope: DocumentScope;
  selection: DocumentOpenCheckpointV1;
  acknowledged: WireFrontierSummary;
}

type ReadActorCheckpoint = (path: string, mediaType: string, signal: AbortSignal) => Promise<Response>;

/** 📥️ Reads the bound checkpoint through the caller's existing authenticated Hub session. */
export async function readIfcCheckpoint(binding: IfcCheckpointBinding, caller: AbortSignal, read: ReadActorCheckpoint) {
  const signal=AbortSignal.any([caller,AbortSignal.timeout(30_000)]);
  signal.throwIfAborted();
  const {scope,selection,acknowledged}=structuredClone(binding);
  if([scope.spaceId,scope.documentId].some(id=>!id || id==="." || id===".."))throw Error("ifc-checkpoint.scope");
  const frontier=admitCheckpointSelectionV1(selection).baselineFrontier;
  const target:WireFrontierSummary={
    document_id:frontier.documentId,
    head_edit_ordinal:frontier.headEditOrdinal,
    head_edit_id:frontier.headEditId,
    last_commit_seq:frontier.lastCommitSeq,
    chain_hash:frontier.chainHash,
  };
  if(acknowledged.document_id!==scope.documentId || !sameOriginalFrontier(target,acknowledged))throw Error("ifc-checkpoint.frontier");
  const path=`/spaces/${encodeURIComponent(scope.spaceId)}/documents/${encodeURIComponent(scope.documentId)}/active-checkpoint/pair`;
  const response=await new Promise<Response>((resolve,reject)=>{
    const aborted=()=>reject(signal.reason);
    signal.addEventListener("abort",aborted,{once:true});
    void Promise.resolve().then(()=>{
      signal.throwIfAborted();
      return read(path,CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1,signal);
    }).then(value=>{
      if(signal.aborted) void value.body?.cancel().catch(()=>undefined);
      else resolve(value);
    },reject).finally(()=>signal.removeEventListener("abort",aborted));
  });
  const declared=response.headers.get("content-length");
  const byteLength=declared===null?null:Number(declared);
  const body=response.body;
  if(signal.aborted||response.redirected||response.status!==200||response.headers.get("content-type")!==CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1||
    !body||(byteLength!==null&&(!/^[0-9]+$/u.test(declared!)||!Number.isSafeInteger(byteLength)||byteLength<1||byteLength>CANONICAL_CHECKPOINT_PAIR_MAX_PAIR_BYTES))){
    void body?.cancel().catch(()=>undefined);
    signal.throwIfAborted();
    throw Error("ifc-checkpoint.response");
  }
  const reader=body.getReader(),chunks:Uint8Array[]=[];
  let total=0,cancelled=false;
  const cancel=()=>{
    if(cancelled)return;
    cancelled=true;
    void reader.cancel().catch(()=>undefined);
  };
  signal.addEventListener("abort",cancel,{once:true});
  try {
    signal.throwIfAborted();
    for(;;){
      const {done,value}=await reader.read();
      signal.throwIfAborted();
      if(done)break;
      total+=value.byteLength;
      if(total>(byteLength??CANONICAL_CHECKPOINT_PAIR_MAX_PAIR_BYTES)||chunks.length>=2*CANONICAL_CHECKPOINT_PAIR_MAX_RECORDS)throw Error("ifc-checkpoint.body-size");
      chunks.push(value);
    }
    if(byteLength!==null&&total!==byteLength)throw Error("ifc-checkpoint.body-size");
    return verifyIfcCheckpoint(Buffer.concat(chunks,total),scope,selection,acknowledged.last_commit_seq);
  } finally {
    signal.removeEventListener("abort",cancel);
    cancel();
    reader.releaseLock();
  }
}
