/** 🧵 Ticket-only native snapshot transport benchmark worker. */
import {parseIfc4x3Step} from "./../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {encodeSnapshot} from "./ifc-snapshot-chunks-compact.ts";
let ack:(()=>void)|undefined;
onmessage=async event=>{
 if(event.data.kind==="ack"){ack?.();ack=undefined;return}
 if(event.data.kind!=="start")return;
 try{
  const snapshot=await parseIfc4x3Step(event.data.source);postMessage({kind:"parsed"});
  if(event.data.mode==="native"){postMessage({kind:"native",snapshot});return}
  let count=0,bytes=0;
  for(const chunk of encodeSnapshot(snapshot)){
   count++;bytes+=chunk.byteLength;const wait=new Promise<void>(resolve=>{ack=resolve});postMessage({kind:"chunk",chunk},[chunk.buffer]);await wait;
  }
  postMessage({kind:"done",count,bytes});
 }catch(error){postMessage({kind:"error",message:String(error)})}
};
