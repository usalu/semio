/** 🪪️ Pins an original operation to the exact committed document frontier. */
import type { WireFrontierSummary } from "@semio-tech/framework-replication";
export function captureOriginalFrontier(frontier: WireFrontierSummary | null): WireFrontierSummary | null {
  return frontier === null ? null : { ...frontier, chain_hash: [...frontier.chain_hash] };
}
export function sameOriginalFrontier(left: WireFrontierSummary | null, right: WireFrontierSummary | null): boolean {
  return left !== null && right !== null && left.document_id === right.document_id && left.head_edit_ordinal === right.head_edit_ordinal && left.head_edit_id === right.head_edit_id && left.last_commit_seq === right.last_commit_seq && left.chain_hash.length === right.chain_hash.length && left.chain_hash.every((byte, index) => byte === right.chain_hash[index]);
}
