import {acceptedAction} from "./mailbox.mjs";

/** 🔎️ Finds matching child mutation IDs in an action reply and persisted socket batches. This is observation, not causal attribution: a history patch may carry independently dirty rows. */
export function observedChildMutationOverlapV1({request,reply,patches,sent,received,socket,scope,actor}){
 if(!acceptedAction(request,reply,scope)||!actor||!Array.isArray(patches)||!Array.isArray(sent)||!Array.isArray(received))return [];
 const history=new Set();for(const patch of patches)for(const row of patch?.upserts??[])for(const mutation of row?.mutations??[])if(typeof mutation?.store==="string"&&mutation.store.startsWith("pages/")&&typeof mutation.mutationId==="string"&&mutation.mutationId)history.add(mutation.mutationId);
 const matches=new Set();for(const entry of sent){const batch=entry.socket===socket&&entry.frame?.Commands;if(!batch||!Array.isArray(batch.envelopes)||batch.envelopes.length===0||batch.envelopes.some(row=>row.document_id!==scope.documentId||row.actor!==actor))continue;const acknowledgements=received.filter(item=>item.socket===socket&&item.frame?.Ack?.batch_id===batch.batch_id&&item.frame.Ack.frontier?.document_id===scope.documentId).map(item=>item.frame.Ack);const stages=acknowledgements.flatMap(ack=>ack.stages??[]);if(!stages.includes("Persisted")||!stages.some(stage=>stage?.Applied?.outcome==="Accepted")||stages.some(stage=>stage?.Applied?.outcome?.Rejected))continue;for(const row of batch.envelopes)if(history.has(row.mutation_id))matches.add(row.mutation_id);}
 return [...matches].sort();
}
