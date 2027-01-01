import { parseBrowserDocumentQueryOwner, sameBrowserDocumentQuery, type BrowserDocumentQueryOwner } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.ts";
import { sameOriginalFrontier } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
import { parseCheckpointOwnerWireV1, type CheckpointEvidenceV1 } from "./ifc-checkpoint-owner-wire";
import type { WireFrontierSummary } from "@semio-tech/framework-replication";

type Selection = {checkpointId:string; descriptorDigestV1:string; aggregateSha256:string; baselineFrontier:{documentId:string; headEditOrdinal:number; headEditId:string; lastCommitSeq:number; chainHash:number[]}};
type Input = {owner:BrowserDocumentQueryOwner; currentOwner:BrowserDocumentQueryOwner; frontier:WireFrontierSummary; selection:Selection; pair:CheckpointEvidenceV1; fresh:boolean; quiescent:boolean; cancelled:boolean};

/** 🔗 Correlates already owner-captured inputs without claiming their authority. */
export function correlateCheckpointObservationV1(input:Input) {
  const owner = parseBrowserDocumentQueryOwner(input.owner), current = parseBrowserDocumentQueryOwner(input.currentOwner);
  if (!input.fresh || !input.quiescent || input.cancelled || !sameBrowserDocumentQuery(owner,current)) throw Error("checkpoint.owner");
  const parsed = parseCheckpointOwnerWireV1({kind:"checkpoint-result",owner,sequence:1,outcome:"answered",evidence:input.pair});
  if (parsed.kind !== "checkpoint-result" || parsed.outcome !== "answered") throw Error("checkpoint.pair");
  const f=input.frontier, b=input.selection.baselineFrontier;
  if (!f || !b || f.document_id!==owner.documentId || typeof f.head_edit_id !== "string" || !f.head_edit_id || new TextEncoder().encode(f.head_edit_id).length>256 ||
      !Number.isSafeInteger(f.head_edit_ordinal) || f.head_edit_ordinal<0 || !Number.isSafeInteger(f.last_commit_seq) || f.last_commit_seq<0 ||
      !Array.isArray(f.chain_hash) || f.chain_hash.length!==32 || f.chain_hash.some(x=>!Number.isInteger(x)||x<0||x>255)) throw Error("checkpoint.frontier");
  const selected:WireFrontierSummary={document_id:b.documentId,head_edit_ordinal:b.headEditOrdinal,head_edit_id:b.headEditId,last_commit_seq:b.lastCommitSeq,chain_hash:b.chainHash};
  if (!Array.isArray(selected.chain_hash) || !sameOriginalFrontier(f,selected) || parsed.evidence.head!==f.last_commit_seq ||
      parsed.evidence.checkpointId!==input.selection.checkpointId || parsed.evidence.descriptorDigestV1!==input.selection.descriptorDigestV1 ||
      parsed.evidence.aggregateSha256!==input.selection.aggregateSha256) throw Error("checkpoint.correlation");
  return {spaceId:owner.spaceId,documentId:owner.documentId,checkpointId:parsed.evidence.checkpointId,descriptorDigestV1:parsed.evidence.descriptorDigestV1,aggregateSha256:parsed.evidence.aggregateSha256,
    frontier:{document_id:f.document_id,head_edit_ordinal:f.head_edit_ordinal,head_edit_id:f.head_edit_id,last_commit_seq:f.last_commit_seq,chain_hash:[...f.chain_hash]}};
}
