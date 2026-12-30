/** 🧵 Ticket-only native snapshot transport benchmark worker. */
import {parseIfc4x3Step} from "./../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {planSnapshotBatches,SnapshotBatchFallback} from "./ifc-snapshot-native-batches.ts";
let ack:(()=>void)|undefined;
onmessage=async event=>{
 if(event.data.kind==="ack"){ack?.();ack=undefined;return}
 if(event.data.kind!=="start")return;
 try{
  const snapshot=await parseIfc4x3Step(event.data.source);postMessage({kind:"parsed"});
  if(event.data.mode==="native"){postMessage({kind:"native",snapshot});return}
  const plan=await planSnapshotBatches(snapshot,{nodes:event.data.mode==="fallback"?1:32768,edges:65536,chars:400000});
  const send=async(data:unknown)=>{const wait=new Promise<void>(resolve=>{ack=resolve});postMessage(data);await wait};
  await send({kind:"header",schema:snapshot.schema,header:snapshot.header,count:snapshot.entities.length,batches:plan.batches.length,peak:plan.peak});
  for(const [start,end] of plan.batches)await send({kind:"batch",start,end,entities:snapshot.entities.slice(start,end)});
  postMessage({kind:"done",count:plan.batches.length});
 }catch(error){if(error instanceof SnapshotBatchFallback)postMessage({kind:"fallback",message:error.message});else postMessage({kind:"error",message:String(error)})}
};
