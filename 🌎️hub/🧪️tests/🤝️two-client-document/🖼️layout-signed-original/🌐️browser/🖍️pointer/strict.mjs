import {createHash} from "node:crypto";
import {acceptedAction} from "./mailbox.mjs";
import {acceptedPersistedStagesV1} from "./socket.mjs";
import {CommitWitnessAssemblerV1,observedCommittedWitnessV1} from "../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🟦️.ts";
const hash=async bytes=>createHash("sha256").update(bytes).digest("hex");
/** 🔐️ Matches a complete accepted operation witness against the exact authenticated Hub socket. */
export async function strictCommittedPointerV1({request,reply,offers,answers,subscriber,sent,received,socket,scope,actor}){
 try{
  if(!acceptedAction(request,reply,scope)||!subscriber?.request||!["verifiedSurfaceId","appChannelVersion","activationGeneration","instanceId","surfaceRevision","actionSequence"].every(key=>subscriber.request[key]===request[key])||subscriber.request.scope?.spaceId!==scope.spaceId||subscriber.request.scope?.documentId!==scope.documentId||JSON.stringify(subscriber.request.payload)!==JSON.stringify(request.payload)||!reply.started||subscriber.operationId!==reply.started.operationId||subscriber.generation!==reply.started.generation||!actor)return null;
  const belongs=row=>row?.clientInstanceId===request.clientInstanceId&&acceptedAction({kind:"browser-actor-action",...row.owner,clientInstanceId:row.clientInstanceId},reply,scope);
  const selected=offers.filter(belongs).sort((a,b)=>a.offerId-b.offerId),seen=new Set(),assembler=new CommitWitnessAssemblerV1(reply.started,hash);let witness=null;
  for(const offer of selected){if(seen.has(offer.offerId))return null;seen.add(offer.offerId);const matches=answers.filter(row=>row.offerId===offer.offerId&&belongs(row));if(matches.length!==1||matches[0].accepted!==true)return null;const item=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(Uint8Array.from(offer.bytes)));if(item.kind==="fragment"){if(witness)return null;assembler.fragment(item);}else if(item.kind==="terminal"){if(witness)return null;witness=await assembler.terminal(item);}else return null;}
  if(!witness||witness.sha256!==subscriber.sha256||witness.items.length!==subscriber.count||witness.items.some(item=>item.documentId!==scope.documentId||item.actor!==actor))return null;
  const batches=[];for(const entry of sent){const batch=entry.socket===socket&&entry.frame?.Commands;if(!batch||!Array.isArray(batch.envelopes)||!batch.envelopes.length||batch.envelopes.some(row=>row.document_id!==scope.documentId||row.actor!==actor))continue;const acks=received.filter(item=>item.socket===socket&&item.frame?.Ack?.batch_id===batch.batch_id&&item.frame.Ack.frontier?.document_id===scope.documentId).map(item=>item.frame.Ack);const stages=acks.flatMap(ack=>ack.stages??[]);batches.push({socket,batchId:batch.batch_id,envelopes:batch.envelopes.map(row=>({documentId:row.document_id,actor:row.actor,mutationId:row.mutation_id})),accepted:stages.some(stage=>stage?.Applied?.outcome==="Accepted"),persisted:stages.includes("Persisted"),rejected:!acceptedPersistedStagesV1(stages)});}
  return observedCommittedWitnessV1(witness,socket,batches)?{sha256:witness.sha256,count:witness.items.length}:null;
 }catch{return null;}
}
